import { afterAll, describe, expect, test } from 'bun:test'
import { spawnSync } from 'node:child_process'
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from 'node:fs'
import { tmpdir } from 'node:os'
import path from 'node:path'
import { fileURLToPath } from 'node:url'

class FakeBrowserPackage {
  static script = fileURLToPath(new URL('../scripts/check-responsive.mjs', import.meta.url))
  static folder = mkdtempSync(path.join(tmpdir(), 'check-responsive-'))
  static program = `
let pageLimit = 'the fixed default'
const page = {
  on() {}, off() {},
  setDefaultTimeout(milliseconds) { pageLimit = milliseconds },
  async goto() { throw new Error('page limit ' + pageLimit) },
}
const context = { addInitScript: async () => {}, newPage: async () => page }
module.exports.chromium = { async launch(options) {
  console.log('browser limit ' + options?.timeout)
  return { newContext: async () => context }
} }
`

  /** @param {string[]} options @returns {string} */
  static run(options) {
    const folder = path.join(FakeBrowserPackage.folder, 'playwright')
    mkdirSync(folder, { recursive: true })
    writeFileSync(path.join(folder, 'index.js'), FakeBrowserPackage.program)
    const environment = { ...process.env, KWYCKR_TEST_BROWSER_DEPENDENCIES: FakeBrowserPackage.folder, SITE_WIDTHS: '320', SITE_THEMES: 'dark', SITE_PATHS: '/' }
    const result = spawnSync('node', [FakeBrowserPackage.script, ...options], { encoding: 'utf8', env: environment })
    return result.stdout + result.stderr
  }
}

afterAll(() => rmSync(FakeBrowserPackage.folder, { recursive: true, force: true }))

describe('the responsive check follows the start limit', () => {
  test('the browser and each page wait as long as the option says', () => {
    const output = FakeBrowserPackage.run(['--start-limit=300'])
    expect(output).toContain('browser limit 300000')
    expect(output).toContain('page limit 300000')
  }, 70_000)

  test('a wrong value is refused', () => {
    expect(FakeBrowserPackage.run(['--start-limit=30s'])).toContain('Use --start-limit=<seconds>')
  }, 70_000)
})
