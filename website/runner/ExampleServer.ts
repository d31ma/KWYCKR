import { cpSync, mkdirSync, mkdtempSync, rmSync } from 'node:fs'
import path from 'node:path'
import type { Subprocess } from 'bun'
import { LauncherCommand } from './LauncherCommand.ts'
import { ReadyLine } from './ReadyLine.ts'
import type { RunnerSettings } from './RunnerSettings.ts'

export class ExampleServer {
  static readonly ANY_PORT = '0'
  static readonly PROJECT = 'project'
  static readonly TEMPORARY = 'tmp'
  static readonly STOP_MILLISECONDS = 5000
  static readonly LANGUAGE = 'C.UTF-8'
  static readonly ISOLATION = 'process'

  lastUsed = 0
  activeRuns = 0
  runsStarted = 0

  private constructor(readonly port: number, private readonly child: Subprocess<'ignore', 'pipe', 'pipe'>, readonly folder: string) {}

  static async start(projectFolder: string, settings: RunnerSettings): Promise<ExampleServer> {
    const folder = ExampleServer.copyProject(projectFolder, settings.temporaryFolder)
    LauncherCommand.prepare(folder)
    const child = Bun.spawn(ExampleServer.command(folder, settings), {
      env: ExampleServer.environment(folder, settings),
      stdin: 'ignore',
      stdout: 'pipe',
      stderr: 'pipe',
    })
    const port = await ReadyLine.wait(child.stdout, child.stderr, settings.startMilliseconds).catch(error => ExampleServer.abandon(child, folder, error))
    return new ExampleServer(port, child, folder)
  }

  async stop(): Promise<void> {
    this.child.kill()
    await ExampleServer.exitedWithin(this.child, ExampleServer.STOP_MILLISECONDS)
    rmSync(this.folder, { recursive: true, force: true })
  }

  private static copyProject(projectFolder: string, temporaryFolder: string): string {
    mkdirSync(temporaryFolder, { recursive: true })
    const folder = mkdtempSync(path.join(temporaryFolder, 'example-'))
    cpSync(projectFolder, path.join(folder, ExampleServer.PROJECT), { recursive: true })
    mkdirSync(path.join(folder, ExampleServer.TEMPORARY))
    return folder
  }

  private static command(folder: string, settings: RunnerSettings): string[] {
    return LauncherCommand.start(settings, path.join(folder, ExampleServer.PROJECT), ExampleServer.ANY_PORT)
  }

  private static environment(folder: string, settings: RunnerSettings): Record<string, string> {
    return {
      ...settings.passedEnvironment,
      PATH: settings.childPath,
      LANG: ExampleServer.LANGUAGE,
      HOME: folder,
      TMPDIR: path.join(folder, ExampleServer.TEMPORARY),
      TAC_CACHE_DIR: settings.cacheFolder,
      YON_ISOLATION: ExampleServer.ISOLATION,
      ...LauncherCommand.environment(folder),
    }
  }

  private static async abandon(child: Subprocess<'ignore', 'pipe', 'pipe'>, folder: string, error: unknown): Promise<never> {
    child.kill()
    await ExampleServer.exitedWithin(child, ExampleServer.STOP_MILLISECONDS)
    rmSync(folder, { recursive: true, force: true })
    throw error
  }

  private static async exitedWithin(child: Subprocess<'ignore', 'pipe', 'pipe'>, milliseconds: number): Promise<void> {
    const exited = await Promise.race([child.exited.then(() => true), Bun.sleep(milliseconds).then(() => false)])
    ExampleServer.forceUnless(child, exited)
    await child.exited
  }

  private static forceUnless(child: Subprocess<'ignore', 'pipe', 'pipe'>, exited: boolean): void {
    if (exited) return
    child.kill('SIGKILL')
  }
}
