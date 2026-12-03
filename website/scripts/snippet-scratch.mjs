import { existsSync, mkdirSync, readdirSync, rmSync, statSync, writeFileSync } from 'node:fs'
import path from 'node:path'

export class SnippetScratch {
  static variable = 'TAC_SNIPPETS_SCRATCH'
  static markerName = '.snippets-scratch'
  static markerText = 'This folder was created by website/scripts/verify-snippets.mjs. It removes its own folders here after 7 days.\n'
  static folderLifetimeMilliseconds = 7 * 24 * 60 * 60 * 1000
  static missingMessage = 'Set TAC_SNIPPETS_SCRATCH to the folder for the build output of this run, on a build disk. verify-snippets never uses the system temporary folder.'

  /**
   * @param {NodeJS.ProcessEnv} environment
   * @returns {string}
   */
  static root(environment) {
    return path.resolve(SnippetScratch.#required(environment[SnippetScratch.variable]))
  }

  /**
   * @param {string} root
   * @returns {string}
   */
  static prepare(root) {
    SnippetScratch.#createWithMarker(root)
    return root
  }

  /**
   * @param {string} root
   * @returns {boolean}
   */
  static isOwned(root) {
    return existsSync(path.join(root, SnippetScratch.markerName))
  }

  /**
   * @param {string} root
   * @param {number} [now]
   * @returns {string[]}
   */
  static removeOldFolders(root, now = Date.now()) {
    const old = SnippetScratch.#oldFolders(root, now)
    old.forEach(SnippetScratch.#remove)
    return old
  }

  /**
   * @param {string | undefined} value
   * @returns {string}
   */
  static #required(value) {
    if (!value) throw new Error(SnippetScratch.missingMessage)
    return value
  }

  /** @param {string} root */
  static #createWithMarker(root) {
    if (existsSync(root)) return
    mkdirSync(root, { recursive: true })
    writeFileSync(path.join(root, SnippetScratch.markerName), SnippetScratch.markerText)
  }

  /**
   * @param {string} root
   * @param {number} now
   * @returns {string[]}
   */
  static #oldFolders(root, now) {
    if (!SnippetScratch.isOwned(root)) return []
    const folders = readdirSync(root, { withFileTypes: true }).filter(entry => entry.isDirectory() && !entry.name.startsWith('.'))
    return folders.map(entry => path.join(root, entry.name)).filter(folder => SnippetScratch.#isOld(folder, now))
  }

  /**
   * @param {string} folder
   * @param {number} now
   * @returns {boolean}
   */
  static #isOld(folder, now) {
    try {
      return now - statSync(folder).mtimeMs > SnippetScratch.folderLifetimeMilliseconds
    } catch {
      return false
    }
  }

  /** @param {string} folder */
  static #remove(folder) {
    rmSync(folder, { recursive: true, force: true })
  }
}
