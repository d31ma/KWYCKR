import { cpSync, mkdirSync, mkdtempSync, rmSync } from 'node:fs'
import path from 'node:path'
import { LauncherCommand } from './LauncherCommand.ts'
import { ProcessIsolation } from './ProcessIsolation.ts'
import type { RunnerSettings } from './RunnerSettings.ts'
import { ServerPair } from './ServerPair.ts'

export class ExampleServer {
  static readonly PROJECT = 'project'
  static readonly TEMPORARY = 'tmp'
  static readonly LANGUAGE = 'C.UTF-8'

  lastUsed = 0
  activeRuns = 0
  runsStarted = 0

  private constructor(private readonly pair: ServerPair, readonly folder: string) {}

  get port(): number {
    return this.pair.port
  }

  static async start(projectFolder: string, settings: RunnerSettings): Promise<ExampleServer> {
    const folder = ExampleServer.copyProject(projectFolder, settings.temporaryFolder)
    const pair = await ServerPair.start({
      settings,
      project: path.join(folder, ExampleServer.PROJECT),
      folder,
      port: LauncherCommand.ANY_PORT,
      backendOptions: ProcessIsolation.BACKEND_OPTIONS,
      environment: ExampleServer.environment(folder, settings),
      milliseconds: settings.startMilliseconds,
    }).catch(error => ExampleServer.abandon(folder, error))
    return new ExampleServer(pair, folder)
  }

  async stop(): Promise<void> {
    await this.pair.stop()
    rmSync(this.folder, { recursive: true, force: true })
  }

  private static copyProject(projectFolder: string, temporaryFolder: string): string {
    mkdirSync(temporaryFolder, { recursive: true })
    const folder = mkdtempSync(path.join(temporaryFolder, 'example-'))
    cpSync(projectFolder, path.join(folder, ExampleServer.PROJECT), { recursive: true })
    mkdirSync(path.join(folder, ExampleServer.TEMPORARY))
    ProcessIsolation.write(path.join(folder, ExampleServer.PROJECT))
    return folder
  }

  private static environment(folder: string, settings: RunnerSettings): Record<string, string> {
    return {
      ...settings.passedEnvironment,
      PATH: settings.childPath,
      LANG: ExampleServer.LANGUAGE,
      HOME: folder,
      TMPDIR: path.join(folder, ExampleServer.TEMPORARY),
    }
  }

  private static abandon(folder: string, error: unknown): never {
    rmSync(folder, { recursive: true, force: true })
    throw error
  }
}
