import { spawnSync } from 'node:child_process'
import { createHash, randomBytes } from 'node:crypto'
import { chmodSync, copyFileSync, existsSync, mkdirSync, readFileSync, renameSync, writeFileSync } from 'node:fs'
import { join } from 'node:path'
import { fileURLToPath } from 'node:url'
import { CargoArtifacts } from './cargo-artifacts.mjs'

export class ProductBinaries {
  static repository = fileURLToPath(new URL('..', import.meta.url))
  static launcherPackage = 'yckr-core'
  static launcherFolder = 'yckr-launcher'
  static engineFolder = 'yckr-engines'
  static keyFileName = 'backend.key'
  static keyBytes = 32
  static privateFileMode = 0o600
  static executableMode = 0o755
  static temporaryNameBytes = 6
  static engineVersion = '0.0.0-local'
  static frontendFlag = 'kw'
  static backendFlag = 'k'
  static gitPrefix = 'git+'
  static secureScheme = 'https://'
  static commitPattern = /^[0-9a-f]{40}$/
  static sourceLine = /^source = "([^"]*)"\s*$/m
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

  /** @returns {{url: string, revision: string}} */
  static launcherSource() {
    return ProductBinaries.sourceFromLock(readFileSync(join(ProductBinaries.repository, 'Cargo.lock'), 'utf8'))
  }

  /** @param {string} lock @returns {{url: string, revision: string}} */
  static sourceFromLock(lock) {
    const source = ProductBinaries.#packageSource(ProductBinaries.#launcherBlock(lock))
    const parts = ProductBinaries.#gitParts(source)
    return { url: ProductBinaries.#secureAddress(parts.address), revision: ProductBinaries.#commit(parts.commit) }
  }

  /** @returns {string} */
  static installLauncher() {
    const launcher = ProductBinaries.#installedLauncher()
    ProductBinaries.#installWhenMissing(launcher)
    return launcher
  }

  /** @param {'debug'|'release'} profile @returns {{binary: string, environment: NodeJS.ProcessEnv}} */
  static wholeApp(profile = 'debug') {
    const cacheRoot = CargoArtifacts.path(ProductBinaries.engineFolder, profile)
    ProductBinaries.stageEngines(cacheRoot, { frontend: ProductBinaries.kwyckr(profile), backend: ProductBinaries.kyckr(profile) })
    return { binary: ProductBinaries.#launcher(), environment: ProductBinaries.launcherEnvironment(cacheRoot) }
  }

  /** @param {string} folder @returns {string} */
  static keyFile(folder) {
    const file = join(folder, ProductBinaries.keyFileName)
    mkdirSync(folder, { recursive: true })
    writeFileSync(file, randomBytes(ProductBinaries.keyBytes).toString('base64url'), { mode: ProductBinaries.privateFileMode })
    chmodSync(file, ProductBinaries.privateFileMode)
    return file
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
  static #launcher() {
    return process.env.YCKR_BIN || ProductBinaries.installLauncher()
  }

  /** @returns {string} */
  static #installedLauncher() {
    const folder = CargoArtifacts.path(ProductBinaries.launcherFolder, ProductBinaries.launcherSource().revision)
    return join(folder, 'bin', ProductBinaries.#executable('yckr'))
  }

  /** @param {string} lock @returns {string} */
  static #launcherBlock(lock) {
    const name = `name = "${ProductBinaries.launcherPackage}"`
    return ProductBinaries.#onlyBlock(lock.split('[[package]]').filter(block => block.split('\n').map(line => line.trim()).includes(name)))
  }

  /** @param {string[]} blocks @returns {string} */
  static #onlyBlock(blocks) {
    if (blocks.length > 1) throw new Error(`Cargo.lock names ${blocks.length} ${ProductBinaries.launcherPackage} packages, so the pinned yckr launcher is not clear.`)
    return blocks[0] ?? ''
  }

  /** @param {string} block @returns {string} */
  static #packageSource(block) {
    const match = block.match(ProductBinaries.sourceLine)
    if (!match) throw new Error(`Cargo.lock has no ${ProductBinaries.launcherPackage} package with a source, so the pinned yckr launcher is unknown.`)
    return match[1]
  }

  /** @param {string} source @returns {{address: string, commit: string}} */
  static #gitParts(source) {
    if (!source.startsWith(ProductBinaries.gitPrefix)) throw new Error(`The ${ProductBinaries.launcherPackage} source in Cargo.lock is not a git source: ${source}`)
    const [location, commit = ''] = source.slice(ProductBinaries.gitPrefix.length).split('#')
    return { address: location.split('?')[0], commit }
  }

  /** @param {string} address @returns {string} */
  static #secureAddress(address) {
    if (!address.startsWith(ProductBinaries.secureScheme)) throw new Error(`The ${ProductBinaries.launcherPackage} git source in Cargo.lock is not https: ${address}`)
    return address
  }

  /** @param {string} commit @returns {string} */
  static #commit(commit) {
    if (!ProductBinaries.commitPattern.test(commit)) throw new Error(`The ${ProductBinaries.launcherPackage} source in Cargo.lock does not end with a 40-character commit: "${commit}"`)
    return commit
  }

  /** @param {string} launcher */
  static #installWhenMissing(launcher) {
    if (existsSync(launcher)) return
    ProductBinaries.#cargoInstall(join(launcher, '..', '..'))
  }

  /** @param {string} root */
  static #cargoInstall(root) {
    const source = ProductBinaries.launcherSource()
    const args = ['install', '--locked', '--git', source.url, '--rev', source.revision, 'yckr', '--root', root]
    const result = spawnSync('cargo', args, { stdio: 'inherit' })
    if (result.status !== 0) throw new Error(`cargo install of yckr ${source.revision} from ${source.url} failed (${result.status ?? result.signal}).`)
  }

  /** @param {string} cacheRoot @param {string} flag @param {string} engine @param {string} source */
  static #stageEngine(cacheRoot, flag, engine, source) {
    const folder = join(cacheRoot, flag, ProductBinaries.engineVersion, ProductBinaries.#platform())
    const target = join(folder, ProductBinaries.#executable(engine))
    mkdirSync(folder, { recursive: true })
    ProductBinaries.#copyWhenChanged(source, target, ProductBinaries.#stagedSha256(target))
    writeFileSync(`${target}.sha256`, `${ProductBinaries.#sha256(target)}\n`)
  }

  /** @param {string} target @returns {string} */
  static #stagedSha256(target) {
    if (!existsSync(target)) return ''
    return ProductBinaries.#sha256(target)
  }

  /** @param {string} source @param {string} target @param {string} stagedSha256 */
  static #copyWhenChanged(source, target, stagedSha256) {
    if (ProductBinaries.#sha256(source) === stagedSha256) return
    ProductBinaries.#replace(source, target)
  }

  /** @param {string} source @param {string} target */
  static #replace(source, target) {
    const temporary = `${target}.tmp-${process.pid}-${randomBytes(ProductBinaries.temporaryNameBytes).toString('hex')}`
    copyFileSync(source, temporary)
    chmodSync(temporary, ProductBinaries.executableMode)
    renameSync(temporary, target)
  }

  /** @param {string} file @returns {string} */
  static #sha256(file) {
    return createHash('sha256').update(readFileSync(file)).digest('hex')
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
