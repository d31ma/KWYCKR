import { afterEach, describe, expect, test } from 'bun:test'
import { mkdirSync, mkdtempSync, rmSync, statSync } from 'node:fs'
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
    const response = await fetch(`http://127.0.0.1:${server.port}/`)
    return await response.json() as Record<string, any>
  }
}

afterEach(async () => {
  await Promise.all(RunnerFixture.servers.splice(0).map(server => server.stop()))
  for (const folder of RunnerFixture.folders.splice(0)) rmSync(folder, { recursive: true, force: true })
})

describe('the snippet runner launcher command', () => {
  test('it starts the whole app through yckr with both engines at the staged version', () => {
    const settings = new RunnerSettings()
    expect(LauncherCommand.start(settings, '/opt/example', '0')).toEqual([
      'yckr', '--kw', '--k', '--kw-version', '0.0.0-local', '--k-version', '0.0.0-local',
      'start', '/opt/example', '--host', '127.0.0.1', '--port', '0',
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

  test('the runner passes the staged engine cache to the launcher', () => {
    expect(RunnerSettings.fromEnvironment({ YCKR_CACHE_DIR: '/tmp/yckr-cache' }).passedEnvironment).toEqual({ YCKR_CACHE_DIR: '/tmp/yckr-cache' })
  })

  test('the launcher runtime folder is inside the folder it is given', () => {
    expect(LauncherCommand.environment('/tmp/snippet-host')).toEqual({ XDG_RUNTIME_DIR: '/tmp/snippet-host/yckr-runtime' })
  })

  test('the website starts through yckr on its own port', () => {
    const settings = RunnerSettings.fromEnvironment({ SNIPPET_HOST_YCKR: '/usr/local/bin/yckr' })
    expect(RunnerProgram.websiteCommand({ SNIPPET_HOST_WEBSITE: '/opt/tachyon/website', WEBSITE_PORT: '8000' }, settings)).toEqual([
      '/usr/local/bin/yckr', '--kw', '--k', '--kw-version', '0.0.0-local', '--k-version', '0.0.0-local',
      'start', '/opt/tachyon/website', '--host', '127.0.0.1', '--port', '8000',
    ])
  })
})

describe('the example server ready line', () => {
  test('an example server starts through the launcher with its own project copy', async () => {
    const server = await RunnerFixture.start(undefined)
    const answer = await RunnerFixture.answerOf(server)
    expect(answer.arguments).toEqual([
      '--kw', '--k', '--kw-version', '0.0.0-local', '--k-version', '0.0.0-local',
      'start', path.join(server.folder, 'project'), '--host', '127.0.0.1', '--port', '0',
    ])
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

  test('the launcher gets a private runtime folder for its backend rendezvous', async () => {
    const server = await RunnerFixture.start(undefined)
    const answer = await RunnerFixture.answerOf(server)
    expect(path.dirname(answer.runtimeFolder)).toBe(server.folder)
    expect(statSync(answer.runtimeFolder).mode & 0o777).toBe(0o700)
  })

  test('a launcher that stops before it is ready fails the start', async () => {
    await expect(RunnerFixture.start('never')).rejects.toThrow('The example server stopped before it was ready')
  })
})
