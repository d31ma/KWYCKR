import assert from 'node:assert/strict'
import { spawn, spawnSync } from 'node:child_process'
import { createHash } from 'node:crypto'
import { existsSync, mkdirSync, mkdtempSync, readFileSync, statSync, utimesSync, writeFileSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { join } from 'node:path'
import { test } from 'node:test'
import { ProductBinaries } from './product-binaries.mjs'

class LockSamples {
  static commit = 'cd57e516552b9b0e5c4a496bdc4472c9aaa7e428'

  /** @param {string} source @returns {string} */
  static withSource(source) {
    return `version = 4\n\n[[package]]\nname = "serde"\nversion = "1.0.0"\nsource = "registry+https://github.com/rust-lang/crates.io-index"\n\n[[package]]\nname = "yckr-core"\nversion = "0.1.0"\nsource = "${source}"\n`
  }
}

test('the launcher source is the https address and the full commit after the hash', () => {
  const lock = LockSamples.withSource(`git+https://github.com/d31ma/YCKR?rev=cd57e516#${LockSamples.commit}`)
  assert.deepEqual(ProductBinaries.sourceFromLock(lock), { url: 'https://github.com/d31ma/YCKR', revision: LockSamples.commit })
})

test('a branch or tag query is ignored because the commit is the exact build', () => {
  const lock = LockSamples.withSource(`git+https://example.test/YCKR?branch=develop#${LockSamples.commit}`)
  assert.deepEqual(ProductBinaries.sourceFromLock(lock), { url: 'https://example.test/YCKR', revision: LockSamples.commit })
})

test('a lock file with Windows line endings still gives the launcher source', () => {
  const lock = LockSamples.withSource(`git+https://github.com/d31ma/YCKR?rev=cd57e516#${LockSamples.commit}`).replaceAll('\n', '\r\n')
  assert.equal(ProductBinaries.sourceFromLock(lock).revision, LockSamples.commit)
})

test('a lock file without the yckr-core package is refused', () => {
  assert.throws(() => ProductBinaries.sourceFromLock('version = 4\n\n[[package]]\nname = "serde"\nversion = "1.0.0"\n'), /no yckr-core package with a source/)
})

test('a lock file that names two yckr-core packages is refused', () => {
  const first = LockSamples.withSource(`git+https://github.com/d31ma/YCKR?rev=a#${LockSamples.commit}`)
  const second = `\n[[package]]\nname = "yckr-core"\nversion = "0.2.0"\nsource = "git+https://github.com/d31ma/YCKR?rev=b#${'b'.repeat(40)}"\n`
  assert.throws(() => ProductBinaries.sourceFromLock(first + second), /names 2 yckr-core packages/)
})

test('a yckr-core package that is not a git source is refused', () => {
  assert.throws(() => ProductBinaries.sourceFromLock(LockSamples.withSource('registry+https://github.com/rust-lang/crates.io-index')), /is not a git source/)
})

test('a git source that is not https is refused', () => {
  assert.throws(() => ProductBinaries.sourceFromLock(LockSamples.withSource(`git+ssh://git@github.com/d31ma/YCKR?rev=x#${LockSamples.commit}`)), /is not https/)
})

test('a git source without a 40-character commit is refused', () => {
  assert.throws(() => ProductBinaries.sourceFromLock(LockSamples.withSource('git+https://github.com/d31ma/YCKR?rev=cd57e516#cd57e516')), /40-character commit/)
})

test('the repository lock file names the pinned launcher source', () => {
  const source = ProductBinaries.launcherSource()
  assert.match(source.url, /^https:\/\//)
  assert.match(source.revision, /^[0-9a-f]{40}$/)
})

class EngineChecksum {
  static oldSeconds = 1000000

  /** @returns {{cacheRoot: string, engines: {frontend: string, backend: string}, checksum: string}} */
  static stage() {
    const folder = mkdtempSync(join(tmpdir(), 'product-binaries-checksum-'))
    const engines = { frontend: join(folder, 'frontend'), backend: join(folder, 'backend') }
    writeFileSync(engines.frontend, 'frontend bytes')
    writeFileSync(engines.backend, 'backend bytes')
    const cacheRoot = ProductBinaries.stageEngines(ProductBinaries.engineCache(join(folder, 'cache')), engines)
    const platform = `${ProductBinaries.platformNames[process.platform]}-${ProductBinaries.architectureNames[process.arch]}`
    const backend = process.platform === 'win32' ? 'kyckr.exe' : 'kyckr'
    const checksum = join(cacheRoot, ProductBinaries.backendFlag, ProductBinaries.engineVersion, platform, `${backend}.sha256`)
    return { cacheRoot, engines, checksum }
  }

  /** @param {string} file @returns {string} */
  static sha256(file) {
    return createHash('sha256').update(readFileSync(file)).digest('hex')
  }
}

test('staging an unchanged engine again leaves its checksum file untouched', () => {
  const { cacheRoot, engines, checksum } = EngineChecksum.stage()
  utimesSync(checksum, EngineChecksum.oldSeconds, EngineChecksum.oldSeconds)
  const before = statSync(checksum, { bigint: true })
  ProductBinaries.stageEngines(cacheRoot, engines)
  const after = statSync(checksum, { bigint: true })
  assert.deepEqual([after.ino, after.mtimeNs], [before.ino, before.mtimeNs])
  assert.equal(readFileSync(checksum, 'utf8'), `${EngineChecksum.sha256(engines.backend)}\n`)
})

test('staging a changed engine puts a new checksum file in place by rename', () => {
  const { cacheRoot, engines, checksum } = EngineChecksum.stage()
  const before = statSync(checksum, { bigint: true })
  writeFileSync(engines.backend, 'changed backend bytes')
  ProductBinaries.stageEngines(cacheRoot, engines)
  const after = statSync(checksum, { bigint: true })
  assert.notEqual(after.ino, before.ino)
  assert.equal(readFileSync(checksum, 'utf8'), `${EngineChecksum.sha256(engines.backend)}\n`)
})

test('the whole app runs the chosen launcher with both engines staged in one cache', () => {
  const folder = mkdtempSync(join(tmpdir(), 'product-binaries-app-'))
  writeFileSync(join(folder, 'frontend'), 'frontend bytes')
  writeFileSync(join(folder, 'backend'), 'backend bytes')
  const helper = new URL('./product-binaries.mjs', import.meta.url).href
  const script = `const { ProductBinaries } = await import(${JSON.stringify(helper)}); const app = ProductBinaries.wholeApp('debug'); console.log(JSON.stringify({ binary: app.binary, cache: app.environment.XDG_CACHE_HOME, base: app.environment.YCKR_RELEASE_BASE ?? null }))`
  const environment = { ...process.env, KWYCKR_BIN: join(folder, 'frontend'), KYCKR_BIN: join(folder, 'backend'), YCKR_BIN: join(folder, 'launcher'), CARGO_TARGET_DIR: join(folder, 'target'), YCKR_RELEASE_BASE: 'https://example.test' }
  const result = spawnSync(process.execPath, ['--input-type=module', '-e', script], { env: environment, encoding: 'utf8' })
  assert.equal(result.status, 0, result.stderr)
  assert.deepEqual(JSON.parse(result.stdout), { binary: join(folder, 'launcher'), cache: join(folder, 'target', 'yckr-engines', 'debug'), base: null })
})

class WholeAppRun {
  static chosenVariables = ['KWYCKR_BIN', 'KYCKR_BIN', 'YCKR_BIN', 'TAC_BIN']
  static shellRecorder = { skip: process.platform === 'win32' ? 'the cargo recorder is a shell script' : false }

  /** @returns {string} */
  static folder() {
    const folder = mkdtempSync(join(tmpdir(), 'product-binaries-whole-'))
    mkdirSync(join(folder, 'bin'))
    writeFileSync(join(folder, 'frontend'), 'frontend bytes')
    writeFileSync(join(folder, 'backend'), 'backend bytes')
    writeFileSync(join(folder, 'bin', 'cargo'), `#!/bin/sh\ntouch ${JSON.stringify(join(folder, 'cargo-was-called'))}\nexit 1\n`, { mode: 0o755 })
    return folder
  }

  /** @param {string} folder @param {Record<string, string>} chosen @param {string} call @returns {{status: number|null, stdout: string, stderr: string, cargoCalled: boolean, staged: boolean}} */
  static run(folder, chosen, call = "wholeApp('debug').binary") {
    const helper = new URL('./product-binaries.mjs', import.meta.url).href
    const script = `const { ProductBinaries } = await import(${JSON.stringify(helper)}); console.log(ProductBinaries.${call})`
    const inherited = Object.fromEntries(Object.entries(process.env).filter(([name]) => !WholeAppRun.chosenVariables.includes(name)))
    const environment = { ...inherited, ...chosen, HOME: folder, CARGO_TARGET_DIR: join(folder, 'target'), PATH: `${join(folder, 'bin')}:${process.env.PATH}` }
    const result = spawnSync(process.execPath, ['--input-type=module', '-e', script], { env: environment, encoding: 'utf8' })
    return { status: result.status, stdout: result.stdout.trim(), stderr: result.stderr, cargoCalled: existsSync(join(folder, 'cargo-was-called')), staged: existsSync(join(folder, 'target', 'yckr-engines')) }
  }

  /** @param {string} folder @returns {string} */
  static installedLauncher(folder) {
    const launcher = join(folder, 'target', 'yckr-launcher', ProductBinaries.launcherSource().revision, 'bin', 'yckr')
    mkdirSync(join(launcher, '..'), { recursive: true })
    writeFileSync(launcher, 'launcher bytes')
    return launcher
  }

  /** @param {string} folder @param {string} backend @returns {string} */
  static configuredBackend(folder, backend) {
    mkdirSync(join(folder, '.yckr'))
    writeFileSync(join(folder, '.yckr', 'config.json'), JSON.stringify({ format: 1, engines: { kyckr: backend } }))
    return backend
  }
}

test('the whole app without YCKR_BIN and without the pinned launcher stops at once and never runs cargo', WholeAppRun.shellRecorder, () => {
  const folder = WholeAppRun.folder()
  const result = WholeAppRun.run(folder, { KWYCKR_BIN: join(folder, 'frontend'), KYCKR_BIN: join(folder, 'backend') })
  assert.notEqual(result.status, 0)
  assert.match(result.stderr, /YCKR_BIN is not set and the pinned launcher \S+ is not installed/)
  assert.match(result.stderr, /cargo install --locked --git https:\/\/\S+ --rev [0-9a-f]{40} yckr --root \S+/)
  assert.equal(result.cargoCalled, false)
  assert.equal(result.staged, false)
})

test('the whole app without KYCKR_BIN and without engines.kyckr in the machine config stops at once and never runs cargo', WholeAppRun.shellRecorder, () => {
  const folder = WholeAppRun.folder()
  const result = WholeAppRun.run(folder, { KWYCKR_BIN: join(folder, 'frontend'), YCKR_BIN: join(folder, 'launcher') })
  assert.notEqual(result.status, 0)
  assert.match(result.stderr, /KYCKR_BIN is not set and "engines"."kyckr" in ~\/\.yckr\/config\.json names no file/)
  assert.equal(result.cargoCalled, false)
  assert.equal(result.staged, false)
})

test('the whole app stops when engines.kyckr in the machine config names a missing file', WholeAppRun.shellRecorder, () => {
  const folder = WholeAppRun.folder()
  WholeAppRun.configuredBackend(folder, join(folder, 'missing-kyckr'))
  const result = WholeAppRun.run(folder, { KWYCKR_BIN: join(folder, 'frontend'), YCKR_BIN: join(folder, 'launcher') })
  assert.notEqual(result.status, 0)
  assert.match(result.stderr, /names no file \(found "\S+missing-kyckr"\)/)
  assert.equal(result.staged, false)
})

test('a private environment chooses its cache folder in its own machine config and keeps the other settings', WholeAppRun.shellRecorder, () => {
  const folder = WholeAppRun.folder()
  const backend = WholeAppRun.configuredBackend(folder, join(folder, 'kyckr'))
  const home = join(folder, 'private')
  const script = `import { MachineConfig } from ${JSON.stringify(new URL('./machine-config.mjs', import.meta.url).href)}; console.log(JSON.stringify(MachineConfig.privateEnvironment(${JSON.stringify(home)}, '/chosen/cache')))`
  const result = spawnSync(process.execPath, ['--input-type=module', '-e', script], { env: { HOME: folder, CARGO_HOME: '/chosen/cargo' }, encoding: 'utf8' })
  assert.equal(result.status, 0, result.stderr)
  const environment = JSON.parse(result.stdout)
  assert.deepEqual([environment.HOME, environment.USERPROFILE], [home, home])
  assert.deepEqual([environment.CARGO_HOME, environment.RUSTUP_HOME], ['/chosen/cargo', join(folder, '.rustup')])
  assert.deepEqual(JSON.parse(readFileSync(join(home, '.yckr', 'config.json'), 'utf8')), { format: 1, engines: { kyckr: backend }, cache: { dir: '/chosen/cache' } })
})

test('the whole app stops with the file name when the machine config is not valid JSON', WholeAppRun.shellRecorder, () => {
  const folder = WholeAppRun.folder()
  mkdirSync(join(folder, '.yckr'))
  writeFileSync(join(folder, '.yckr', 'config.json'), '{')
  const result = WholeAppRun.run(folder, { KWYCKR_BIN: join(folder, 'frontend'), YCKR_BIN: join(folder, 'launcher') })
  assert.notEqual(result.status, 0)
  assert.match(result.stderr, /~\/\.yckr\/config\.json is not valid JSON/)
})

test('the launcher for a gate without YCKR_BIN and without the pinned launcher stops at once and never runs cargo', WholeAppRun.shellRecorder, () => {
  const folder = WholeAppRun.folder()
  const result = WholeAppRun.run(folder, {}, 'launcher()')
  assert.notEqual(result.status, 0)
  assert.match(result.stderr, /YCKR_BIN is not set and the pinned launcher \S+ is not installed/)
  assert.equal(result.cargoCalled, false)
})

test('the launcher for a gate is YCKR_BIN when it is set, even before the file exists', WholeAppRun.shellRecorder, () => {
  const folder = WholeAppRun.folder()
  const result = WholeAppRun.run(folder, { YCKR_BIN: join(folder, 'launcher') }, 'launcher()')
  assert.equal(result.status, 0, result.stderr)
  assert.equal(result.stdout, join(folder, 'launcher'))
})

test('the whole app without KYCKR_BIN and YCKR_BIN uses engines.kyckr from the machine config and an installed pinned launcher', WholeAppRun.shellRecorder, () => {
  const folder = WholeAppRun.folder()
  const launcher = WholeAppRun.installedLauncher(folder)
  WholeAppRun.configuredBackend(folder, join(folder, 'backend'))
  const result = WholeAppRun.run(folder, { KWYCKR_BIN: join(folder, 'frontend') })
  assert.equal(result.status, 0, result.stderr)
  assert.equal(result.stdout, launcher)
  assert.equal(result.cargoCalled, false)
  assert.equal(result.staged, true)
})

class StagedBackend {
  static readyMilliseconds = 30000
  static source = ProductBinaries.kyckr()
  static otherSigned = ProductBinaries.kwyckr('debug')
  static launcher = ProductBinaries.yckr()
  static skipReason = StagedBackend.#skipReason()

  /** @returns {string|false} */
  static #skipReason() {
    if (process.platform !== 'darwin') return 'the code signature check is macOS only'
    if (!existsSync(StagedBackend.source)) return `no kyckr engine at "${StagedBackend.source}"; name a KYCKR build in engines.kyckr of ~/.yckr/config.json or set KYCKR_BIN`
    if (!existsSync(StagedBackend.otherSigned)) return `no kwyckr engine at ${StagedBackend.otherSigned}; build it or set KWYCKR_BIN`
    if (!existsSync(StagedBackend.launcher)) return `no yckr launcher at ${StagedBackend.launcher}; install it or set YCKR_BIN`
    return false
  }

  /** @returns {{cacheRoot: string, engines: {frontend: string, backend: string}, staged: string}} */
  static stage() {
    const folder = mkdtempSync(join(tmpdir(), 'product-binaries-stage-'))
    writeFileSync(join(folder, 'frontend'), 'frontend bytes')
    const engines = { frontend: join(folder, 'frontend'), backend: StagedBackend.source }
    const cacheRoot = ProductBinaries.stageEngines(ProductBinaries.engineCache(join(folder, 'cache')), engines)
    return { cacheRoot, engines, staged: join(cacheRoot, 'k', ProductBinaries.engineVersion, `macos-${process.arch}`, 'kyckr') }
  }

  /** @param {string} file @returns {string} */
  static sha256(file) {
    return createHash('sha256').update(readFileSync(file)).digest('hex')
  }

  /** @param {string} file @returns {number|null} */
  static signatureStatus(file) {
    return spawnSync('codesign', ['-v', file], { encoding: 'utf8' }).status
  }

  /** @param {string} name @returns {string} */
  static onePageProject(name) {
    const project = mkdtempSync(join(tmpdir(), `product-binaries-${name}-`))
    mkdirSync(join(project, 'client', 'pages'), { recursive: true })
    writeFileSync(join(project, 'client', 'pages', 'view.html'), `<p>${name}</p>`)
    return project
  }

  /** @param {string} cacheRoot @param {string} name @returns {Promise<{server: import('node:child_process').ChildProcess, ready: boolean, output: string}>} */
  static serve(cacheRoot, name) {
    const args = ['--k', '--k-version', ProductBinaries.engineVersion, 'serve', StagedBackend.onePageProject(name)]
    const server = spawn(StagedBackend.launcher, args, { env: ProductBinaries.launcherEnvironment(cacheRoot), stdio: ['ignore', 'pipe', 'pipe'] })
    return new Promise(resolve => {
      let output = ''
      const timer = setTimeout(() => resolve({ server, ready: false, output: `${output}[not ready in time]` }), StagedBackend.readyMilliseconds)
      const read = (/** @type {string} */ chunk) => { output += chunk; if (ProductBinaries.backendAddress(output)) { clearTimeout(timer); resolve({ server, ready: true, output }) } }
      server.stdout.on('data', read)
      server.stderr.on('data', read)
      server.once('exit', (code, signal) => { clearTimeout(timer); resolve({ server, ready: false, output: `${output}[exit ${code ?? signal}]` }) })
    })
  }

  /** @param {import('node:child_process').ChildProcess} server @returns {Promise<void>} */
  static stop(server) {
    if (server.exitCode !== null || server.signalCode !== null) return Promise.resolve()
    const exited = new Promise(resolve => server.once('exit', resolve))
    server.kill('SIGTERM')
    return exited
  }

  /** @param {string} path @returns {string[]} */
  static running(path) {
    return spawnSync('ps', ['-axo', 'pid=,command='], { encoding: 'utf8' }).stdout.split('\n').filter(line => line.includes(path))
  }
}

test('staging the backend engine again while yckr --k serve runs lets the next yckr --k serve start', { skip: StagedBackend.skipReason }, async () => {
  const { cacheRoot, engines, staged } = StagedBackend.stage()
  assert.equal(StagedBackend.signatureStatus(staged), 0)
  const first = await StagedBackend.serve(cacheRoot, 'first')
  const servers = [first.server]
  try {
    assert.equal(first.ready, true, first.output)
    ProductBinaries.stageEngines(cacheRoot, engines)
    assert.equal(StagedBackend.signatureStatus(staged), 0)
    const second = await StagedBackend.serve(cacheRoot, 'second')
    servers.push(second.server)
    assert.equal(second.ready, true, `the second yckr --k serve did not get ready: ${second.output}`)
    ProductBinaries.stageEngines(cacheRoot, { ...engines, backend: StagedBackend.otherSigned })
    assert.equal(StagedBackend.signatureStatus(staged), 0)
    const other = spawnSync(staged, ['--version'], { encoding: 'utf8' })
    assert.equal(other.status, 0, `the staged engine file, started directly after a different signed engine was staged over it, ended with ${other.status ?? other.signal}: ${other.stderr}`)
    assert.equal(StagedBackend.sha256(staged), StagedBackend.sha256(StagedBackend.otherSigned))
  } finally {
    await Promise.all(servers.map(server => StagedBackend.stop(server)))
  }
  assert.deepEqual(StagedBackend.running(cacheRoot), [])
})

test('staging the same backend engine again does not rewrite the staged file', { skip: StagedBackend.skipReason }, () => {
  const { cacheRoot, engines, staged } = StagedBackend.stage()
  const before = statSync(staged, { bigint: true })
  ProductBinaries.stageEngines(cacheRoot, engines)
  const after = statSync(staged, { bigint: true })
  assert.equal(StagedBackend.signatureStatus(staged), 0)
  assert.deepEqual([after.ino, after.mtimeNs, after.ctimeNs], [before.ino, before.mtimeNs, before.ctimeNs])
  assert.equal(StagedBackend.sha256(staged), StagedBackend.sha256(engines.backend))
})

test('KWYCKR_BIN names the frontend and TAC_BIN is not read', () => {
  const folder = WholeAppRun.folder()
  const result = WholeAppRun.run(folder, { KWYCKR_BIN: '/new/kwyckr', TAC_BIN: '/old/ty' }, 'chosenKwyckr()')
  assert.equal(result.stdout, '/new/kwyckr')
  assert.equal(result.stderr, '')
})

test('an old frontend variable alone names no frontend', () => {
  const folder = WholeAppRun.folder()
  const result = WholeAppRun.run(folder, { TAC_BIN: '/old/ty' }, 'chosenKwyckr()')
  assert.equal(result.stdout, 'undefined')
  assert.equal(result.stderr, '')
})

test('without KWYCKR_BIN no frontend is chosen', () => {
  const folder = WholeAppRun.folder()
  const result = WholeAppRun.run(folder, {}, 'chosenKwyckr()')
  assert.equal(result.stdout, 'undefined')
  assert.equal(result.stderr, '')
})

test('the kyckr engine comes from KYCKR at one full pinned commit with the shipped features', () => {
  assert.match(ProductBinaries.backendRevision, /^[0-9a-f]{40}$/)
  assert.deepEqual(ProductBinaries.backendInstallArguments('/engine'), ['install', '--locked', '--git', 'https://github.com/d31ma/KYCKR', '--rev', ProductBinaries.backendRevision, 'kyckr-cli', '--bin', 'kyckr', '--features', 'shipped', '--root', '/engine'])
})

test('the pinned kyckr engine is a version that gives a handler its settings in APPLICATION_JSON', () => {
  assert.equal(ProductBinaries.backendRevision, '972dc92411bba02f0da2eb6fa19c0aa340c19877')
})

test('installing kyckr runs cargo install once and stops with the pinned commit when it fails', WholeAppRun.shellRecorder, () => {
  const folder = WholeAppRun.folder()
  const result = WholeAppRun.run(folder, {}, 'installKyckr()')
  assert.notEqual(result.status, 0)
  assert.equal(result.cargoCalled, true)
  assert.match(result.stderr, new RegExp(`cargo install of kyckr ${ProductBinaries.backendRevision} from https://github.com/d31ma/KYCKR failed`))
})

test('installing kyckr runs no cargo when the pinned engine is already installed', WholeAppRun.shellRecorder, () => {
  const folder = WholeAppRun.folder()
  const backend = join(folder, 'target', 'kyckr-engine', ProductBinaries.backendRevision, 'bin', 'kyckr')
  mkdirSync(join(backend, '..'), { recursive: true })
  writeFileSync(backend, 'installed backend bytes')
  const result = WholeAppRun.run(folder, {}, 'installKyckr()')
  assert.equal(result.status, 0, result.stderr)
  assert.equal(result.stdout, backend)
  assert.equal(result.cargoCalled, false)
})

test('the whole app stops when the machine config sends yckr to another engine cache', () => {
  const folder = WholeAppRun.folder()
  mkdirSync(join(folder, '.yckr'))
  writeFileSync(join(folder, '.yckr', 'config.json'), JSON.stringify({ format: 1, launcher: { engineCacheDir: join(folder, 'other') } }))
  const result = WholeAppRun.run(folder, { KWYCKR_BIN: join(folder, 'frontend'), KYCKR_BIN: join(folder, 'backend'), YCKR_BIN: join(folder, 'launcher') }, "launcherEnvironment(ProductBinaries.engineCache('/staged')).XDG_CACHE_HOME")
  assert.notEqual(result.status, 0)
  assert.match(result.stderr, /"launcher"\."engineCacheDir"/)
})

test('the whole app gives yckr the staged engine cache through XDG_CACHE_HOME', () => {
  const folder = WholeAppRun.folder()
  const result = WholeAppRun.run(folder, {}, "launcherEnvironment(ProductBinaries.engineCache('/staged')).XDG_CACHE_HOME")
  assert.equal(result.status, 0, result.stderr)
  assert.equal(result.stdout, '/staged')
})

test('the Windows reach script gives yckr the engine cache folder of the whole app', () => {
  const folder = WholeAppRun.folder()
  const text = readFileSync(new URL('./windows/server-reach.ps1', import.meta.url), 'utf8')
  const program = text.match(/\$program = "(.+)"/)?.[1] ?? ''
  const environment = { ...process.env, KWYCKR_BIN: join(folder, 'frontend'), KYCKR_BIN: join(folder, 'backend'), YCKR_BIN: join(folder, 'launcher'), HOME: folder, CARGO_TARGET_DIR: join(folder, 'target') }
  const result = spawnSync(process.execPath, ['--input-type=module', '-e', program, 'fixture', '8080'], { cwd: new URL('..', import.meta.url), env: environment, encoding: 'utf8' })
  assert.equal(result.status, 0, result.stderr)
  assert.equal(JSON.parse(result.stdout).cache, join(folder, 'target', 'yckr-engines', 'debug'))
  assert.match(text, /\$env:XDG_CACHE_HOME = \$app\.cache/)
})
