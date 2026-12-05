class FakeLauncher {
  static readonly SLOW_MILLISECONDS = 3000
  static readonly COLD_MILLISECONDS = 1500
  static readonly BIG_ANSWER_BYTES = 100 * 1024
  static readonly BACKEND_PORT = 1
  static readonly STOPPED_CODE = 3
  static readonly COMMAND = 'start'
  static cold = true
  static port = 0

  static start(): void {
    if (process.env.FAKE_LAUNCHER_READY === 'never') process.exit(FakeLauncher.STOPPED_CODE)
    const server = Bun.serve({ hostname: '127.0.0.1', port: 0, fetch: request => FakeLauncher.answer(request) })
    FakeLauncher.port = server.port ?? 0
    const write = process.env.FAKE_LAUNCHER_READY === 'stdout' ? console.log : console.error
    write(`yckr: kyckr 0.0.0-local ready at 127.0.0.1:${FakeLauncher.BACKEND_PORT}, waiting for a frontend`)
    write(`yckr: kwyckr 0.0.0-local ready at http://127.0.0.1:${server.port}/, linked to kyckr 0.0.0-local at 127.0.0.1:${FakeLauncher.BACKEND_PORT}`)
    process.on('SIGTERM', () => process.exit(0))
  }

  static async answer(request: Request): Promise<Response> {
    const url = new URL(request.url)
    if (url.pathname === '/slow') await Bun.sleep(FakeLauncher.SLOW_MILLISECONDS)
    if (url.pathname === '/cold' && FakeLauncher.cold) await Bun.sleep(FakeLauncher.COLD_MILLISECONDS)
    FakeLauncher.cold = false
    if (url.pathname === '/big') return new Response('x'.repeat(FakeLauncher.BIG_ANSWER_BYTES), { headers: { 'content-type': 'text/plain' } })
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
      runtimeFolder: process.env.XDG_RUNTIME_DIR,
      project: process.argv[process.argv.indexOf(FakeLauncher.COMMAND) + 1],
    })
  }
}

FakeLauncher.start()
