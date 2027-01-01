import { afterEach, describe, expect, test } from 'bun:test'
import { mkdirSync, mkdtempSync, readFileSync, rmSync } from 'node:fs'
import { tmpdir } from 'node:os'
import path from 'node:path'
import { ProductBinaries } from '../../scripts/product-binaries.mjs'
import { ExampleServer } from '../runner/ExampleServer.ts'
import { LauncherCommand } from '../runner/LauncherCommand.ts'
import { RunnerProgram } from '../runner/RunnerProgram.ts'
import { RunnerSettings } from '../runner/RunnerSettings.ts'

class RunnerFixture {
  static readonly LAUNCHER = path.join(import.meta.dir, 'helpers', 'FakeLauncher.ts')
  static folders: string[] = []
  static servers: ExampleServer[] = []

  static folder(): string {
    const folder = mkdtempSync(path.join(tmpdir(), 'snippet-runner-'))
    RunnerFixture.folders.push(folder)
    return folder
  }

  static settings(ready: string | undefined): RunnerSettings {
    const settings = new RunnerSettings()
    settings.temporaryFolder = RunnerFixture.folder()
    settings.launcherCommand = [process.execPath, RunnerFixture.LAUNCHER]
    settings.childPath = path.dirname(process.execPath)
    settings.startMilliseconds = 5000
    settings.passedEnvironment = ready === undefined ? {} : { FAKE_LAUNCHER_READY: ready }
    return settings
  }

  static project(): string {
    const project = path.join(RunnerFixture.folder(), 'example')
    mkdirSync(path.join(project, 'server'), { recursive: true })
    return project
  }

  static async start(ready: string | undefined): Promise<ExampleServer> {
    const server = await ExampleServer.start(RunnerFixture.project(), RunnerFixture.settings(ready))
    RunnerFixture.servers.push(server)
    return server
  }

  static async answerOf(server: ExampleServer): Promise<Record<string, any>> {
    const response = await fetch(`http://127.0.0.1:${server.port}/pair`)
    return await response.json() as Record<string, any>
  }
}

afterEach(async () => {
  await Promise.all(RunnerFixture.servers.splice(0).map(server => server.stop()))
  for (const folder of RunnerFixture.folders.splice(0)) rmSync(folder, { recursive: true, force: true })
})

describe('the snippet runner launcher commands', () => {
  test('the backend starts through yckr as a production kyckr with the key file', () => {
    const settings = new RunnerSettings()
    expect(LauncherCommand.backend(settings, '/opt/example', '/tmp/example/backend.key', [])).toEqual([
      'yckr', '--k', '--k-version', '0.0.0-local', 'serve', '/opt/example',
      '--production', '--key-file', '/tmp/example/backend.key', '--port', '0',
    ])
  })

  test('the frontend starts through yckr against the backend with the same key file', () => {
    const settings = new RunnerSettings()
    const backend = { url: 'http://127.0.0.1:4100', keyFile: '/tmp/example/backend.key' }
    expect(LauncherCommand.frontend(settings, '/opt/example', backend, '0')).toEqual([
      'yckr', '--kw', '--kw-version', '0.0.0-local', 'start', '/opt/example',
      '--backend', 'http://127.0.0.1:4100', '--key-file', '/tmp/example/backend.key', '--host', '127.0.0.1', '--port', '0',
    ])
  })

  test('the default engine version is the version the repository stages its engines at', () => {
    expect(new RunnerSettings().engineVersion).toBe(ProductBinaries.engineVersion)
  })

  test('SNIPPET_HOST_YCKR names the launcher', () => {
    expect(RunnerSettings.fromEnvironment({ SNIPPET_HOST_YCKR: '/usr/local/bin/yckr' }).launcherCommand).toEqual(['/usr/local/bin/yckr'])
  })

  test('SNIPPET_HOST_TY still names the launcher, so older settings keep working', () => {
    expect(RunnerSettings.fromEnvironment({ SNIPPET_HOST_TY: '/opt/old/yckr' }).launcherCommand).toEqual(['/opt/old/yckr'])
  })

  test('SNIPPET_HOST_YCKR wins over SNIPPET_HOST_TY', () => {
    const settings = RunnerSettings.fromEnvironment({ SNIPPET_HOST_YCKR: '/usr/local/bin/yckr', SNIPPET_HOST_TY: '/opt/old/ty' })
    expect(settings.launcherCommand).toEqual(['/usr/local/bin/yckr'])
  })

  test('without a setting the launcher is yckr on the PATH', () => {
    expect(RunnerSettings.fromEnvironment({}).launcherCommand).toEqual(['yckr'])
  })

  test('SNIPPET_HOST_ENGINE_VERSION picks the engine version', () => {
    expect(RunnerSettings.fromEnvironment({ SNIPPET_HOST_ENGINE_VERSION: '26.49.05' }).engineVersion).toBe('26.49.05')
  })

  test('SNIPPET_HOST_CACHE names the cache folder', () => {
    expect(RunnerSettings.fromEnvironment({ SNIPPET_HOST_CACHE: '/opt/example/cache' }).cacheFolder).toBe('/opt/example/cache')
  })

  test('each example server finds the cache folder in the machine settings of its own home folder', async () => {
    const server = await RunnerFixture.start(undefined)
    const settings = JSON.parse(readFileSync(path.join(server.folder, '.yckr', 'config.json'), 'utf8'))
    expect(settings).toEqual({ format: 1, cache: { dir: new RunnerSettings().cacheFolder }, launcher: {} })
  })

  test('SNIPPET_HOST_ENGINES names the folder of the staged engines', () => {
    expect(RunnerSettings.fromEnvironment({ SNIPPET_HOST_ENGINES: '/tmp/yckr-engines' }).engineFolder).toBe('/tmp/yckr-engines')
  })

  test('the launcher finds the staged engines in the machine settings of each example server', async () => {
    const settings = RunnerFixture.settings(undefined)
    settings.engineFolder = '/tmp/yckr-engines'
    const server = await ExampleServer.start(RunnerFixture.project(), settings)
    RunnerFixture.servers.push(server)
    const written = JSON.parse(readFileSync(path.join(server.folder, '.yckr', 'config.json'), 'utf8'))
    expect(written.launcher).toEqual({ engineCacheDir: '/tmp/yckr-engines' })
  })

  test('the runner passes no engine folder in the environment, because the launcher does not read one there', () => {
    expect(RunnerSettings.fromEnvironment({ YCKR_CACHE_DIR: '/tmp/yckr-cache' }).passedEnvironment).toEqual({})
  })

  test('the website runs from SNIPPET_HOST_WEBSITE on WEBSITE_PORT', () => {
    expect(RunnerProgram.websiteTarget({ SNIPPET_HOST_WEBSITE: '/srv/website', WEBSITE_PORT: '8040' })).toEqual({ project: '/srv/website', port: '8040' })
  })

  test('the website runs from the image folder on port 8000 by default', () => {
    expect(RunnerProgram.websiteTarget({})).toEqual({ project: '/opt/snippet-host/website', port: '8000' })
  })
})

