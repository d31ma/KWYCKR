#!/usr/bin/env node
import assert from 'node:assert/strict'
import { randomBytes } from 'node:crypto'
import { chmodSync, mkdirSync, mkdtempSync, writeFileSync } from 'node:fs'
import { createServer } from 'node:http'
import { tmpdir } from 'node:os'
import path from 'node:path'
import { chromium, firefox, webkit } from 'playwright'
import { ProductBinaries } from './product-binaries.mjs'
import { withServer } from './release/server-probe.mjs'

class FileFrameBrowserTest {
  /** @type {'debug'|'release'} */
  static profile = 'release'
  static binary = ProductBinaries.kwyckr(FileFrameBrowserTest.profile)
  static fixture = mkdtempSync(path.join(process.env.TAC_PROBE_DIR ?? tmpdir(), 'file-frame-'))
  static browsers = { chromium, firefox, webkit }
  static timeout = 15000
  static loadWait = 3000
  static secretBytes = 32
  static ownerOnly = 0o600
  static pixel = Buffer.from('iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mNk+A8AAQUBAScY42YAAAAASUVORK5CYII=', 'base64')
  static pdf = Buffer.from('%PDF-1.4\n1 0 obj << /Type /Catalog /Pages 2 0 R >> endobj\n2 0 obj << /Type /Pages /Kids [3 0 R] /Count 1 >> endobj\n3 0 obj << /Type /Page /Parent 2 0 R /MediaBox [0 0 200 200] >> endobj\ntrailer << /Root 1 0 R >>\n%%EOF\n')
  static files = {
    '/files/picture.png': { type: 'image/png', body: FileFrameBrowserTest.pixel, policy: null },
    '/files/report.pdf': { type: 'application/pdf', body: FileFrameBrowserTest.pdf, policy: null },
    '/files/sandboxed.png': { type: 'image/png', body: FileFrameBrowserTest.pixel, policy: 'sandbox' },
    '/files/sandboxed.pdf': { type: 'application/pdf', body: FileFrameBrowserTest.pdf, policy: 'sandbox' },
  }

  static writeFixture() {
    const write = (relative, text) => {
      const file = path.join(this.fixture, relative)
      mkdirSync(path.dirname(file), { recursive: true })
      writeFileSync(file, text)
    }
    write('client/pages/tac.html', '<test-view1 />')
    write('client/components/test/view1/tac.html', '<main aria-label="Home"><h1>Home</h1></main>')
    write('client/manifest.json', JSON.stringify({ tac: { frames: { files: ['documents'] } } }))
    write('server/controllers/FilesController.js', "@RequestRoute('/files')\n@Public\nexport class FilesController {\n  @GetRoute('/{key...}')\n  @FileAnswer('documents')\n  getFile(@FromPath key) {\n    return key\n  }\n}\n")
    const keyFile = path.join(this.fixture, 'backend.key')
    writeFileSync(keyFile, randomBytes(this.secretBytes).toString('base64url'))
    chmodSync(keyFile, this.ownerOnly)
    return keyFile
  }

  /** @param {(port:number)=>Promise<void>} use @param {import('node:http').RequestListener} handler */
  static async listen(handler, use) {
    const server = createServer(handler)
    await new Promise(resolve => server.listen(0, '127.0.0.1', resolve))
    try {
      await use(server.address().port)
    } finally {
      server.closeAllConnections()
      await new Promise(resolve => server.close(resolve))
    }
  }

  /** @type {import('node:http').RequestListener} */
  static backend(request, response) {
    const status = { product: 'kyckr', version: '0.0.0', state: 'serving', since_ms: 1 }
    if (request.url === '/.yckr/status') return response.writeHead(200, { 'content-type': 'application/json' }).end(JSON.stringify(status))
    const file = FileFrameBrowserTest.files[request.url]
    if (!file) return response.writeHead(404).end()
    const headers = { 'content-type': file.type, 'content-disposition': 'inline', 'x-content-type-options': 'nosniff' }
    if (file.policy) headers['content-security-policy'] = file.policy
    response.writeHead(200, headers).end(file.body)
  }

  /** @param {string} pageOrigin @returns {import('node:http').RequestListener} */
  static foreign(pageOrigin) {
    return (_request, response) => {
      response.writeHead(200, { 'content-type': 'text/html' }).end(`<!doctype html><iframe id="file" src="${pageOrigin}/files/picture.png"></iframe>`)
    }
  }

