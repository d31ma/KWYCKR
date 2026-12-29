import assert from 'node:assert/strict'
import { spawnSync } from 'node:child_process'
import { chmodSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs'
import { tmpdir } from 'node:os'
import path from 'node:path'
import { after, test } from 'node:test'
import { fileURLToPath } from 'node:url'

class SmokeStage {
  static root = fileURLToPath(new URL('../../', import.meta.url))
  static workflow = '.github/workflows/publish.yml'
  static step = 'Verify features in the downloaded executable'
  static passMessage = 'PASS: counted loops'
  static executable = 0o755
  /** @type {string[]} */
  static folders = []

  static node = `#!/usr/bin/env bash
case "$1" in
  scripts/schema-contract-smoke.mjs|scripts/native/companion-test.mjs) exit 0 ;;
esac
exec "$REAL_NODE" "$@"
`

  static engine = `#!/usr/bin/env node
import { existsSync, readFileSync } from 'node:fs'
import { createServer } from 'node:http'
const [command, project, ...rest] = process.argv.slice(2)
const option = (name) => rest.includes(name) ? rest[rest.indexOf(name) + 1] : undefined
const settings = project + '/server/application.json'
const enforcement = existsSync(settings) ? JSON.parse(readFileSync(settings, 'utf8')).egress?.enforcement ?? 'os' : 'os'
const floor = option('--egress-floor') ?? 'os'
const refuse = (reason) => { console.error('KY2113 ' + reason); process.exit(1) }
if (command !== 'serve' || !rest.includes('--production')) throw new Error('unknown start')
if (enforcement === 'proxy' && floor === 'os') refuse('the project is weaker than the operator')
if (enforcement === 'os' && process.env.RUNNER_OS === 'Windows') refuse('this operating system cannot limit network access')
if (enforcement === 'proxy' && process.env.RUNNER_OS !== 'Windows') throw new Error('confinement is off without a reason')
const server = createServer((_, response) => response.end())
server.listen(0, '127.0.0.1', () => console.log('ready at 127.0.0.1:' + server.address().port + ', waiting for a frontend'))
`

  static frontend = `#!/usr/bin/env node
import { mkdirSync, readFileSync, writeFileSync } from 'node:fs'
import { createServer } from 'node:http'
const [command, project] = process.argv.slice(2)
const page = project + '/dist/web/index.html'
const main = { attributes: [{ name: 'title', value: '&lt;' }], children: [{ k: 'counted', comparison: 'ge' }] }
const plan = { route: '/', nodes: [{ k: 'component', name: 'feature-main', template: [main] }] }
if (command === 'bundle') {
  mkdirSync(project + '/dist/web', { recursive: true })
  writeFileSync(page, '<meta name="viewport"><script data-tachyon-runtime>' + JSON.stringify(plan) + '</script>')
} else {
  const server = createServer((request, response) => {
    response.statusCode = request.url === '/' ? 200 : 404
    response.end(readFileSync(page))
  })
  server.listen(0, '127.0.0.1', () => console.log('ready at http://127.0.0.1:' + server.address().port + '/'))
}
`

  constructor() {
    this.folder = mkdtempSync(path.join(tmpdir(), 'feature-smoke-test-'))
    SmokeStage.folders.push(this.folder)
    mkdirSync(path.join(this.folder, 'tools'))
    this.#program('tools/node', SmokeStage.node)
    this.engine = this.#program('kyckr.mjs', SmokeStage.engine)
    this.frontend = this.#program('kwyckr.mjs', SmokeStage.frontend)
  }

  static removeAll() {
    for (const folder of SmokeStage.folders) rmSync(folder, { recursive: true, force: true })
  }

  /** @returns {string} */
  static script() {
    const text = readFileSync(path.join(SmokeStage.root, SmokeStage.workflow), 'utf8')
    const step = text.split(`- name: ${SmokeStage.step}\n`)[1]?.split('\n      - name: ')[0]
    assert.ok(step, `the step "${SmokeStage.step}" is missing`)
    return step.split('run: |\n')[1].replace(/^ {10}/gm, '')
  }

  /** @param {string} system @returns {{ status: number | null, output: string }} */
  runStep(system) {
    const environment = {
      ...process.env,
      PATH: `${path.join(this.folder, 'tools')}${path.delimiter}${process.env.PATH}`,
      REAL_NODE: process.execPath,
      RUNNER_OS: system,
      KWYCKR_BIN: this.frontend,
      KYCKR_BIN: this.engine,
    }
    const result = spawnSync('bash', ['-c', SmokeStage.script()], { cwd: SmokeStage.root, env: environment, encoding: 'utf8' })
    return { status: result.status, output: `${result.stdout}${result.stderr}` }
  }

  /** @param {string} name @param {string} text @returns {string} */
  #program(name, text) {
    const file = path.join(this.folder, name)
    writeFileSync(file, text)
    chmodSync(file, SmokeStage.executable)
    return file
  }
}

after(() => SmokeStage.removeAll())

test('the release check starts the engine on Windows, where the system cannot confine handlers', () => {
  const { status, output } = new SmokeStage().runStep('Windows')
  assert.equal(status, 0, output)
  assert.ok(output.includes(SmokeStage.passMessage), output)
})

for (const system of ['Linux', 'macOS']) {
  test(`the release check keeps the system confinement on ${system}`, () => {
    const { status, output } = new SmokeStage().runStep(system)
    assert.equal(status, 0, output)
    assert.ok(output.includes(SmokeStage.passMessage), output)
  })
}

test('the release workflow sets no retired egress variable', () => {
  assert.doesNotMatch(SmokeStage.script(), /EGRESS_ENFORCEMENT/)
})
