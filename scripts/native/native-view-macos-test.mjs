#!/usr/bin/env node
import assert from 'node:assert/strict'
import { spawnSync } from 'node:child_process'
import { existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs'
import { homedir, tmpdir } from 'node:os'
import path from 'node:path'
import { fileURLToPath } from 'node:url'
import { ProductBinaries } from '../product-binaries.mjs'

assert.equal(process.platform, 'darwin', 'The macOS native view check needs macOS.')

class NativeViewMacOsTest {
  static repository = fileURLToPath(new URL('../..', import.meta.url))
  static binary = ProductBinaries.kwyckr('debug')
  static fixture = mkdtempSync(path.join(tmpdir(), 'native-view-macos-'))
  static probe = path.join(NativeViewMacOsTest.fixture, 'native-view-macos-check')
  static application = `NativeViewCheck${process.pid}`
  static identifier = `dev.kwyckr.native-view-check.p${process.pid}`
  static key = 'basket-counter/basket/summary'
  static button = 'addOne'
  static total = 'total'
  static timeout = 600_000
  static files = {
    'client/pages/view.html': '<basket-counter />\n<basket-total />\n',
    'client/components/basket/counter/view.html':
      '<native-view view="basket.summary"><p>Total: {basket.total}</p><button on:click="basket.add()">Add one</button></native-view>\n',
    'client/components/basket/total/view.html':
      '<p>{basket.total}</p><button on:click="basket.add()">Add</button>\n',
    'client/services/BasketService.ts': `@Service
export default class BasketService {
  total = 0;
  add(): void {
    this.total += 1;
  }
  summary(view: NativeViewBuilder): NativeView {
    return view.verticalStack("root", [
      view.text("total", \`Total: \${this.total}\`),
      view.button("addOne", "Add one").onTap("add"),
    ]);
  }
}
`,
  }

  /** @param {string} program @param {string[]} args @returns {string} */
  static run(program, args) {
    const result = spawnSync(program, args, { encoding: 'utf8', timeout: this.timeout })
    assert.equal(result.status, 0, `${program} ${args.join(' ')} failed:\n${result.error ?? ''}${result.stdout}${result.stderr}`)
    return result.stdout
  }

  /** @param {string} name @param {string} text */
  static write(name, text) {
    const file = path.join(this.fixture, name)
    mkdirSync(path.dirname(file), { recursive: true })
    writeFileSync(file, text)
  }

  static prepare() {
    for (const [name, text] of Object.entries(this.files)) this.write(name, text)
    this.write('client/manifest.json', JSON.stringify({
      name: this.application,
      start_url: '/',
      tac: { application: { id: this.identifier, version: '0.0.1', window: { width: 420, height: 480 } } },
    }))
    this.run(this.binary, ['build', this.fixture, '--target', 'macos'])
    this.run('/usr/bin/xcrun', ['swiftc', '-parse-as-library', '-warnings-as-errors', '-O', '-framework', 'AppKit',
      '-framework', 'ApplicationServices', path.join(this.repository, 'scripts/native/NativeViewMacOsCheck.swift'),
      '-o', this.probe])
  }

  /** @returns {string} */
  static app() {
    return path.join(this.fixture, 'dist/macos', `${this.application}.app`)
  }

  static checkBuild() {
    const keys = readFileSync(path.join(this.app(), 'Contents/Resources/WebBundle/.tachyon/native-view-keys.json'), 'utf8')
    assert.ok(keys.includes(this.key), `the app bundle does not list the view key ${this.key}: ${keys}`)
  }

  /** @returns {string[]} */
  static websiteData() {
    const library = path.join(homedir(), 'Library')
    return [path.join(library, 'WebKit', this.identifier), path.join(library, 'Caches', this.identifier),
      path.join(library, 'HTTPStorages', this.identifier),
      path.join(library, 'Saved Application State', `${this.identifier}.savedState`)]
  }

  static forgetWebsiteData() {
    for (const folder of this.websiteData()) rmSync(folder, { recursive: true, force: true })
  }

  /** @param {string[]} values */
  static probeStep(...values) {
    this.run(this.probe, [this.identifier, ...values])
    console.log(`ok - ${values.join(' | ')}`)
  }

  static explain() {
    const tree = spawnSync(this.probe, [this.identifier, 'dump'], { encoding: 'utf8', timeout: this.timeout })
    console.log(`Accessibility tree:\n${tree.stdout}${tree.stderr}`)
    const log = spawnSync('/usr/bin/log', ['show', '--last', '5m', '--style', 'compact', '--predicate',
      `process == "${this.application}"`], { encoding: 'utf8', timeout: this.timeout })
    const lines = log.stdout.split('\n').filter(line => /native view|Native view|error|fault/i.test(line))
    console.log(`App log:\n${lines.slice(-60).join('\n')}`)
  }

  static drive() {
    try {
      this.steps()
    } catch (error) {
      this.explain()
      throw error
    }
  }

  static steps() {
    this.probeStep('wait', this.button, 'Add one')
    this.probeStep('wait', this.total, 'Total: 0')
    this.probeStep('press', this.button)
    this.probeStep('wait', this.total, 'Total: 1')
  }

  static cleanUp() {
    spawnSync('/usr/bin/pkill', ['-f', path.join(this.app(), 'Contents/MacOS')])
    this.forgetWebsiteData()
    if (process.env.KEEP_NATIVE_VIEW_FIXTURE !== '1' && existsSync(this.fixture)) rmSync(this.fixture, { recursive: true, force: true })
  }

  static main() {
    const started = Date.now()
    this.forgetWebsiteData()
    try {
      this.prepare()
      this.checkBuild()
      this.run('/usr/bin/open', ['-n', this.app()])
      this.drive()
    } finally {
      this.cleanUp()
    }
    const seconds = Math.round((Date.now() - started) / 1000)
    console.log(`PASS: in the packaged macOS app, the SwiftUI button 'Add one' (id ${this.button}) was found by Accessibility, and pressing it changed the SwiftUI text (id ${this.total}) from 'Total: 0' to 'Total: 1' (${seconds} s).`)
  }
}

NativeViewMacOsTest.main()
