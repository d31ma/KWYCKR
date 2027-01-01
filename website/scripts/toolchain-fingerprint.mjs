import { execFile } from 'node:child_process'
import { createHash } from 'node:crypto'
import { createReadStream, existsSync, readdirSync, readFileSync } from 'node:fs'
import path from 'node:path'
import { MachineToolchains } from '../../scripts/machine-toolchains.mjs'

/** @typedef {[string, string[]]} VersionCommand */
/** @typedef {{ name: string, path: string }} NamedBinary */
/** @typedef {import('./snippet-start-limit.mjs').SnippetStartLimit} SnippetStartLimit */

export class ToolchainFingerprint {
  static versionOutputBytes = 1024 * 1024
  static unavailable = 'unavailable'
  static missing = 'missing'
  static ignoredSettings = new Set(['KWYCKR_BIN', 'KYCKR_BIN', 'YCKR_BIN', 'SNIPPETS_CONCURRENCY', 'SNIPPETS_SCRATCH'])
  static settingPrefixes = ['KWYCKR_TEST_', 'SNIPPETS_', 'TAC_', 'YON_']
  static otherSettings = ['RUSTUP_TOOLCHAIN', 'JAVA_HOME', 'DOTNET_ROOT', 'GOROOT', 'EM_CONFIG']
  static inputFiles = [
    'Cargo.lock',
    'rust-toolchain.toml',
    'package.json',
    'bun.lock',
    'website/package.json',
    'website/bun.lock',
    'scripts/release/server-probe.mjs',
    'application.local.json',
  ]
  static verifierFolder = 'website/scripts'

  /** @returns {VersionCommand[]} */
  static versionCommands() {
    const swiftCompiler = MachineToolchains.path('swiftWasmCompiler') ?? 'swiftc'
    return [
      ['rustc', ['-vV']],
      ['rustup', ['target', 'list', '--installed']],
      ['dotnet', ['--version']],
      ['dotnet', ['workload', 'list']],
      [swiftCompiler, ['--version']],
      ['go', ['version']],
      ['tinygo', ['version']],
      ['emcc', ['--version']],
      ['dart', ['--version']],
      ['kotlinc', ['-version']],
      ['kotlinc-js', ['-version']],
      ['javac', ['-version']],
      ['java', ['-version']],
      ['groovyc', ['--version']],
      ['bun', ['--version']],
      ['node', ['--version']],
      ['python3', ['--version']],
      ['php', ['--version']],
      ['ruby', ['--version']],
      ['lua', ['-v']],
      ['luac', ['-v']],
      ['em++', ['--version']],
      ['clang++', ['--version']],
    ]
  }

  /**
   * @param {string} repo
   * @param {NamedBinary[]} binaries
   * @param {SnippetStartLimit} startLimit
   * @returns {Promise<string>}
   */
  static async read(repo, binaries, startLimit) {
    const versions = await Promise.all(ToolchainFingerprint.versionCommands().map(command => ToolchainFingerprint.version(command, startLimit)))
    const parts = [
      ...await ToolchainFingerprint.binaryDigests(binaries),
      ...ToolchainFingerprint.inputDigests(repo),
      ...ToolchainFingerprint.settings(process.env),
      ...versions,
    ]
    return parts.join('\n')
  }

  /**
   * @param {NamedBinary[]} binaries
   * @returns {Promise<string[]>}
   */
  static binaryDigests(binaries) {
    return Promise.all(binaries.map(ToolchainFingerprint.binaryDigest))
  }

  /**
   * @param {NamedBinary} binary
   * @returns {Promise<string>}
   */
  static async binaryDigest(binary) {
    const digest = existsSync(binary.path) ? await ToolchainFingerprint.fileDigest(binary.path) : ToolchainFingerprint.missing
    return `${binary.name} ${digest}`
  }

  /**
   * @param {VersionCommand} command
   * @param {SnippetStartLimit} startLimit
   * @returns {Promise<string>}
   */
  static version([tool, args], startLimit) {
    const options = { timeout: startLimit.milliseconds(), maxBuffer: ToolchainFingerprint.versionOutputBytes }
    return new Promise(resolve => {
      execFile(tool, args, options, (error, stdout, stderr) => {
        const answer = error ? ToolchainFingerprint.problem(error, startLimit) : `${stdout}${stderr}`.trim()
        resolve(`${tool} ${args.join(' ')}: ${answer}`)
      })
    })
  }

  /**
   * @param {import('node:child_process').ExecFileException} error
   * @param {SnippetStartLimit} startLimit
   * @returns {string}
   */
  static problem(error, startLimit) {
    if (error.killed && !error.code) return `no answer within ${startLimit.milliseconds()} ms`
    return ToolchainFingerprint.unavailable
  }

  /**
   * @param {string} file
   * @returns {Promise<string>}
   */
  static fileDigest(file) {
    return new Promise((resolve, reject) => {
      const hash = createHash('sha256')
      createReadStream(file)
        .on('data', chunk => hash.update(chunk))
        .on('error', reject)
        .on('end', () => resolve(hash.digest('hex')))
    })
  }

  /**
   * @param {string} repo
   * @returns {string[]}
   */
  static inputDigests(repo) {
    const verifierFolder = path.join(repo, ToolchainFingerprint.verifierFolder)
    const verifierFiles = readdirSync(verifierFolder).sort()
      .filter(name => name.endsWith('.mjs'))
      .map(name => path.join(ToolchainFingerprint.verifierFolder, name))
    return [...ToolchainFingerprint.inputFiles, ...verifierFiles].map(name => {
      const file = path.join(repo, name)
      const digest = existsSync(file) ? createHash('sha256').update(readFileSync(file)).digest('hex') : ToolchainFingerprint.missing
      return `${name} ${digest}`
    })
  }

  /**
   * @param {NodeJS.ProcessEnv} environment
   * @returns {string[]}
   */
  static settings(environment) {
    return Object.keys(environment)
      .filter(name => ToolchainFingerprint.affectsResults(name))
      .sort()
      .map(name => `${name}=${environment[name]}`)
  }

  /**
   * @param {string} name
   * @returns {boolean}
   */
  static affectsResults(name) {
    if (ToolchainFingerprint.ignoredSettings.has(name)) return false
    if (ToolchainFingerprint.otherSettings.includes(name)) return true
    return ToolchainFingerprint.settingPrefixes.some(prefix => name.startsWith(prefix))
  }
}
