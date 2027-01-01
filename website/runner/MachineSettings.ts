import { mkdirSync, writeFileSync } from 'node:fs'
import path from 'node:path'

export class MachineSettings {
  static readonly FORMAT = 1
  static readonly FOLDER = '.yckr'
  static readonly FILE = 'config.json'

  static write(home: string, cacheFolder: string): void {
    const folder = path.join(home, MachineSettings.FOLDER)
    mkdirSync(folder, { recursive: true })
    writeFileSync(path.join(folder, MachineSettings.FILE), JSON.stringify({ format: MachineSettings.FORMAT, cache: { dir: cacheFolder } }))
  }
}
