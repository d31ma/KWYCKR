import { createHash } from 'node:crypto'
import { cpSync, existsSync, mkdirSync, mkdtempSync, readdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs'
import path from 'node:path'
import { ProductBinaries } from '../../scripts/product-binaries.mjs'
import { SupervisedCommand } from '../../scripts/supervised-command.mjs'
import { CommandExamples } from './command-examples.mjs'

/** @typedef {import('./command-examples.mjs').CommandCheck} CommandCheck */
/** @typedef {import('./command-examples.mjs').CommandPlan} CommandPlan */
/** @typedef {{name:string, path:string, sha256:string}} ResolvedBinary */
/** @typedef {{frontend:ResolvedBinary, backend:ResolvedBinary, launcher:ResolvedBinary}} ProductSet */
/** @typedef {import('../../scripts/supervised-command.mjs').CommandResult} CommandResult */
/** @typedef {import('./snippet-start-limit.mjs').SnippetStartLimit} SnippetStartLimit */

export class CommandExampleRun {
  static folderName = 'commands'
  static projectName = 'app'
  static workFolder = 'work'
  static missing = 'missing'
  static onceMilliseconds = 10 * 60 * 1000
  static serverMilliseconds = 3 * 60 * 1000
  static largestServerError = 499
  static outputTailBytes = 4000
  static readyLine = /ready at ((?:https?:\/\/)?[^\s/,]+:\d+)(?=[\s/,])/
  static portOfAddress = /:(\d+)$/
  static localAddress = 'http://127.0.0.1'
  static backendArguments = ['--k', 'serve', '--port', '0']

  /**
   * @param {string} frontend
   * @param {ProductSet} products
   * @param {string} scratchRoot
   * @param {SnippetStartLimit} startLimit
   */
  constructor(frontend, products, scratchRoot, startLimit) {
    this.frontend = frontend
    this.products = products
    this.startLimit = startLimit
    this.root = path.join(scratchRoot, CommandExampleRun.folderName)
    /** @type {string | undefined} */
    this.runFolder = undefined
    /** @type {Promise<string> | undefined} */
    this.scaffold = undefined
    /** @type {Promise<string> | undefined} */
    this.engineCache = undefined
  }

  /** @returns {ProductSet} */
  static resolveProducts() {
    return {
      frontend: CommandExampleRun.#resolved('kwyckr', ProductBinaries.kwyckr('release')),
      backend: CommandExampleRun.#resolved('kyckr', ProductBinaries.presentKyckr()),
      launcher: CommandExampleRun.#resolved('yckr', ProductBinaries.yckr()),
    }
  }

  /**
   * @param {ResolvedBinary} binary
   * @returns {string}
   */
  static describe(binary) {
    return `${binary.name}: ${binary.path} sha256 ${binary.sha256}`
  }

  /**
   * @param {CommandCheck} check
   * @returns {Promise<void>}
   */
  async run(check) {
    const lineRoot = mkdtempSync(path.join(this.#ownFolder(), 'line-'))
    try {
      await this.#runIn(lineRoot, /** @type {Required<CommandPlan>} */ (check.plan))
    } finally {
      rmSync(lineRoot, { recursive: true, force: true })
    }
  }

  /** @returns {string | undefined} */
  finish() {
    const folder = this.runFolder
    this.runFolder = undefined
    this.scaffold = undefined
    this.engineCache = undefined
    CommandExampleRun.#removeOwnFolder(folder)
    return folder
  }

  /** @param {string | undefined} folder */
  static #removeOwnFolder(folder) {
    if (folder === undefined) return
    rmSync(folder, { recursive: true, force: true })
  }

  /** @returns {string} */
  #ownFolder() {
    this.runFolder ??= CommandExampleRun.#newRunFolder(this.root)
    return this.runFolder
  }

  /**
   * @param {string} root
   * @returns {string}
   */
  static #newRunFolder(root) {
    mkdirSync(root, { recursive: true })
    return mkdtempSync(path.join(root, 'run-'))
  }

  /**
   * @param {string} lineRoot
   * @param {Required<CommandPlan>} plan
   */
  async #runIn(lineRoot, plan) {
    const work = await this.#workFolder(lineRoot, plan)
    await this.#bundleFirst(work, plan)
    const environment = await this.#environment(lineRoot, work, plan)
    await this.#runPlan(this.#launcherBinary(), plan, work, environment)
  }

  /**
   * @param {string} lineRoot
   * @param {Required<CommandPlan>} plan
   * @returns {Promise<string>}
   */
  async #workFolder(lineRoot, plan) {
    const work = path.join(lineRoot, CommandExampleRun.workFolder)
    if (plan.kind === 'init') {
      mkdirSync(work)
      return work
    }
    cpSync(await this.#scaffoldProject(), work, { recursive: true })
    return work
  }

  /** @returns {Promise<string>} */
  #scaffoldProject() {
    this.scaffold ??= this.#makeScaffold()
    return this.scaffold
  }

  /** @returns {Promise<string>} */
  async #makeScaffold() {
    const folder = path.join(this.#ownFolder(), 'scaffold')
    mkdirSync(folder)
    const result = await SupervisedCommand.run(this.frontend, ['init', CommandExampleRun.projectName, '--skip-tools'], this.#onceOptions(folder, process.env))
    CommandExampleRun.#requireSuccess(result, 'the project that each command runs in (kwyckr init app --skip-tools)')
    return path.join(folder, CommandExampleRun.projectName)
  }

  /**
   * @param {string} work
   * @param {Required<CommandPlan>} plan
   */
  async #bundleFirst(work, plan) {
    if (!plan.needsBundle) return
    const result = await SupervisedCommand.run(this.frontend, ['bundle'], this.#onceOptions(work, process.env))
    CommandExampleRun.#requireSuccess(result, 'the bundle that a start command serves (kwyckr bundle)')
  }

  /**
   * @param {string} lineRoot
   * @param {string} work
   * @param {Required<CommandPlan>} plan
   * @returns {Promise<NodeJS.ProcessEnv>}
   */
  async #environment(lineRoot, work, plan) {
    this.#pinEngines(lineRoot, work)
    return { ...ProductBinaries.launcherEnvironment(await this.#stagedEngines()), ...plan.environment }
  }

  /**
   * @param {string} lineRoot
   * @param {string} work
   */
  #pinEngines(lineRoot, work) {
    const pin = CommandExamples.pinFile(ProductBinaries.engineVersion)
    writeFileSync(path.join(lineRoot, 'yckr.lock'), pin)
    CommandExampleRun.#pinProject(work, pin)
  }

  /**
   * @param {string} work
   * @param {string} pin
   */
  static #pinProject(work, pin) {
    if (readdirSync(work).length === 0) return
    writeFileSync(path.join(work, 'yckr.lock'), pin)
  }

  /** @returns {Promise<string>} */
  #stagedEngines() {
    this.engineCache ??= this.#stageEngines()
    return this.engineCache
  }

  /** @returns {Promise<string>} */
  async #stageEngines() {
    CommandExampleRun.#requirePresent(this.products.frontend)
    CommandExampleRun.#requirePresent(this.products.backend)
    const cache = ProductBinaries.engineCache(path.join(this.#ownFolder(), 'yckr-cache'))
    return ProductBinaries.stageEngines(cache, { frontend: this.products.frontend.path, backend: this.products.backend.path })
  }

  /** @returns {string} */
  #launcherBinary() {
    CommandExampleRun.#requirePresent(this.products.launcher)
    return this.products.launcher.path
  }

  /**
   * @param {string} binary
   * @param {Required<CommandPlan>} plan
   * @param {string} work
   * @param {NodeJS.ProcessEnv} environment
   */
  async #runPlan(binary, plan, work, environment) {
    if (plan.kind === 'server' && plan.arguments.includes('--kw')) {
      await this.#serveWithBackend(binary, plan.arguments, work, environment)
      return
    }
    if (plan.kind === 'server') {
      await this.#serve(binary, plan.arguments, work, environment)
      return
    }
    const result = await SupervisedCommand.run(binary, plan.arguments, this.#onceOptions(work, environment))
    CommandExampleRun.#requireSuccess(result, 'the command')
  }

  /**
   * @param {string} folder
   * @param {NodeJS.ProcessEnv} environment
   */
  #onceOptions(folder, environment) {
    return { cwd: folder, env: environment, timeoutMilliseconds: this.startLimit.plus(CommandExampleRun.onceMilliseconds) }
  }

  /**
   * @param {string} binary
   * @param {string[]} args
   * @param {string} work
   * @param {NodeJS.ProcessEnv} environment
   */
  async #serveWithBackend(binary, args, work, environment) {
    const backend = await this.#startServer(binary, CommandExampleRun.backendArguments, work, environment)
    /** @type {Error | undefined} */
    let failure
    try {
      await this.#serve(binary, args, work, environment)
    } catch (error) {
      failure = /** @type {Error} */ (error)
    }
    const exitedEarly = backend.exited
    CommandExampleRun.#requireCleanStop(exitedEarly, await backend.stop(), failure)
  }

  /**
   * @param {string} binary
   * @param {string[]} args
   * @param {string} work
   * @param {NodeJS.ProcessEnv} environment
   * @returns {Promise<SupervisedCommand>}
   */
  async #startServer(binary, args, work, environment) {
    const ready = CommandExampleRun.#readySignal()
    const command = await SupervisedCommand.start(binary, this.#withStartLimit(args), {
      cwd: work, env: environment, timeoutMilliseconds: this.startLimit.plus(CommandExampleRun.serverMilliseconds),
      onStdout: ready.listen, onStderr: ready.listen,
    })
    try {
      await this.#readyAddress(command, ready.address)
    } catch (error) {
      CommandExampleRun.#requireCleanStop(command.exited, await command.stop(), /** @type {Error} */ (error))
    }
    return command
  }

  /**
   * @param {string} binary
   * @param {string[]} args
   * @param {string} work
   * @param {NodeJS.ProcessEnv} environment
   */
  async #serve(binary, args, work, environment) {
    const ready = CommandExampleRun.#readySignal()
    const command = await SupervisedCommand.start(binary, this.#withStartLimit(args), {
      cwd: work, env: environment, timeoutMilliseconds: this.startLimit.plus(CommandExampleRun.serverMilliseconds),
      onStdout: ready.listen, onStderr: ready.listen,
    })
    /** @type {Error | undefined} */
    let failure
    try {
      await this.#answers(await this.#readyAddress(command, ready.address))
    } catch (error) {
      failure = /** @type {Error} */ (error)
    }
    const exitedEarly = command.exited
    CommandExampleRun.#requireCleanStop(exitedEarly, await command.stop(), failure)
  }

  /** @param {string[]} args @returns {string[]} */
  #withStartLimit(args) {
    return [...this.startLimit.launcherArguments(), ...args]
  }

  /** @returns {{listen:(chunk:Buffer)=>void, address:Promise<string>}} */
  static #readySignal() {
    let text = ''
    /** @type {(address:string)=>void} */
    let found = () => {}
    const address = new Promise(resolve => { found = resolve })
    const listen = (/** @type {Buffer} */ chunk) => {
      text = (text + chunk).slice(-CommandExampleRun.outputTailBytes)
      const match = text.match(CommandExampleRun.readyLine)
      if (match) found(CommandExampleRun.#urlOf(match[1]))
    }
    return { listen, address: /** @type {Promise<string>} */ (address) }
  }

  /** @param {string} address @returns {string} */
  static #urlOf(address) {
    return /^https?:\/\//.test(address) ? address : `http://${address}`
  }

  /**
   * @param {SupervisedCommand} command
   * @param {Promise<string>} address
   * @returns {Promise<string>}
   */
  async #readyAddress(command, address) {
    const limitMilliseconds = this.startLimit.milliseconds()
    /** @type {ReturnType<typeof setTimeout> | undefined} */
    let timer
    const limit = new Promise((_, reject) => {
      timer = setTimeout(() => reject(new Error(`no "ready at" line within ${limitMilliseconds} ms`)), limitMilliseconds)
    })
    const exit = command.completion.then(result => { throw new Error(`exited before it was ready (${result.status ?? result.signal})`) })
    try {
      return await Promise.race([address, exit, limit])
    } finally {
      clearTimeout(timer)
    }
  }

  /** @param {string} address */
  async #answers(address) {
    const port = address.match(CommandExampleRun.portOfAddress)?.[1]
    const response = await fetch(`${CommandExampleRun.localAddress}:${port}/`, { signal: AbortSignal.timeout(this.startLimit.milliseconds()) })
    await response.arrayBuffer()
    if (response.status > CommandExampleRun.largestServerError) throw new Error(`GET / answered ${response.status}`)
  }

  /**
   * @param {boolean} exitedEarly
   * @param {CommandResult} result
   * @param {Error | undefined} failure
   */
  static #requireCleanStop(exitedEarly, result, failure) {
    if (failure) throw new Error(`${failure.message}\n${CommandExampleRun.#tail(result)}`)
    if (exitedEarly) throw new Error(`the server stopped by itself (${result.status ?? result.signal})\n${CommandExampleRun.#tail(result)}`)
    if (!result.cleanupConfirmed) throw new Error(`the server did not stop cleanly\n${CommandExampleRun.#tail(result)}`)
  }

  /**
   * @param {CommandResult} result
   * @param {string} what
   */
  static #requireSuccess(result, what) {
    if (result.status === 0 && !result.error) return
    throw new Error(`${what} exited ${result.status ?? result.signal}${result.error ? ` (${result.error.message})` : ''}\n${CommandExampleRun.#tail(result)}`)
  }

  /**
   * @param {CommandResult} result
   * @returns {string}
   */
  static #tail(result) {
    return `${result.stdout}${result.stderr}`.slice(-CommandExampleRun.outputTailBytes)
  }

  /** @param {ResolvedBinary} binary */
  static #requirePresent(binary) {
    if (binary.sha256 !== CommandExampleRun.missing) return
    throw new Error(`the ${binary.name} binary is missing at ${binary.path}; build it or set its *_BIN variable (the gate installs nothing)`)
  }

  /**
   * @param {string} name
   * @param {string} file
   * @returns {ResolvedBinary}
   */
  static #resolved(name, file) {
    const resolved = path.resolve(file)
    return { name, path: resolved, sha256: CommandExampleRun.#checksum(resolved) }
  }

  /**
   * @param {string} file
   * @returns {string}
   */
  static #checksum(file) {
    if (!existsSync(file)) return CommandExampleRun.missing
    return createHash('sha256').update(readFileSync(file)).digest('hex')
  }
}
