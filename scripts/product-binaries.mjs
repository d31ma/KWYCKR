import { spawnSync } from 'node:child_process'
import { createHash } from 'node:crypto'
import { chmodSync, copyFileSync, existsSync, mkdirSync, readFileSync, writeFileSync } from 'node:fs'
import { join } from 'node:path'
import { fileURLToPath } from 'node:url'
import { CargoArtifacts } from './cargo-artifacts.mjs'

export class ProductBinaries {
  static repository = fileURLToPath(new URL('..', import.meta.url))
  static launcherSource = 'https://github.com/d31ma/YCKR'
  static launcherFolder = 'yckr-launcher'
  static engineVersion = '0.0.0-local'
  static frontendFlag = 'kw'
  static backendFlag = 'k'
  static pinnedRevision = /git\+https:\/\/github\.com\/d31ma\/YCKR\?rev=([0-9a-f]{40})/
  static backendReady = /ready at (\S+), waiting for a frontend/
  static platformNames = { darwin: 'macos', linux: 'linux', win32: 'windows' }
  static architectureNames = { arm64: 'arm64', x64: 'x64' }

  /** @param {'debug'|'release'} profile @returns {string} */
  static kwyckr(profile = 'debug') {
    const built = CargoArtifacts.path(profile, ProductBinaries.#executable('kwyckr'))
    return ProductBinaries.#first([process.env.KWYCKR_BIN, process.env.TAC_BIN], built)
  }

  /** @param {'debug'|'release'} profile @returns {string} */
  static kyckr(profile = 'debug') {
    const built = CargoArtifacts.path(profile, ProductBinaries.#executable('kyckr'))
    return ProductBinaries.#first([process.env.KYCKR_BIN], built)
  }

  /** @returns {string} */
  static yckr() {
    return ProductBinaries.#first([process.env.YCKR_BIN], ProductBinaries.#installedLauncher())
  }

  /** @returns {string} */
  static launcherRevision() {
    const lock = readFileSync(join(ProductBinaries.repository, 'Cargo.lock'), 'utf8')
    return ProductBinaries.#revisionFrom(lock.match(ProductBinaries.pinnedRevision))
  }

  /** @returns {string} */
  static installLauncher() {
    const launcher = ProductBinaries.#installedLauncher()
    ProductBinaries.#installWhenMissing(launcher)
    return launcher
  }

  /** @param {string} cacheRoot @param {{frontend:string, backend:string}} engines @returns {string} */
  static stageEngines(cacheRoot, engines) {
    ProductBinaries.#stageEngine(cacheRoot, ProductBinaries.frontendFlag, 'kwyckr', engines.frontend)
    ProductBinaries.#stageEngine(cacheRoot, ProductBinaries.backendFlag, 'kyckr', engines.backend)
    return cacheRoot
  }

  /** @param {string} cacheRoot @returns {NodeJS.ProcessEnv} */
  static launcherEnvironment(cacheRoot) {
    const { YCKR_RELEASE_BASE: _ignored, ...environment } = process.env
    return { ...environment, YCKR_CACHE_DIR: cacheRoot }
  }

  /** @param {string} command @param {string} project @param {string[]} rest @returns {string[]} */
  static wholeAppArguments(command, project, rest = []) {
    const version = ProductBinaries.engineVersion
    return ['--kw', '--k', '--kw-version', version, '--k-version', version, command, project, ...rest]
  }

  /** @param {string} output @returns {string|undefined} */
  static backendAddress(output) {
    return output.match(ProductBinaries.backendReady)?.[1]
  }

  /** @param {string} name @returns {string} */
  static #executable(name) {
    return process.platform === 'win32' ? `${name}.exe` : name
  }

  /** @param {(string|undefined)[]} chosen @param {string} fallback @returns {string} */
  static #first(chosen, fallback) {
    return chosen.find(value => value) ?? fallback
  }

  /** @returns {string} */
  static #installedLauncher() {
    const folder = CargoArtifacts.path(ProductBinaries.launcherFolder, ProductBinaries.launcherRevision())
    return join(folder, 'bin', ProductBinaries.#executable('yckr'))
  }

  /** @param {RegExpMatchArray|null} match @returns {string} */
  static #revisionFrom(match) {
    if (!match) throw new Error('Cargo.lock names no YCKR git revision, so the pinned yckr launcher is unknown.')
    return match[1]
  }

  /** @param {string} launcher */
  static #installWhenMissing(launcher) {
    if (existsSync(launcher)) return
    ProductBinaries.#cargoInstall(join(launcher, '..', '..'))
  }

  /** @param {string} root */
  static #cargoInstall(root) {
    const revision = ProductBinaries.launcherRevision()
    const args = ['install', '--locked', '--git', ProductBinaries.launcherSource, '--rev', revision, 'yckr', '--root', root]
    const result = spawnSync('cargo', args, { stdio: 'inherit' })
    if (result.status !== 0) throw new Error(`cargo install of yckr ${revision} failed (${result.status ?? result.signal}).`)
  }

  /** @param {string} cacheRoot @param {string} flag @param {string} engine @param {string} source */
  static #stageEngine(cacheRoot, flag, engine, source) {
    const folder = join(cacheRoot, flag, ProductBinaries.engineVersion, ProductBinaries.#platform())
    const target = join(folder, ProductBinaries.#executable(engine))
    mkdirSync(folder, { recursive: true })
    copyFileSync(source, target)
    chmodSync(target, 0o755)
    writeFileSync(`${target}.sha256`, `${createHash('sha256').update(readFileSync(target)).digest('hex')}\n`)
  }

  /** @returns {string} */
  static #platform() {
    return `${ProductBinaries.#known(ProductBinaries.platformNames, process.platform)}-${ProductBinaries.#known(ProductBinaries.architectureNames, process.arch)}`
  }

  /** @param {Record<string, string>} names @param {string} value @returns {string} */
  static #known(names, value) {
    if (!(value in names)) throw new Error(`yckr has no engine platform name for ${value}.`)
    return names[value]
  }
}
