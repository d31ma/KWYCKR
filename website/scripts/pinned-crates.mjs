import { execFileSync } from 'node:child_process'
import { dirname, join } from 'node:path'
import { fileURLToPath } from 'node:url'

/** @typedef {{ packages: { name: string, manifest_path: string }[] }} CargoMetadata */

export class PinnedCrates {
  /** @type {string} */
  static repositoryRoot = fileURLToPath(new URL('../..', import.meta.url))
  /** @type {number} */
  static maxMetadataBytes = 256 * 1024 * 1024
  /** @type {Map<string, string> | undefined} */
  static #folders

  /**
   * @param {string} name
   * @returns {string}
   */
  static source(name) {
    const folders = PinnedCrates.#packageFolders()
    return join(PinnedCrates.#folderIn(folders, name), 'src')
  }

  /**
   * @param {Map<string, string>} folders
   * @param {string} name
   * @returns {string}
   */
  static #folderIn(folders, name) {
    const folder = folders.get(name)
    if (!folder) {
      throw new Error(`The package ${name} is not in the workspace's Cargo.lock, so the pinned ${name} sources cannot be read.`)
    }
    return folder
  }

  /** @returns {Map<string, string>} */
  static #packageFolders() {
    return PinnedCrates.#folders ?? PinnedCrates.#loadFolders()
  }

  /** @returns {Map<string, string>} */
  static #loadFolders() {
    PinnedCrates.#folders = PinnedCrates.#foldersOf(PinnedCrates.#metadata())
    return PinnedCrates.#folders
  }

  /**
   * @param {CargoMetadata} metadata
   * @returns {Map<string, string>}
   */
  static #foldersOf(metadata) {
    return new Map(metadata.packages.map(found => [found.name, dirname(found.manifest_path)]))
  }

  /** @returns {CargoMetadata} */
  static #metadata() {
    try {
      return JSON.parse(PinnedCrates.#metadataText())
    } catch (error) {
      throw new Error(`cargo metadata --locked --offline failed, so the pinned DYCKR sources cannot be read: ${error}`)
    }
  }

  /** @returns {string} */
  static #metadataText() {
    return execFileSync('cargo', ['metadata', '--format-version', '1', '--locked', '--offline'], {
      cwd: PinnedCrates.repositoryRoot,
      encoding: 'utf8',
      maxBuffer: PinnedCrates.maxMetadataBytes,
      stdio: ['ignore', 'pipe', 'pipe'],
    })
  }
}
