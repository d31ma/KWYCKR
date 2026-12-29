import { ProductBinaries } from '../product-binaries.mjs'
import { SupervisedCommand } from '../supervised-command.mjs'
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { randomBytes } from 'node:crypto';
import { mkdtemp, mkdir, writeFile, readFile, rm } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { parseArgs } from 'node:util';
import { withServer } from './server-probe.mjs';

/** @typedef {{frontend: string, backend: string}} PairBinaries */
/** @typedef {{output: string, published: string}} PublishedBundle */
/** @typedef {{address: Promise<string>, read: (chunk: Buffer) => void, text: () => string}} BackendReadiness */
/** @typedef {import('./server-probe.mjs').ProbeRequest} ProbeRequest */

class FeatureSmoke {
  /** @type {'release'} */
  static profile = 'release'
  static loopback = '127.0.0.1'
  static anyPort = '0'
  static bundleMilliseconds = 30_000
  static backendReadyMilliseconds = 30_000
  static outputBytes = 1024 * 1024
  static secretBytes = 32
  static privateFileMode = 0o600
  static projectFolder = 'project'
  static keyFileName = 'backend.key'
  static settingsFile = 'server/application.json'
  static egressFlag = 'egress-floor'
  static systemConfinement = 'os'
  static passMessage = 'PASS: counted loops, single entity decoding, route identity, viewport, immutable production start'

  static async run() {
    const binaries = FeatureSmoke.#binaries()
    await FeatureSmoke.#inTemporaryFolder(folder => FeatureSmoke.#check(binaries, folder))
    console.log(FeatureSmoke.passMessage)
  }

