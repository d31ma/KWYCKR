#!/usr/bin/env node
import assert from 'node:assert/strict'
import { randomBytes } from 'node:crypto'
import { chmodSync, mkdirSync, mkdtempSync, writeFileSync } from 'node:fs'
import { createServer } from 'node:http'
import { createServer as createSocketServer } from 'node:net'
import { tmpdir } from 'node:os'
import path from 'node:path'
import { chromium, firefox, webkit } from 'playwright'
import { ProductBinaries } from './product-binaries.mjs'
import { withServer } from './release/server-probe.mjs'

class FileFrameBrowserTest {
  /** @type {'debug'|'release'} */
  static profile = 'release'
  static binary = ProductBinaries.kwyckr(FileFrameBrowserTest.profile)
  static fixture = mkdtempSync(path.join(process.env.KWYCKR_TEST_PROBE_DIR ?? tmpdir(), 'file-frame-'))
  static browsers = { chromium, firefox, webkit }
  static timeout = 15000
  static loadWait = 3000
  static secretBytes = 32
  static picture = '/files/picture.png'
  static refusedPage = '/refused'
  static shownPage = '/shown'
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
    write('client/pages/view.html', '<test-view1 />')
    write('client/components/test/view1/view.html', '<main aria-label="Home"><h1>Home</h1></main>')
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

  /** @param {string} target @returns {{status:number, headers:Record<string,string>, body:Buffer}} */
  static backendAnswer(target) {
    const status = { product: 'kyckr', version: '0.0.0', state: 'serving', since_ms: 1 }
    if (target === '/.yckr/status') return { status: 200, headers: { 'content-type': 'application/json' }, body: Buffer.from(JSON.stringify(status)) }
    const file = FileFrameBrowserTest.files[target]
    if (!file) return { status: 404, headers: {}, body: Buffer.alloc(0) }
    const headers = { 'content-type': file.type, 'content-disposition': 'inline', 'x-content-type-options': 'nosniff' }
    if (file.policy) headers['content-security-policy'] = file.policy
    return { status: 200, headers, body: file.body }
  }

  /** @param {import('node:net').Socket} socket */
  static backend(socket) {
    let request = ''
    socket.on('data', chunk => {
      request += chunk
      if (!request.includes('\r\n\r\n')) return
      const target = request.split(' ')[1] ?? '/'
      const answer = FileFrameBrowserTest.backendAnswer(target)
      const lines = Object.entries({ ...answer.headers, 'content-length': String(answer.body.length), connection: 'close' }).map(([name, value]) => `${name}: ${value}`)
      socket.end(Buffer.concat([Buffer.from(`HTTP/1.1 ${answer.status} OK\r\n${lines.join('\r\n')}\r\n\r\n`), answer.body]))
    })
    socket.on('error', () => {})
  }

  /** @param {(port:number)=>Promise<void>} use */
  static async listenRaw(use) {
    const sockets = new Set()
    const server = createSocketServer(socket => {
      sockets.add(socket)
      socket.on('close', () => sockets.delete(socket))
      this.backend(socket)
    })
    await new Promise(resolve => server.listen(0, '127.0.0.1', resolve))
    try {
      await use(server.address().port)
    } finally {
      for (const socket of sockets) socket.destroy()
      await new Promise(resolve => server.close(resolve))
    }
  }

