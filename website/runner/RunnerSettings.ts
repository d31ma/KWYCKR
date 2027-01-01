import { tmpdir } from 'node:os'
import path from 'node:path'

export class RunnerSettings {
  static readonly DEFAULT_PORT = 8100
  static readonly DEFAULT_PROJECTS = '/opt/snippet-host/snippets'
  static readonly DEFAULT_LAUNCHER = 'yckr'
  static readonly DEFAULT_ENGINE_VERSION = '0.0.0-local'
  static readonly DEFAULT_PATH = '/usr/local/bin:/usr/bin:/bin'
  static readonly SECONDS = 1000
  static readonly MINUTE = 60 * RunnerSettings.SECONDS
  static readonly PASSED_NAMES = ['DOTNET_ROOT', 'JAVA_HOME', 'RUSTUP_HOME', 'CARGO_HOME', 'GOROOT', 'YON_EGRESS_ENFORCEMENT']

  port = RunnerSettings.DEFAULT_PORT
  projectsFolder = RunnerSettings.DEFAULT_PROJECTS
  temporaryFolder = path.join(tmpdir(), 'snippet-host')
  launcherCommand: string[] = [RunnerSettings.DEFAULT_LAUNCHER]
  engineVersion = RunnerSettings.DEFAULT_ENGINE_VERSION
  childPath = RunnerSettings.DEFAULT_PATH
  cacheFolder = path.join(tmpdir(), 'snippet-cache')
  engineFolder: string | undefined = undefined
  passedEnvironment: Record<string, string> = {}
  runsPerMinute = 10
  runsPerDay = 200
  maxServers = 4
  maxActiveRuns = 4
  maxWaitingRuns = 16
  idleMilliseconds = RunnerSettings.MINUTE
  startMilliseconds = 30 * RunnerSettings.SECONDS
  runMilliseconds = 10 * RunnerSettings.SECONDS
  firstRunMilliseconds = 20 * RunnerSettings.SECONDS
  websiteStartMilliseconds = 10 * RunnerSettings.MINUTE
  maxBodyBytes = 16 * 1024
  maxAnswerBytes = 64 * 1024

  static fromEnvironment(environment: Record<string, string | undefined>): RunnerSettings {
    const settings = new RunnerSettings()
    settings.port = Number(environment.SNIPPET_HOST_PORT ?? RunnerSettings.DEFAULT_PORT)
    settings.projectsFolder = environment.SNIPPET_HOST_PROJECTS ?? RunnerSettings.DEFAULT_PROJECTS
    settings.launcherCommand = [RunnerSettings.launcherPath(environment)]
    settings.engineVersion = RunnerSettings.engineVersionOf(environment)
    settings.childPath = environment.PATH ?? RunnerSettings.DEFAULT_PATH
    settings.cacheFolder = environment.SNIPPET_HOST_CACHE ?? settings.cacheFolder
    settings.engineFolder = environment.SNIPPET_HOST_ENGINES
    settings.passedEnvironment = RunnerSettings.passedValues(environment)
    return settings
  }

  private static launcherPath(environment: Record<string, string | undefined>): string {
    return environment.SNIPPET_HOST_YCKR ?? environment.SNIPPET_HOST_TY ?? RunnerSettings.DEFAULT_LAUNCHER
  }

  private static engineVersionOf(environment: Record<string, string | undefined>): string {
    return environment.SNIPPET_HOST_ENGINE_VERSION ?? RunnerSettings.DEFAULT_ENGINE_VERSION
  }

  private static passedValues(environment: Record<string, string | undefined>): Record<string, string> {
    const present = RunnerSettings.PASSED_NAMES.filter(name => environment[name] !== undefined)
    return Object.fromEntries(present.map(name => [name, String(environment[name])]))
  }
}
