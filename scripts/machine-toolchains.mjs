import { existsSync, readFileSync, writeFileSync } from 'node:fs'
import { dirname, isAbsolute, join, resolve } from 'node:path'
import { fileURLToPath } from 'node:url'

export class MachineToolchains {
  static fileName = 'application.local.json'
  static section = 'toolchains'
  static repositoryRoot = resolve(dirname(fileURLToPath(import.meta.url)), '..')

  /** @param {string} key @param {string} [start] @returns {string|undefined} */
  static path(key, start = process.cwd()) {
    const file = MachineToolchains.nearest(start)
    if (file === undefined) return undefined
    return MachineToolchains.#resolved(file, MachineToolchains.#toolchains(file)[key])
  }

  /** @param {string} key @param {string} [start] @returns {boolean} */
  static exists(key, start = process.cwd()) {
    const path = MachineToolchains.path(key, start)
    return path !== undefined && existsSync(path)
  }

  /** @param {string} key @param {string} value @param {string} [folder] @returns {string} */
  static set(key, value, folder = MachineToolchains.repositoryRoot) {
    const file = join(folder, MachineToolchains.fileName)
    const settings = MachineToolchains.#settings(file)
    settings[MachineToolchains.section] = { ...MachineToolchains.#toolchains(file), [key]: value }
    writeFileSync(file, `${JSON.stringify(settings, null, 2)}\n`)
    return file
  }

  /** @param {string} start @returns {string|undefined} */
  static nearest(start) {
    let folder = resolve(start)
    while (!existsSync(join(folder, MachineToolchains.fileName))) {
      const parent = dirname(folder)
      if (parent === folder) return undefined
      folder = parent
    }
    return join(folder, MachineToolchains.fileName)
  }

  /** @param {string} file @returns {Record<string, unknown>} */
  static #toolchains(file) {
    return MachineToolchains.#object(MachineToolchains.#settings(file)[MachineToolchains.section])
  }

  /** @param {string} file @returns {Record<string, unknown>} */
  static #settings(file) {
    if (!existsSync(file)) return {}
    return MachineToolchains.#object(JSON.parse(readFileSync(file, 'utf8')))
  }

  /** @param {unknown} value @returns {Record<string, unknown>} */
  static #object(value) {
    if (typeof value !== 'object' || value === null || Array.isArray(value)) return {}
    return /** @type {Record<string, unknown>} */ (value)
  }

  /** @param {string} file @param {unknown} value @returns {string|undefined} */
  static #resolved(file, value) {
    if (typeof value !== 'string') return undefined
    if (isAbsolute(value)) return value
    return resolve(dirname(file), value)
  }

  /** @param {string[]} words @returns {void} */
  static main(words) {
    const [command, key, value] = words
    if (command === 'get' && key) return MachineToolchains.#print(key)
    if (command !== 'set' || !key || !value) throw new Error('usage: node scripts/machine-toolchains.mjs set <key> <path> | get <key>')
    console.log(`${key} -> ${MachineToolchains.set(key, value)}`)
  }

  /** @param {string} key @returns {void} */
  static #print(key) {
    const path = MachineToolchains.path(key)
    if (path === undefined) throw new Error(`${MachineToolchains.fileName} names no toolchains.${key}`)
    console.log(path)
  }
}

if (process.argv[1] === fileURLToPath(import.meta.url)) MachineToolchains.main(process.argv.slice(2))
