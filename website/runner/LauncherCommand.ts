import type { BackendLink } from './BackendLink.ts'
import type { RunnerSettings } from './RunnerSettings.ts'

export class LauncherCommand {
  static readonly LOCALHOST = '127.0.0.1'
  static readonly FRONTEND = '--kw'
  static readonly BACKEND = '--k'
  static readonly ANY_PORT = '0'
  static readonly KEY_FILE = '--key-file'
  static readonly PORT = '--port'

  static backend(settings: RunnerSettings, project: string, keyFile: string, options: string[]): string[] {
    return [
      ...settings.launcherCommand,
      LauncherCommand.BACKEND,
      `${LauncherCommand.BACKEND}-version`,
      settings.engineVersion,
      'serve',
      project,
      '--production',
      LauncherCommand.KEY_FILE,
      keyFile,
      LauncherCommand.PORT,
      LauncherCommand.ANY_PORT,
      ...options,
    ]
  }

  static frontend(settings: RunnerSettings, project: string, backend: BackendLink, port: string): string[] {
    return [
      ...settings.launcherCommand,
      LauncherCommand.FRONTEND,
      `${LauncherCommand.FRONTEND}-version`,
      settings.engineVersion,
      'start',
      project,
      '--backend',
      backend.url,
      LauncherCommand.KEY_FILE,
      backend.keyFile,
      '--host',
      LauncherCommand.LOCALHOST,
      LauncherCommand.PORT,
      port,
    ]
  }
}
