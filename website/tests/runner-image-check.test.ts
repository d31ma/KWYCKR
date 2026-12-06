import { afterEach, describe, expect, test } from 'bun:test'
import { mkdtempSync, rmSync, writeFileSync } from 'node:fs'
import { tmpdir } from 'node:os'
import path from 'node:path'

class ImageCheckFixture {
  static readonly SCRIPT = path.join(import.meta.dir, '..', 'scripts', 'check-runner-image.mjs')
  static readonly STRANGER = 'stranger.example'
  static readonly RUN_ID = 'f7c8efaf68205e2d'
  static folders: string[] = []
  static servers: ReturnType<typeof Bun.serve>[] = []
  static requests: { host: string | null, path: string, body: string }[] = []

  static example(): string {
    const folder = mkdtempSync(path.join(tmpdir(), 'runner-image-check-'))
    ImageCheckFixture.folders.push(folder)
    const file = path.join(folder, 'example.json')
    writeFileSync(file, JSON.stringify({ runId: ImageCheckFixture.RUN_ID, routes: [{ method: 'POST', path: '/items' }, { method: 'GET', path: '/items/{id}' }] }))
    return file
  }

  static serve(answer: (request: Request) => Response | Promise<Response>): string {
    const server = Bun.serve({ hostname: '127.0.0.1', port: 0, fetch: answer })
    ImageCheckFixture.servers.push(server)
    return `http://127.0.0.1:${server.port}`
  }

  static snippetHost(outcome: string): string {
    return ImageCheckFixture.serve(async request => {
      const url = new URL(request.url)
      ImageCheckFixture.requests.push({ host: request.headers.get('host'), path: url.pathname, body: await request.text() })
      if (url.pathname === '/health') return Response.json({ examples: 16 })
      return Response.json({ outcome, response: { status: 200, body: '[]' } })
    })
  }

  static website(refusesStrangers: boolean): string {
    return ImageCheckFixture.serve(async request => {
      const url = new URL(request.url)
      const host = request.headers.get('host')
      ImageCheckFixture.requests.push({ host, path: url.pathname, body: await request.text() })
      if (refusesStrangers && host === ImageCheckFixture.STRANGER) return new Response('refused', { status: 403 })
      if (url.pathname === '/') return new Response('<html></html>', { headers: { 'content-type': 'text/html' } })
      return Response.json({ outcome: 'ok', response: { status: 200, body: '[]' } })
    })
  }

  static async check(hostUrl: string, websiteUrl: string): Promise<{ code: number, output: string }> {
    const child = Bun.spawn([process.execPath, ImageCheckFixture.SCRIPT, '--example', ImageCheckFixture.example(), '--host-url', hostUrl, '--website-url', websiteUrl], { stdout: 'pipe', stderr: 'pipe' })
    const output = await new Response(child.stdout).text()
    return { code: await child.exited, output }
  }
}

afterEach(() => {
  for (const server of ImageCheckFixture.servers.splice(0)) server.stop(true)
  for (const folder of ImageCheckFixture.folders.splice(0)) rmSync(folder, { recursive: true, force: true })
  ImageCheckFixture.requests.splice(0)
})

describe('the runner image check', () => {
  test('a runner that runs the example and refuses unknown hosts passes', async () => {
    const result = await ImageCheckFixture.check(ImageCheckFixture.snippetHost('ok'), ImageCheckFixture.website(true))
    expect(result.output).toContain('image check passed')
    expect(result.code).toBe(0)
  })

  test('the example run uses the first GET route with path parameters filled in', async () => {
    await ImageCheckFixture.check(ImageCheckFixture.snippetHost('ok'), ImageCheckFixture.website(true))
    const run = ImageCheckFixture.requests.find(request => request.path === `/runs/${ImageCheckFixture.RUN_ID}`)
    expect(JSON.parse(run?.body ?? '{}')).toEqual({ method: 'GET', path: '/items/1' })
  })

  test('the website run is sent with the PaaS develop host name', async () => {
    await ImageCheckFixture.check(ImageCheckFixture.snippetHost('ok'), ImageCheckFixture.website(true))
    const hosts = ImageCheckFixture.requests.filter(request => request.path === `/api/snippets/${ImageCheckFixture.RUN_ID}/runs`).map(request => request.host)
    expect(hosts).toEqual(['api.tachyon.develop.localhost', ImageCheckFixture.STRANGER])
  })

  test('a runner whose example run fails does not pass', async () => {
    const result = await ImageCheckFixture.check(ImageCheckFixture.snippetHost('timeout'), ImageCheckFixture.website(true))
    expect(result.output).toContain('FAIL example run through the snippet host')
    expect(result.code).toBe(1)
  })

  test('a website that accepts an unknown host name does not pass', async () => {
    const result = await ImageCheckFixture.check(ImageCheckFixture.snippetHost('ok'), ImageCheckFixture.website(false))
    expect(result.output).toContain('FAIL refusal of an unknown host name')
    expect(result.code).toBe(1)
  })
})