describe('the example server pair', () => {
  test('the frontend starts against its own project copy and backend', async () => {
    const server = await RunnerFixture.start(undefined)
    const answer = await RunnerFixture.answerOf(server)
    expect(answer.arguments.slice(0, 6)).toEqual(['--kw', '--kw-version', '0.0.0-local', 'start', path.join(server.folder, 'project'), '--backend'])
    expect(answer.arguments.slice(7)).toEqual(['--key-file', path.join(server.folder, 'backend.key'), '--host', '127.0.0.1', '--port', '0'])
  })

  test('the backend gets the same project copy and key file as the frontend', async () => {
    const server = await RunnerFixture.start(undefined)
    const answer = await RunnerFixture.answerOf(server)
    expect(answer.backend.arguments).toEqual([
      '--k', '--k-version', '0.0.0-local', 'serve', path.join(server.folder, 'project'),
      '--production', '--key-file', answer.keyFile, '--port', '0',
      '--profile', 'runner', '--isolation-floor', 'process',
    ])
  })

  test('the profile of the runner gives every request of an example a fresh process', async () => {
    const server = await RunnerFixture.start(undefined)
    const profile = JSON.parse(readFileSync(path.join(server.folder, 'project', 'server', 'application.runner.json'), 'utf8'))
    expect(profile).toEqual({ handlers: { isolation: { mode: 'process' } } })
  })

  test('the key file is readable only by its owner and holds one 32-byte secret', async () => {
    const server = await RunnerFixture.start(undefined)
    const answer = await RunnerFixture.answerOf(server)
    expect(answer.keyMode).toBe(0o600)
    expect(answer.secretLength).toBe(43)
  })

  test('the frontend port is read from the ready line on stderr', async () => {
    const server = await RunnerFixture.start(undefined)
    const answer = await RunnerFixture.answerOf(server)
    expect(server.port).toBe(answer.port)
  })

  test('the frontend port is read from the ready line on stdout', async () => {
    const server = await RunnerFixture.start('stdout')
    const answer = await RunnerFixture.answerOf(server)
    expect(server.port).toBe(answer.port)
  })

  test('stopping the server stops its backend too', async () => {
    const server = await ExampleServer.start(RunnerFixture.project(), RunnerFixture.settings(undefined))
    const answer = await RunnerFixture.answerOf(server)
    await server.stop()
    expect(() => process.kill(answer.backend.pid, 0)).toThrow()
  })

  test('a backend that stops before it is ready fails the start', async () => {
    await expect(RunnerFixture.start('backend-never')).rejects.toThrow('kyckr stopped before it was ready')
  })

  test('a frontend that stops before it is ready fails the start', async () => {
    await expect(RunnerFixture.start('never')).rejects.toThrow('kwyckr stopped before it was ready')
  })
})
