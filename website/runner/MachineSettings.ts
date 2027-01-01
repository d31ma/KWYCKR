import { mkdirSync, writeFileSync } from 'node:fs'
import path from 'node:path'
import type { RunnerSettings } from './RunnerSettings.ts'

export class MachineSettings {
  static readonly FORMAT = 1
  static readonly FOLDER = '.yckr'
  static readonly FILE = 'config.json'

  static write(home: string, settings: RunnerSettings): void {
    const folder = path.join(home, MachineSettings.FOLDER)
    mkdirSync(folder, { recursive: true })
    writeFileSync(path.join(folder, MachineSettings.FILE), MachineSettings.text(settings))
  }

  private static text(settings: RunnerSettings): string {
    return JSON.stringify({
      format: MachineSettings.FORMAT,
      cache: { dir: settings.cacheFolder },
      launcher: { engineCacheDir: settings.engineFolder },
    })
  }
}
