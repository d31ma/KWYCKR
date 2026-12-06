import { readFileSync, statSync } from 'node:fs'

class FakeLauncher {
  static readonly SLOW_MILLISECONDS = 3000
  static readonly COLD_MILLISECONDS = 1500
  static readonly BIG_ANSWER_BYTES = 100 * 1024
  static readonly STOPPED_CODE = 3
  static readonly LOCALHOST = '127.0.0.1'
  static readonly FRONTEND_COMMAND = 'start'
  static readonly BACKEND_COMMAND = 'serve'
  static cold = true
  static port = 0

  static start(): void {
    process.on('SIGTERM', () => process.exit(0))
    if (process.argv.includes(FakeLauncher.BACKEND_COMMAND)) FakeLauncher.startBackend()
    else FakeLauncher.startFrontend()
  }

  static startBackend(): void {
    if (process.env.FAKE_LAUNCHER_READY === 'backend-never') process.exit(FakeLauncher.STOPPED_CODE)
    const server = Bun.serve({ hostname: FakeLauncher.LOCALHOST, port: 0, fetch: () => FakeLauncher.backendAnswer() })
    console.error(`yckr: kyckr 0.0.0-local ready at ${FakeLauncher.LOCALHOST}:${server.port}, waiting for a frontend`)
  }

  static backendAnswer(): Response {
    return Response.json({ pid: process.pid, keyFile: FakeLauncher.option('--key-file'), arguments: process.argv.slice(2) })
  }

  static startFrontend(): void {
    if (process.env.FAKE_LAUNCHER_READY === 'never') process.exit(FakeLauncher.STOPPED_CODE)
    const server = Bun.serve({ hostname: FakeLauncher.LOCALHOST, port: 0, fetch: request => FakeLauncher.answer(request) })
    FakeLauncher.port = server.port ?? 0
    const write = process.env.FAKE_LAUNCHER_READY === 'stdout' ? console.log : console.error
    write(`yckr: kwyckr 0.0.0-local ready at http://${FakeLauncher.LOCALHOST}:${server.port}/, linked to kyckr 0.0.0-local at ${FakeLauncher.option('--backend')}`)
  }

  static option(name: string): string {
    return process.argv[process.argv.indexOf(name) + 1]
  }

  static async answer(request: Request): Promise<Response> {
    const url = new URL(request.url)
    if (url.pathname === '/slow') await Bun.sleep(FakeLauncher.SLOW_MILLISECONDS)
    if (url.pathname === '/cold' && FakeLauncher.cold) await Bun.sleep(FakeLauncher.COLD_MILLISECONDS)
    FakeLauncher.cold = false
    if (url.pathname === '/big') return new Response('x'.repeat(FakeLauncher.BIG_ANSWER_BYTES), { headers: { 'content-type': 'text/plain' } })
    if (url.pathname === '/pair') return await FakeLauncher.pairAnswer()
    return Response.json({
      pid: process.pid,
      port: FakeLauncher.port,
      method: request.method,
      path: url.pathname,
      query: Object.fromEntries(url.searchParams),
      host: request.headers.get('host'),
      forwardedFor: request.headers.get('x-forwarded-for'),
      body: await request.text(),
      environment: Object.keys(process.env).sort(),
      arguments: process.argv.slice(2),
      project: FakeLauncher.option(FakeLauncher.FRONTEND_COMMAND),
    })
  }

  static async pairAnswer(): Promise<Response> {
    const keyFile = FakeLauncher.option('--key-file')
    return Response.json({
      port: FakeLauncher.port,
      arguments: process.argv.slice(2),
      keyFile,
      keyMode: statSync(keyFile).mode & 0o777,
      secretLength: readFileSync(keyFile, 'utf8').trim().length,
      backend: await (await fetch(FakeLauncher.option('--backend'))).json(),
    })
  }
}

FakeLauncher.start()
