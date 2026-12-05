import { mkdirSync } from 'node:fs'
import type { Subprocess } from 'bun'
import { LauncherCommand } from './LauncherCommand.ts'
import { RunnerSettings } from './RunnerSettings.ts'
import { SnippetHost } from './SnippetHost.ts'

export class RunnerProgram {
  static readonly DEFAULT_WEBSITE = '/opt/tachyon/website'
  static readonly DEFAULT_WEBSITE_PORT = '8000'
  static readonly LANGUAGE = 'C.UTF-8'
  static readonly SIGNALS: NodeJS.Signals[] = ['SIGTERM', 'SIGINT']

  static async run(environment: Record<string, string | undefined>): Promise<number> {
    const settings = RunnerSettings.fromEnvironment(environment)
    mkdirSync(settings.temporaryFolder, { recursive: true })
    LauncherCommand.prepare(settings.temporaryFolder)
    const host = new SnippetHost(settings)
    console.log(`Snippet host ready at ${host.url()}`)
    const website = RunnerProgram.startWebsite(environment, settings)
    for (const signal of RunnerProgram.SIGNALS) process.on(signal, () => website.kill(signal))
    const code = await website.exited
    await host.stop()
    return code
  }

  static websiteCommand(environment: Record<string, string | undefined>, settings: RunnerSettings): string[] {
    return LauncherCommand.start(settings, RunnerProgram.websiteFolder(environment), RunnerProgram.websitePort(environment))
  }

  private static startWebsite(environment: Record<string, string | undefined>, settings: RunnerSettings): Subprocess {
    return Bun.spawn(RunnerProgram.websiteCommand(environment, settings), {
      env: { ...settings.passedEnvironment, PATH: settings.childPath, LANG: RunnerProgram.LANGUAGE, HOME: settings.temporaryFolder, TMPDIR: settings.temporaryFolder, TAC_CACHE_DIR: settings.cacheFolder, ...LauncherCommand.environment(settings.temporaryFolder) },
      stdin: 'ignore',
      stdout: 'inherit',
      stderr: 'inherit',
    })
  }

  private static websiteFolder(environment: Record<string, string | undefined>): string {
    return environment.SNIPPET_HOST_WEBSITE ?? RunnerProgram.DEFAULT_WEBSITE
  }

  private static websitePort(environment: Record<string, string | undefined>): string {
    return environment.WEBSITE_PORT ?? RunnerProgram.DEFAULT_WEBSITE_PORT
  }
}
