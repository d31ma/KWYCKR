import { existsSync, readFileSync, writeFileSync } from 'node:fs'
import path from 'node:path'

export class NativeSettings {
  static manifestFile = 'client/manifest.json'
  static manifestSection = 'native'
  static localFile = 'application.local.json'
  static localSection = 'signing'

  /** @param {string} project @param {string} platform @param {Record<string, string|null>} values @returns {string} */
  static setPublic(project, platform, values) {
    const file = path.join(project, NativeSettings.manifestFile)
    return NativeSettings.#merge(file, NativeSettings.manifestSection, platform, values)
  }

  /** @param {string} folder @param {string} platform @param {Record<string, string|null>} values @returns {string} */
  static setSigning(folder, platform, values) {
    const file = path.join(folder, NativeSettings.localFile)
    return NativeSettings.#merge(file, NativeSettings.localSection, platform, values)
  }

  /** @param {string} file @param {string} section @param {string} platform @param {Record<string, string|null>} values @returns {string} */
  static #merge(file, section, platform, values) {
    const settings = NativeSettings.#settings(file)
    const group = NativeSettings.#object(settings[section])
    group[platform] = NativeSettings.#kept({ ...NativeSettings.#object(group[platform]), ...values })
    settings[section] = group
    writeFileSync(file, `${JSON.stringify(settings, null, 2)}\n`)
    return file
  }

  /** @param {string} file @returns {Record<string, unknown>} */
  static #settings(file) {
    if (!existsSync(file)) return {}
    return NativeSettings.#object(JSON.parse(readFileSync(file, 'utf8')))
  }

  /** @param {Record<string, unknown>} values @returns {Record<string, unknown>} */
  static #kept(values) {
    return Object.fromEntries(Object.entries(values).filter(([, value]) => value !== null && value !== undefined))
  }

  /** @param {unknown} value @returns {Record<string, unknown>} */
  static #object(value) {
    if (typeof value !== 'object' || value === null || Array.isArray(value)) return {}
    return /** @type {Record<string, unknown>} */ (value)
  }
}
