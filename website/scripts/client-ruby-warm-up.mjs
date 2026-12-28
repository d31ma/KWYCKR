import { mkdtempSync, rmSync } from 'node:fs'
import path from 'node:path'

/** @typedef {(command: string, args: string[], options: {timeout: number}) => Promise<string>} CommandRunner */
/** @typedef {{binary: string, scratchRoot: string, startLimit: import('./snippet-start-limit.mjs').SnippetStartLimit}} WarmUpSettings */

export class ClientRubyWarmUp {
  static label = 'Client Ruby runtime, built once before the first Ruby example [rb]'
  static rubyStep = /\[rb[\] ]/
  static folderPrefix = 'client-ruby-warm-up-'
  static buildLimitMilliseconds = 20 * 60_000
  static millisecondsPerSecond = 1000

  /** @type {CommandRunner} */
  #runCommand
  /** @type {(text: string) => void} */
  #report
  /** @type {WarmUpSettings} */
  #settings
  /** @type {Promise<void>|undefined} */
  #started

  /**
   * @param {CommandRunner} runCommand
   * @param {(text: string) => void} report
   * @param {WarmUpSettings} settings
   */
  constructor(runCommand, report, settings) {
    this.#runCommand = runCommand
    this.#report = report
    this.#settings = settings
  }

  /**
   * @param {string} label
   * @returns {boolean}
   */
  static needs(label) {
    return ClientRubyWarmUp.rubyStep.test(label)
  }

  /** @returns {Promise<void>} */
  ready() {
    return this.#startOnce()
  }

  /** @returns {Promise<void>} */
  #startOnce() {
    this.#started ??= this.#warm(Date.now())
    return this.#started
  }

  /**
   * @param {number} startedAt
   * @returns {Promise<void>}
   */
  #warm(startedAt) {
    return this.#buildInScratchProject().then(
      () => this.#report(`  ok  ${ClientRubyWarmUp.label} in ${ClientRubyWarmUp.#secondsSince(startedAt)}`),
      error => this.#report(`  --  ${ClientRubyWarmUp.label} failed after ${ClientRubyWarmUp.#secondsSince(startedAt)}; each Ruby example reports its own result: ${error}`),
    )
  }

  /** @returns {Promise<void>} */
  async #buildInScratchProject() {
    const folder = mkdtempSync(path.join(this.#settings.scratchRoot, ClientRubyWarmUp.folderPrefix))
    try {
      await this.#scaffoldAndBundle(path.join(folder, 'app'))
    } finally {
      rmSync(folder, { recursive: true, force: true })
    }
  }

  /**
   * @param {string} project
   * @returns {Promise<void>}
   */
  async #scaffoldAndBundle(project) {
    const { binary, startLimit } = this.#settings
    const scaffold = ['init', project, '--tac', 'rb', '--yon', 'js', '--skip-tools']
    await this.#runCommand(binary, scaffold, { timeout: startLimit.milliseconds() })
    await this.#runCommand(binary, ['bundle', project], { timeout: startLimit.plus(ClientRubyWarmUp.buildLimitMilliseconds) })
  }

  /**
   * @param {number} startedAt
   * @returns {string}
   */
  static #secondsSince(startedAt) {
    return `${((Date.now() - startedAt) / ClientRubyWarmUp.millisecondsPerSecond).toFixed(1)}s`
  }
}
