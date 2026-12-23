import { existsSync, readFileSync } from 'node:fs'
import { homedir } from 'node:os'
import { join } from 'node:path'

export class MachineConfig {
  static folder = '.yckr'
  static fileName = 'config.json'
  static shownFile = '~/.yckr/config.json'
  static enginesKey = 'engines'
  static launcherKey = 'launcher'
  static engineCacheKey = 'engineCacheDir'
  static cacheKey = 'cache'
  static cacheFolderKey = 'dir'

  /** @returns {string} */
  static file() {
    return join(homedir(), MachineConfig.folder, MachineConfig.fileName)
  }

  /** @param {string} name @returns {string|undefined} */
  static engine(name) {
    const engines = MachineConfig.#engines(MachineConfig.#settings(MachineConfig.file()))
    return MachineConfig.#text(engines[name])
  }

  /** @returns {string|undefined} */
  static launcherEngineCache() {
    const launcher = MachineConfig.#object(MachineConfig.#settings(MachineConfig.file())[MachineConfig.launcherKey])
    return MachineConfig.#text(launcher[MachineConfig.engineCacheKey])
  }

  /** @returns {string} */
  static cacheRoot() {
    const cache = MachineConfig.#object(MachineConfig.#settings(MachineConfig.file())[MachineConfig.cacheKey])
    return MachineConfig.#textOr(cache[MachineConfig.cacheFolderKey], MachineConfig.#defaultCacheRoot())
  }

  /** @returns {string} */
  static #defaultCacheRoot() {
    if (process.platform === 'darwin') return join(homedir(), 'Library', 'Caches', 'Yckr')
    if (process.platform === 'win32') return join(process.env.LOCALAPPDATA || join(homedir(), 'AppData', 'Local'), 'Yckr', 'Cache')
    return join(process.env.XDG_CACHE_HOME || join(homedir(), '.cache'), 'yckr')
  }

  /** @param {unknown} value @param {string} other @returns {string} */
  static #textOr(value, other) {
    return MachineConfig.#text(value) ?? other
  }

  /** @param {string} file @returns {Record<string, unknown>} */
  static #settings(file) {
    if (!existsSync(file)) return {}
    return MachineConfig.#parsed(readFileSync(file, 'utf8'))
  }

  /** @param {string} text @returns {Record<string, unknown>} */
  static #parsed(text) {
    try {
      return MachineConfig.#object(JSON.parse(text))
    } catch (error) {
      throw new Error(`${MachineConfig.shownFile} is not valid JSON: ${/** @type {Error} */ (error).message}`)
    }
  }

  /** @param {Record<string, unknown>} settings @returns {Record<string, unknown>} */
  static #engines(settings) {
    return MachineConfig.#object(settings[MachineConfig.enginesKey])
  }

  /** @param {unknown} value @returns {Record<string, unknown>} */
  static #object(value) {
    if (typeof value !== 'object' || value === null || Array.isArray(value)) return {}
    return /** @type {Record<string, unknown>} */ (value)
  }

  /** @param {unknown} value @returns {string|undefined} */
  static #text(value) {
    if (typeof value !== 'string') return undefined
    return value
  }
}