  static async checkHeaders(request) {
    for (const route of ['/files/picture.png', '/files/report.pdf']) {
      const answer = await request(route)
      assert.equal(answer.status, 200, route)
      assert.equal(answer.headers.get('x-frame-options'), 'SAMEORIGIN', route)
      assert.match(answer.headers.get('content-security-policy') ?? '', /frame-ancestors 'self'/, route)
      assert.equal(answer.headers.get('x-content-type-options'), 'nosniff', route)
    }
    const page = await request('/', { headers: { accept: 'text/html', 'sec-fetch-mode': 'navigate' } })
    assert.equal(page.headers.get('x-frame-options'), 'DENY')
    assert.match(page.headers.get('content-security-policy') ?? '', /frame-ancestors 'none'/)
    assert.doesNotMatch(page.headers.get('content-security-policy') ?? '', /frame-src 'none'/)
    return page.url.replace(/\/$/, '')
  }

  /** @param {import('playwright').Page} page @param {string} route */
  static async framed(page, route) {
    await page.evaluate(source => {
      const frame = document.createElement('iframe')
      frame.id = 'probe'
      frame.src = source
      document.body.replaceChildren(frame)
    }, route)
    await page.waitForTimeout(this.loadWait)
    const frame = page.frames().find(each => each.url().endsWith(route))
    if (!frame) return { found: false }
    return await frame.evaluate(() => ({
      found: true,
      image: document.querySelector('img')?.naturalWidth ?? 0,
      viewer: Boolean(document.querySelector('embed[type="application/pdf"], #viewer, pdf-viewer')),
      body: document.body?.childElementCount ?? 0,
    })).catch(error => ({ found: true, opaque: true, reason: String(error.message).split('\n')[0] }))
  }

  /** @param {import('playwright').Page} page */
  static async foreignFrame(page) {
    await page.waitForTimeout(this.loadWait)
    const frame = page.frames().find(each => each !== page.mainFrame())
    if (!frame) return { image: 0, url: 'none' }
    const image = await frame.evaluate(() => document.querySelector('img')?.naturalWidth ?? 0).catch(() => 0)
    return { image, url: frame.url() }
  }

  static async checkBrowser(name, pageOrigin, foreignOrigin, report) {
    const browser = await this.browsers[name].launch({ headless: true })
    try {
      const page = await browser.newPage()
      const refusals = []
      page.on('console', message => refusals.push(message.text()))
      await page.goto(`${pageOrigin}/`)
      const picture = await this.framed(page, '/files/picture.png')
      assert.equal(picture.image, 1, `${name}: a same-origin frame shows the file: ${JSON.stringify(picture)}`)
      report[name] = {
        picture,
        pdf: await this.framed(page, '/files/report.pdf'),
        sandboxedPicture: await this.framed(page, '/files/sandboxed.png'),
        sandboxedPdf: await this.framed(page, '/files/sandboxed.pdf'),
      }
      const other = await browser.newPage()
      await other.goto(`${foreignOrigin}/`)
      const foreign = await this.foreignFrame(other)
      assert.notEqual(foreign.image, 1, `${name}: a frame from another origin is refused: ${JSON.stringify(foreign)}`)
      report[name].foreign = foreign
    } finally {
      await browser.close()
    }
  }

  static async run() {
    const keyFile = this.writeFixture()
    const report = {}
    await this.listen(this.backend, async backendPort => {
      const serve = ['serve', this.fixture, '--host', '127.0.0.1', '--port', '0', '--no-watch', '--backend', `http://127.0.0.1:${backendPort}`, '--key-file', keyFile]
      await withServer(this.binary, serve, async request => {
        const pageOrigin = await this.checkHeaders(request)
        await this.listen(this.foreign(pageOrigin), async foreignPort => {
          const names = (process.env.FILE_FRAME_BROWSERS ?? 'chromium,firefox,webkit').split(',')
          for (const name of names) await this.checkBrowser(name, pageOrigin, `http://127.0.0.1:${foreignPort}`, report)
        })
      })
    })
    console.log(JSON.stringify(report, null, 2))
    console.log('File frame passed: a listed file answer shows in a same-origin frame and is refused in a frame from another origin.')
  }
}

await FileFrameBrowserTest.run()
