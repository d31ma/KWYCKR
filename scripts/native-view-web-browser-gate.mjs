#!/usr/bin/env node
import assert from 'node:assert/strict'
import { spawnSync } from 'node:child_process'
import { mkdir, mkdtemp, rm, writeFile } from 'node:fs/promises'
import os from 'node:os'
import path from 'node:path'
import { chromium } from 'playwright'
import { withServer } from './release/server-probe.mjs'
import { RunInputs } from './run-inputs.mjs'

/** @typedef {{before: string, after: string, requests: number, browserVersion: string}} NativeViewWebProof */

class NativeViewWebBrowserGate {
  /** @type {number} */
  static timeout = 15_000
  /** @type {string} */
  static script = 'native-view.js'
  /** @type {Record<string, string>} */
  static files = {
    'client/manifest.json': JSON.stringify({ name: 'Native View Web', start_url: '/' }),
    'client/pages/view.html': '<basket-counter />\n<basket-total />\n',
    'client/components/basket/counter/view.html':
      '<native-view view="basket.summary"><p id="native-total">Total: {basket.total}</p><button on:click="basket.add()">Add one</button></native-view>\n',
    'client/components/basket/total/view.html': '<p>{basket.total}</p><button on:click="basket.add()">Add</button>\n',
    'client/services/BasketService.js': `@Service
export default class BasketService {
  total = 0;
  add() {
    this.total += 1;
  }
  summary(/** @type {NativeViewBuilder} */ view) {
    return view.verticalStack("root", [
      view.text("total", \`Total: \${this.total}\`),
      view.button("addOne", "Add one").onTap("add"),
    ]);
  }
}
`,
  }

  /** @param {string} root @returns {Promise<void>} */
  static async write(root) {
    for (const [name, text] of Object.entries(NativeViewWebBrowserGate.files)) {
      const file = path.join(root, name)
      await mkdir(path.dirname(file), { recursive: true })
      await writeFile(file, text)
    }
  }

  /** @returns {Promise<void>} */
  static async run() {
    const binary = RunInputs.binary()
    const root = await mkdtemp(path.join(os.tmpdir(), 'native-view-web-'))
    try {
      await NativeViewWebBrowserGate.write(root)
      const bundle = spawnSync(binary, ['bundle', root, '--no-incremental'], { encoding: 'utf8' })
      assert.equal(bundle.status, 0, `${bundle.stdout}${bundle.stderr}`)
      const proof = await withServer(binary, ['preview', root, '--static', '--out-dir', 'dist', '--port', '0'], async request => {
        const origin = new URL((await request('/')).url).origin
        return NativeViewWebBrowserGate.probe(origin)
      })
      console.log(JSON.stringify({ status: 'pass', proof }))
    } finally {
      await rm(root, { recursive: true, force: true })
    }
  }

  /** @param {string} origin @returns {Promise<NativeViewWebProof>} */
  static async probe(origin) {
    const browser = await chromium.launch({ timeout: NativeViewWebBrowserGate.timeout })
    try {
      const page = await browser.newPage()
      /** @type {string[]} */
      const errors = []
      /** @type {string[]} */
      const requests = []
      page.on('pageerror', error => errors.push(String(error)))
      page.on('request', request => requests.push(request.url()))
      await page.goto(origin, { waitUntil: 'networkidle', timeout: NativeViewWebBrowserGate.timeout })
      const total = page.locator('native-view #native-total')
      await total.waitFor({ state: 'visible', timeout: NativeViewWebBrowserGate.timeout })
      const before = (await total.textContent())?.trim() ?? ''
      await page.locator('native-view').getByRole('button', { name: 'Add one' }).click()
      await page.waitForFunction(() => document.querySelector('#native-total')?.textContent?.trim() === 'Total: 1', undefined, { timeout: NativeViewWebBrowserGate.timeout })
      const after = (await total.textContent())?.trim() ?? ''
      assert.equal(before, 'Total: 0', 'the web page shows the HTML inside <native-view>')
      assert.equal(after, 'Total: 1', 'the HTML button inside <native-view> works on the web')
      assert.deepEqual(requests.filter(url => url.includes(NativeViewWebBrowserGate.script)), [], 'the web page loads no view builder script')
      assert.deepEqual(errors, [])
      return { before, after, requests: requests.length, browserVersion: browser.version() }
    } finally {
      await browser.close()
    }
  }
}

await NativeViewWebBrowserGate.run()
