import { mkdirSync, writeFileSync } from 'node:fs'
import path from 'node:path'

export class ProcessIsolation {
  static readonly MODE = 'process'
  static readonly PROFILE = 'runner'
  static readonly SERVER_FOLDER = 'server'
  static readonly PROFILE_FILE = `application.${ProcessIsolation.PROFILE}.json`
  static readonly BACKEND_OPTIONS = ['--profile', ProcessIsolation.PROFILE, '--isolation-floor', ProcessIsolation.MODE]

  static write(project: string): void {
    const folder = path.join(project, ProcessIsolation.SERVER_FOLDER)
    mkdirSync(folder, { recursive: true })
    writeFileSync(path.join(folder, ProcessIsolation.PROFILE_FILE), JSON.stringify({ handlers: { isolation: { mode: ProcessIsolation.MODE } } }))
  }
}