  /** @returns {PairBinaries} */
  static #binaries() {
    return { frontend: ProductBinaries.kwyckr(FeatureSmoke.profile), backend: ProductBinaries.presentKyckr() }
  }

  /** @param {(folder: string) => Promise<void>} work @returns {Promise<void>} */
  static async #inTemporaryFolder(work) {
    const folder = await mkdtemp(join(tmpdir(), 'tachyon-feature-'))
    try {
      await work(folder)
    } finally {
      await rm(folder, { recursive: true, force: true })
    }
  }

  /** @param {PairBinaries} binaries @param {string} folder @returns {Promise<void>} */
  static async #check(binaries, folder) {
    const project = join(folder, FeatureSmoke.projectFolder)
    const view = await FeatureSmoke.#writeProject(project)
    const bundle = await FeatureSmoke.#checkBundle(binaries.frontend, project)
    await writeFile(join(view, 'view.html'), '<main>Unpublished change</main>')
    const egressFloor = FeatureSmoke.#egressFloor()
    await FeatureSmoke.#writeSettings(project, egressFloor)
    const keyFile = await FeatureSmoke.#writeKeyFile(folder)
    await FeatureSmoke.#withBackend(binaries.backend, FeatureSmoke.#serveArguments(project, keyFile, egressFloor), address => FeatureSmoke.#checkProductionStart(binaries.frontend, project, keyFile, address, bundle.published))
    assert.equal(await readFile(bundle.output, 'utf8'), bundle.published, 'start must not rebuild sources')
  }

  /** @param {string} project @returns {Promise<string>} */
  static async #writeProject(project) {
    const pages = join(project, 'client/pages')
    const view = join(project, 'client/components/feature/main')
    await mkdir(pages, { recursive: true })
    await mkdir(view, { recursive: true })
    await writeFile(join(pages, 'view.html'), '<feature-main />')
    await writeFile(join(view, 'view.html'), '﻿<main title="&amp;lt;"><loop :for="let i = 3; i >= 0; i--"><p>{i}</p></loop></main>')
    return view
  }

  /** @param {string} binary @param {string} project @returns {Promise<PublishedBundle>} */
  static async #checkBundle(binary, project) {
    const result = spawnSync(binary, ['bundle', project], { encoding: 'utf8', timeout: FeatureSmoke.bundleMilliseconds, maxBuffer: FeatureSmoke.outputBytes })
    assert.equal(result.status, 0, `${result.error ?? result.stderr}`)
    const output = join(project, 'dist/web/index.html')
    const published = await readFile(output, 'utf8')
    FeatureSmoke.#assertRenderPlan(published)
    return { output, published }
  }

  /** @param {string} published */
  static #assertRenderPlan(published) {
    const encoded = published.split('data-tachyon-runtime>')[1]?.split('</script>')[0]
    assert.ok(encoded, 'client render plan is missing')
    const plan = JSON.parse(encoded)
    assert.equal(plan.route, '/')
    assert.equal(plan.nodes[0].k, 'component')
    assert.equal(plan.nodes[0].name, 'feature-main')
    const [main] = plan.nodes[0].template
    const title = main.attributes.find((/** @type {{ name: string, value: string }} */ attribute) => attribute.name === 'title')
    assert.equal(title?.value, '&lt;', 'entities must decode only once')
    assert.equal(main.children[0].k, 'counted')
    assert.equal(main.children[0].comparison, 'ge')
    assert.ok(published.includes('name="viewport"'))
  }

  /** @returns {string} */
  static #egressFloor() {
    const { values } = parseArgs({ options: { [FeatureSmoke.egressFlag]: { type: 'string', default: FeatureSmoke.systemConfinement } } })
    return String(values[FeatureSmoke.egressFlag])
  }

  /** @param {string} project @param {string} enforcement @returns {Promise<void>} */
  static async #writeSettings(project, enforcement) {
    await mkdir(join(project, 'server'), { recursive: true })
    await writeFile(join(project, FeatureSmoke.settingsFile), JSON.stringify({ egress: { enforcement } }))
  }

  /** @param {string} project @param {string} keyFile @param {string} egressFloor @returns {string[]} */
  static #serveArguments(project, keyFile, egressFloor) {
    return ['serve', project, '--production', '--key-file', keyFile, `--${FeatureSmoke.egressFlag}`, egressFloor]
  }

  /** @param {string} folder @returns {Promise<string>} */
  static async #writeKeyFile(folder) {
    const keyFile = join(folder, FeatureSmoke.keyFileName)
    const secret = randomBytes(FeatureSmoke.secretBytes).toString('base64url')
    await writeFile(keyFile, `${secret}\n`, { mode: FeatureSmoke.privateFileMode, flag: 'wx' })
    return keyFile
  }

  /**
   * @param {string} binary
   * @param {string[]} serveArguments
   * @param {(address: string) => Promise<void>} work
   * @returns {Promise<void>}
   */
  static async #withBackend(binary, serveArguments, work) {
    const readiness = FeatureSmoke.#readiness()
    const backend = await SupervisedCommand.start(binary, serveArguments, { onStdout: readiness.read, onStderr: readiness.read })
    try {
      await work(await FeatureSmoke.#backendAddress(readiness, backend))
    } finally {
      FeatureSmoke.#assertStopped(await backend.stop(), readiness)
    }
  }

  /** @returns {BackendReadiness} */
  static #readiness() {
    let text = ''
    /** @type {(address: string) => void} */
    let found = () => {}
    /** @type {Promise<string>} */
    const address = new Promise(resolve => { found = resolve })
    const read = (/** @type {Buffer} */ chunk) => { text += chunk; FeatureSmoke.#announceWhenReady(text, found) }
    return { address, read, text: () => text }
  }

  /** @param {string} text @param {(address: string) => void} found */
  static #announceWhenReady(text, found) {
    const address = ProductBinaries.backendAddress(text)
    if (address) found(address)
  }

  /** @param {BackendReadiness} readiness @param {SupervisedCommand} backend @returns {Promise<string>} */
  static async #backendAddress(readiness, backend) {
    /** @type {ReturnType<typeof setTimeout>|undefined} */
    let timer
    /** @type {Promise<never>} */
    const late = new Promise((_, reject) => { timer = setTimeout(() => reject(new Error(`kyckr serve was not ready in time: ${readiness.text()}`)), FeatureSmoke.backendReadyMilliseconds) })
    const ended = backend.completion.then(result => { throw new Error(`kyckr serve ended before it was ready (${result.status ?? result.signal}): ${readiness.text()}`) })
    return await Promise.race([readiness.address, late, ended]).finally(() => clearTimeout(timer))
  }

  /** @param {import('../supervised-command.mjs').CommandResult} result @param {BackendReadiness} readiness */
  static #assertStopped(result, readiness) {
    assert.ok(result.cleanupConfirmed, `kyckr serve cleanup unconfirmed: ${result.error?.message ?? readiness.text()}`)
  }

  /**
   * @param {string} binary
   * @param {string} project
   * @param {string} keyFile
   * @param {string} address
   * @param {string} published
   * @returns {Promise<void>}
   */
  static async #checkProductionStart(binary, project, keyFile, address, published) {
    const startArguments = ['start', project, '--backend', `http://${address}`, '--key-file', keyFile, '--host', FeatureSmoke.loopback, '--port', FeatureSmoke.anyPort]
    await withServer(binary, startArguments, request => FeatureSmoke.#assertProduction(request, published))
  }

  /** @param {ProbeRequest} request @param {string} published @returns {Promise<void>} */
  static async #assertProduction(request, published) {
    const response = await request('/')
    assert.equal(response.status, 200)
    assert.equal(await response.text(), published, 'production must serve the previously built bundle')
    assert.equal((await request('/.tachyon/hot')).status, 404, 'production must not expose HMR')
  }
}

await FeatureSmoke.run()
