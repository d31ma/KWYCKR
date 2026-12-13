import { spawnSync } from 'node:child_process'
import { createHash, randomBytes } from 'node:crypto'
import { chmodSync, copyFileSync, existsSync, mkdirSync, readFileSync, renameSync, writeFileSync } from 'node:fs'
import { basename, dirname, join, resolve } from 'node:path'
import { fileURLToPath } from 'node:url'
import { CargoArtifacts } from './cargo-artifacts.mjs'
import { MachineConfig } from './machine-config.mjs'

export class ProductBinaries {
  static repository = fileURLToPath(new URL('..', import.meta.url))
  static launcherPackage = 'yckr-core'
  static launcherFolder = 'yckr-launcher'
  static backendFolder = 'kyckr-engine'
  static backendSource = 'https://github.com/d31ma/KYCKR'
  static backendRevision = '619efa3d3be9a5838dcbcc38301b416044926a34'
  static backendPackage = 'kyckr-cli'
  static backendFeatures = 'shipped'
  static engineFolder = 'yckr-engines'
  static launcherCacheFolder = 'yckr'
  static cacheHomeVariable = 'XDG_CACHE_HOME'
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
  static oldFrontendVariable = 'TAC_BIN'
  static oldFrontendWarning = 'Warning: TAC_BIN is deprecated and will be removed. Set KWYCKR_BIN to the kwyckr frontend binary instead.\n'

  /** @param {'debug'|'release'} profile @returns {string} */
  static kwyckr(profile = 'debug') {
    const built = CargoArtifacts.path(profile, ProductBinaries.#executable('kwyckr'))
    return ProductBinaries.chosenKwyckr() ?? built
  }

  /** @returns {string|undefined} */
  static chosenKwyckr() {
    return process.env.KWYCKR_BIN || ProductBinaries.#oldFrontend()
  }

  /** @returns {string} */
  static kyckr() {
    return ProductBinaries.#first([process.env.KYCKR_BIN, MachineConfig.engine('kyckr')], '')
  }

  /** @returns {string} */
  static presentKyckr() {
    return ProductBinaries.#present(ProductBinaries.kyckr(), process.env.KYCKR_BIN, ProductBinaries.#missingBackend)
  }

  /** @returns {string} */
  static yckr() {
    return ProductBinaries.#first([process.env.YCKR_BIN], ProductBinaries.#installedLauncher())
  }

  /** @returns {string} */
  static launcher() {
    return ProductBinaries.#present(ProductBinaries.yckr(), process.env.YCKR_BIN, ProductBinaries.#missingLauncher)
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
  static installKyckr() {
    const backend = join(CargoArtifacts.path(ProductBinaries.backendFolder, ProductBinaries.backendRevision), 'bin', ProductBinaries.#executable('kyckr'))
    ProductBinaries.#installBackendWhenMissing(backend)
    return backend
  }

  /** @param {string} root @returns {string[]} */
  static backendInstallArguments(root) {
    return ['install', '--locked', '--git', ProductBinaries.backendSource, '--rev', ProductBinaries.backendRevision, ProductBinaries.backendPackage, '--bin', 'kyckr', '--features', ProductBinaries.backendFeatures, '--root', resolve(root)]
  }

  /** @returns {string} */
  static installLauncher() {
    const launcher = ProductBinaries.#installedLauncher()
    ProductBinaries.#installWhenMissing(launcher)
    return launcher
  }

  /** @param {'debug'|'release'} profile @returns {{binary: string, environment: NodeJS.ProcessEnv}} */
  static wholeApp(profile = 'debug') {
    const cacheRoot = ProductBinaries.engineCache(CargoArtifacts.path(ProductBinaries.engineFolder, profile))
    const backend = ProductBinaries.presentKyckr()
    const launcher = ProductBinaries.launcher()
    ProductBinaries.stageEngines(cacheRoot, { frontend: ProductBinaries.kwyckr(profile), backend })
    return { binary: launcher, environment: ProductBinaries.launcherEnvironment(cacheRoot) }
  }

  /** @param {string} parent @returns {string} */
  static engineCache(parent) {
    return join(parent, ProductBinaries.launcherCacheFolder)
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
    return { ...environment, [ProductBinaries.cacheHomeVariable]: ProductBinaries.#cacheHome(cacheRoot) }
  }

  /** @param {string} cacheRoot @returns {string} */
  static #cacheHome(cacheRoot) {
    if (basename(cacheRoot) !== ProductBinaries.launcherCacheFolder) throw new Error(`yckr reads its engines from a folder named "${ProductBinaries.launcherCacheFolder}" in ${ProductBinaries.cacheHomeVariable}, so the engine cache ${cacheRoot} must come from ProductBinaries.engineCache().`)
    ProductBinaries.#requireNoOtherCache(MachineConfig.launcherEngineCache(), cacheRoot)
    return dirname(cacheRoot)
  }

  /** @param {string|undefined} configured @param {string} cacheRoot */
  static #requireNoOtherCache(configured, cacheRoot) {
    if (configured === undefined || resolve(configured) === resolve(cacheRoot)) return
    throw new Error(`${MachineConfig.shownFile} sets "launcher"."engineCacheDir" to ${configured}, so yckr would run the engines there and not the ones staged in ${cacheRoot}. Remove that setting to run this checkout's engines.`)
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

  /** @returns {string|undefined} */
  static #oldFrontend() {
    const chosen = process.env[ProductBinaries.oldFrontendVariable]
    if (chosen) process.stderr.write(ProductBinaries.oldFrontendWarning)
    return chosen || undefined
  }

  /** @param {(string|undefined)[]} chosen @param {string} fallback @returns {string} */
  static #first(chosen, fallback) {
    return chosen.find(value => value) ?? fallback
  }

  /** @param {string} path @param {string|undefined} chosen @param {(path: string) => string} describe @returns {string} */
  static #present(path, chosen, describe) {
    if (chosen || existsSync(path)) return path
    throw new Error(describe(path))
  }

