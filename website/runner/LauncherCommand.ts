import { mkdirSync } from 'node:fs'
import path from 'node:path'
import type { RunnerSettings } from './RunnerSettings.ts'

export class LauncherCommand {
  static readonly LOCALHOST = '127.0.0.1'
  static readonly FRONTEND = '--kw'
  static readonly BACKEND = '--k'
  static readonly COMMAND = 'start'
  static readonly RUNTIME = 'yckr-runtime'
  static readonly PRIVATE_MODE = 0o700

  static start(settings: RunnerSettings, project: string, port: string): string[] {
    return [
      ...settings.launcherCommand,
      LauncherCommand.FRONTEND,
      LauncherCommand.BACKEND,
      `${LauncherCommand.FRONTEND}-version`,
      settings.engineVersion,
      `${LauncherCommand.BACKEND}-version`,
      settings.engineVersion,
      LauncherCommand.COMMAND,
      project,
      '--host',
      LauncherCommand.LOCALHOST,
      '--port',
      port,
    ]
  }

  static environment(folder: string): Record<string, string> {
    return { XDG_RUNTIME_DIR: LauncherCommand.runtimeFolder(folder) }
  }

  static prepare(folder: string): void {
    mkdirSync(LauncherCommand.runtimeFolder(folder), { recursive: true, mode: LauncherCommand.PRIVATE_MODE })
  }

  private static runtimeFolder(folder: string): string {
    return path.join(folder, LauncherCommand.RUNTIME)
  }
}
