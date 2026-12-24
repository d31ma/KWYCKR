import { existsSync, mkdirSync, readFileSync, realpathSync, rmSync, writeFileSync } from 'node:fs'
import path from 'node:path'

export class DocumentStoreStaging {
  static settingsFile = 'server/application.json'
  static systemDiskVariable = 'YCKR_ALLOW_SYSTEM_DISK'

  /**
   * @param {{name: string, code: string}[]} files
   * @returns {string[]}
   */
  static tools(files) {
    const settings = files.find(file => file.name === DocumentStoreStaging.settingsFile)
    if (!settings || !DocumentStoreStaging.isFylo(JSON.parse(settings.code))) return []
    return ['fylo']
  }

  /**
   * @param {{name: string, code: string}[]} files
   * @returns {{env?: NodeJS.ProcessEnv}}
   */
  static serverOptions(files) {
    if (DocumentStoreStaging.tools(files).length === 0) return {}
    return { env: { ...process.env, [DocumentStoreStaging.systemDiskVariable]: '1' } }
  }

  /** @param {string} root */
  static prepare(root) {
    const settingsPath = path.join(root, DocumentStoreStaging.settingsFile)
    if (!existsSync(settingsPath)) return
    const settings = JSON.parse(readFileSync(settingsPath, 'utf8'))
    if (!DocumentStoreStaging.isFylo(settings)) return
    const dataRoot = `${root}.fylo`
    rmSync(dataRoot, { recursive: true, force: true })
    mkdirSync(dataRoot, { recursive: true })
    settings.datasource.url = realpathSync(dataRoot)
    writeFileSync(settingsPath, JSON.stringify(settings))
  }

  /**
   * @param {{datasource?: {driver?: string}}} settings
   * @returns {boolean}
   */
  static isFylo(settings) {
    return settings.datasource?.driver === 'byckr'
  }
}