  /** @param {Record<string, string>} fileOrigins @returns {import('node:http').RequestListener} */
  static foreign(fileOrigins) {
    return (request, response) => {
      response.writeHead(200, { 'content-type': 'text/html' }).end(`<!doctype html><iframe id="file" src="${fileOrigins[request.url ?? '']}${this.picture}"></iframe>`)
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
    console.log(`step: frame ${route}`)
    const limit = new Promise(resolve => setTimeout(() => resolve({ found: true, timedOut: true }), this.timeout))
    return await Promise.race([this.framedAnswer(page, route), limit])
  }

  /** @param {import('playwright').Page} page @param {string} route */
  static async framedAnswer(page, route) {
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

  /** @param {import('playwright').Browser} browser @param {string} address */
  static async foreignFrame(browser, address) {
    console.log(`step: foreign frame ${address}`)
    const page = await browser.newPage()
    const failed = []
    page.on('requestfailed', request => failed.push(new URL(request.url()).pathname))
    await page.goto(address, { timeout: this.timeout })
    await page.waitForTimeout(this.loadWait)
    const document = await this.foreignDocument(page)
    return { ...document, refused: failed.includes(this.picture) }
  }

  /** @param {import('playwright').Page} page */
  static async foreignDocument(page) {
    const frame = page.frames().find(each => each !== page.mainFrame())
    if (!frame) return { image: 0, type: 'no frame', url: 'none' }
    const url = frame.url()
    const unanswered = new Promise(resolve => setTimeout(() => resolve({ image: 0, type: 'no answer' }), this.loadWait))
    const answer = frame.evaluate(() => ({ image: document.querySelector('img')?.naturalWidth ?? 0, type: document.contentType }))
      .catch(error => ({ image: 0, type: String(error.message).split('\n')[0] }))
    return { ...await Promise.race([answer, unanswered]), url }
  }

  /** @param {string} name @param {import('playwright').Browser} browser @param {string} foreignOrigin */
  static async checkForeign(name, browser, foreignOrigin) {
    const shown = await this.foreignFrame(browser, `${foreignOrigin}${this.shownPage}`)
    assert.equal(shown.image, 1, `${name}: a frame from another origin shows a file that has no framing rule: ${JSON.stringify(shown)}`)
    assert.equal(shown.refused, false, `${name}: a file that has no framing rule is not refused: ${JSON.stringify(shown)}`)
    const foreign = await this.foreignFrame(browser, `${foreignOrigin}${this.refusedPage}`)
    assert.equal(foreign.refused, true, `${name}: the browser refuses the file in a frame from another origin: ${JSON.stringify(foreign)}`)
    assert.equal(foreign.image, 0, `${name}: a frame from another origin never shows the file: ${JSON.stringify(foreign)}`)
    assert.notEqual(foreign.type, 'image/png', `${name}: a frame from another origin never holds the file: ${JSON.stringify(foreign)}`)
    return { shown, foreign }
  }

  static async checkBrowser(name, pageOrigin, foreignOrigin, report) {
    console.log(`step: launch ${name}`)
    const browser = await this.browsers[name].launch({ headless: true, timeout: this.timeout })
    try {
      const page = await browser.newPage()
      const refusals = []
      page.on('console', message => refusals.push(message.text()))
      await page.goto(`${pageOrigin}/`, { timeout: this.timeout })
      const picture = await this.framed(page, '/files/picture.png')
      assert.equal(picture.image, 1, `${name}: a same-origin frame shows the file: ${JSON.stringify(picture)}`)
      report[name] = {
        picture,
        pdf: await this.framed(page, '/files/report.pdf'),
        sandboxedPicture: await this.framed(page, '/files/sandboxed.png'),
        sandboxedPdf: await this.framed(page, '/files/sandboxed.pdf'),
      }
      Object.assign(report[name], await this.checkForeign(name, browser, foreignOrigin))
    } finally {
      await browser.close()
    }
  }

  static async run() {
    const keyFile = this.writeFixture()
    const report = {}
    await this.listenRaw(async backendPort => {
      const serve = ['serve', this.fixture, '--host', '127.0.0.1', '--port', '0', '--no-watch', '--backend', `http://127.0.0.1:${backendPort}`, '--key-file', keyFile]
      await withServer(this.binary, serve, async request => {
        console.log('step: headers')
        const pageOrigin = await this.checkHeaders(request)
        await this.listen(this.foreign({ [this.refusedPage]: pageOrigin, [this.shownPage]: `http://127.0.0.1:${backendPort}` }), async foreignPort => {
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
