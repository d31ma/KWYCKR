import { mkdirSync } from 'node:fs'
import { RunnerSettings } from './RunnerSettings.ts'
import { ServerPair } from './ServerPair.ts'
import { SnippetHost } from './SnippetHost.ts'

export class RunnerProgram {
  static readonly DEFAULT_WEBSITE = '/opt/tachyon/website'
  static readonly DEFAULT_WEBSITE_PORT = '8000'
  static readonly LANGUAGE = 'C.UTF-8'
  static readonly SIGNALS: NodeJS.Signals[] = ['SIGTERM', 'SIGINT']

  static async run(environment: Record<string, string | undefined>): Promise<number> {
    const settings = RunnerSettings.fromEnvironment(environment)
    mkdirSync(settings.temporaryFolder, { recursive: true })
    const host = new SnippetHost(settings)
    console.log(`Snippet host ready at ${host.url()}`)
    const website = await RunnerProgram.startWebsite(environment, settings)
    for (const signal of RunnerProgram.SIGNALS) process.on(signal, () => website.kill(signal))
    const code = await website.exited()
    await website.stop()
    await host.stop()
    return code
  }

  static websiteTarget(environment: Record<string, string | undefined>): { project: string, port: string } {
    return { project: RunnerProgram.websiteFolder(environment), port: RunnerProgram.websitePort(environment) }
  }

  private static startWebsite(environment: Record<string, string | undefined>, settings: RunnerSettings): Promise<ServerPair> {
    return ServerPair.start({
      settings,
      ...RunnerProgram.websiteTarget(environment),
      folder: settings.temporaryFolder,
      environment: RunnerProgram.websiteEnvironment(settings),
      milliseconds: settings.websiteStartMilliseconds,
    })
  }

  private static websiteEnvironment(settings: RunnerSettings): Record<string, string> {
    return {
      ...settings.passedEnvironment,
      PATH: settings.childPath,
      LANG: RunnerProgram.LANGUAGE,
      HOME: settings.temporaryFolder,
      TMPDIR: settings.temporaryFolder,
      TAC_CACHE_DIR: settings.cacheFolder,
    }
  }

  private static websiteFolder(environment: Record<string, string | undefined>): string {
    return environment.SNIPPET_HOST_WEBSITE ?? RunnerProgram.DEFAULT_WEBSITE
  }

  private static websitePort(environment: Record<string, string | undefined>): string {
    return environment.WEBSITE_PORT ?? RunnerProgram.DEFAULT_WEBSITE_PORT
  }
}
