import { afterAll, describe, expect, test } from 'bun:test'
import { mkdtempSync, rmSync, writeFileSync } from 'node:fs'
import { tmpdir } from 'node:os'
import path from 'node:path'
import { SnippetStartLimit } from '../scripts/snippet-start-limit.mjs'
import { checkConfigurationBrowser } from '../scripts/verify-configuration-binding.mjs'

class FakePreview {
  static folder = mkdtempSync(path.join(tmpdir(), 'configuration-browser-'))
  static program = `#!/usr/bin/env node
const server = require('node:http').createServer((_, response) => response.end('ok'))
server.listen(0, '127.0.0.1', () => console.log('ready at http://127.0.0.1:' + server.address().port + '/'))
`

  /** @returns {string} */
  static binary() {
    const file = path.join(FakePreview.folder, 'preview')
    writeFileSync(file, FakePreview.program, { mode: 0o755 })
    return file
  }

  /** @param {object} browserType @returns {Promise<void>} */
  static check(browserType) {
    const chosen = /** @type {import('playwright').BrowserType} */ (browserType)
    return checkConfigurationBrowser(FakePreview.binary(), FakePreview.folder, SnippetStartLimit.parse('60'), chosen)
  }
}

class SlowBrowser {
  pageLimit = 0

  /** @param {{timeout: number}} options */
  static async launch(options) {
    throw new Error(`the browser did not start within ${options.timeout} ms`)
  }

  async launch() {
    return { newPage: async () => this, close: async () => {} }
  }

  on() {}

  /** @param {number} milliseconds */
  setDefaultTimeout(milliseconds) {
    this.pageLimit = milliseconds
  }

  async goto() {
    throw new Error(`the page did not load within ${this.pageLimit} ms`)
  }
}

afterAll(() => rmSync(FakePreview.folder, { recursive: true, force: true }))

describe('the browser of the configuration check follows the start limit', () => {
  test('a browser that starts too slowly fails at the start limit', async () => {
    await expect(FakePreview.check(SlowBrowser)).rejects.toThrow('the browser did not start within 60000 ms')
  }, 70_000)

  test('a page that loads too slowly fails at the start limit', async () => {
    await expect(FakePreview.check(new SlowBrowser())).rejects.toThrow('the page did not load within 60000 ms')
  }, 70_000)
})