  /** @param {string} path @returns {string} */
  static #missingBackend(path) {
    return `The whole app needs a kyckr backend built by KYCKR: KYCKR_BIN is not set and "engines"."kyckr" in ${MachineConfig.shownFile} names no file (found "${path}"). Write {"format": 1, "engines": {"kyckr": "<path to kyckr>"}} there or set KYCKR_BIN.`
  }

  /** @param {string} path @returns {string} */
  static #missingLauncher(path) {
    const install = ['cargo', ...ProductBinaries.#installArguments(join(path, '..', '..'))].join(' ')
    return `The whole app needs the yckr launcher: YCKR_BIN is not set and the pinned launcher ${path} is not installed. Install it before the gate with \`${install}\` or set YCKR_BIN.`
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

  /** @param {string} backend */
  static #installBackendWhenMissing(backend) {
    if (existsSync(backend)) return
    const result = spawnSync('cargo', ProductBinaries.backendInstallArguments(join(backend, '..', '..')), { stdio: 'inherit' })
    if (result.status !== 0) throw new Error(`cargo install of kyckr ${ProductBinaries.backendRevision} from ${ProductBinaries.backendSource} failed (${result.status ?? result.signal}).`)
  }

  /** @param {string} root */
  static #cargoInstall(root) {
    const source = ProductBinaries.launcherSource()
    const result = spawnSync('cargo', ProductBinaries.#installArguments(root), { stdio: 'inherit' })
    if (result.status !== 0) throw new Error(`cargo install of yckr ${source.revision} from ${source.url} failed (${result.status ?? result.signal}).`)
  }

  /** @param {string} root @returns {string[]} */
  static #installArguments(root) {
    const source = ProductBinaries.launcherSource()
    return ['install', '--locked', '--git', source.url, '--rev', source.revision, 'yckr', '--root', resolve(root)]
  }

  /** @param {string} cacheRoot @param {string} flag @param {string} engine @param {string} source */
  static #stageEngine(cacheRoot, flag, engine, source) {
    const folder = join(cacheRoot, flag, ProductBinaries.engineVersion, ProductBinaries.#platform())
    const target = join(folder, ProductBinaries.#executable(engine))
    mkdirSync(folder, { recursive: true })
    const sha256 = ProductBinaries.#sha256(source)
    ProductBinaries.#copyWhenChanged(source, target, sha256)
    ProductBinaries.#writeWhenChanged(`${target}.sha256`, `${sha256}\n`)
  }

  /** @param {string} target @returns {string} */
  static #stagedSha256(target) {
    if (!existsSync(target)) return ''
    return ProductBinaries.#sha256(target)
  }

  /** @param {string} file @returns {string} */
  static #stagedText(file) {
    if (!existsSync(file)) return ''
    return readFileSync(file, 'utf8')
  }

  /** @param {string} source @param {string} target @param {string} sha256 */
  static #copyWhenChanged(source, target, sha256) {
    if (ProductBinaries.#stagedSha256(target) === sha256) return
    ProductBinaries.#replace(target, temporary => ProductBinaries.#copyExecutable(source, temporary))
  }

  /** @param {string} file @param {string} text */
  static #writeWhenChanged(file, text) {
    if (ProductBinaries.#stagedText(file) === text) return
    ProductBinaries.#replace(file, temporary => writeFileSync(temporary, text))
  }

  /** @param {string} source @param {string} temporary */
  static #copyExecutable(source, temporary) {
    copyFileSync(source, temporary)
    chmodSync(temporary, ProductBinaries.executableMode)
  }

  /** @param {string} target @param {(temporary: string) => void} write */
  static #replace(target, write) {
    const temporary = `${target}.tmp-${process.pid}-${randomBytes(ProductBinaries.temporaryNameBytes).toString('hex')}`
    write(temporary)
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
