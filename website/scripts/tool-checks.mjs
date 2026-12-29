import { LateCommand } from './late-command.mjs'

/** @typedef {import('./snippet-start-limit.mjs').SnippetStartLimit} SnippetStartLimit */
/** @typedef {(command: string, words: string[], options: {timeout: number}) => Promise<string>} RunCommand */
/** @typedef {{late: boolean, reason: string}} ToolReport */
/** @typedef {'ready' | 'missing' | 'late'} ToolState */

export class ToolChecks {
  static versionFlags = new Map([
    ['javac', '-version'],
    ['kotlinc', '-version'],
    ['kotlinc-js', '-version'],
    ['go', 'version'],
    ['lua', '-v'],
    ['luac', '-v'],
  ])
  static usualVersionFlag = '--version'

  /** @type {Map<string, Promise<boolean>>} */
  #answers = new Map()
  /** @type {RunCommand} */
  #runCommand
  /** @type {SnippetStartLimit} */
  #startLimit

  /**
   * @param {RunCommand} runCommand
   * @param {SnippetStartLimit} startLimit
   */
  constructor(runCommand, startLimit) {
    this.#runCommand = runCommand
    this.#startLimit = startLimit
  }

  /**
   * @param {string[]} tools
   * @returns {Promise<ToolReport | undefined>}
   */
  async report(tools) {
    const states = await this.#states(tools)
    const late = ToolChecks.#withState(tools, states, 'late')
    const missing = ToolChecks.#withState(tools, states, 'missing')
    if (late) return { late: true, reason: `no answer within ${this.#startLimit.milliseconds()} ms: ${late}` }
    if (missing) return { late: false, reason: `toolchain unavailable or failed its bounded startup probe: ${missing}` }
    return undefined
  }

  /**
   * @param {string} tool
   * @returns {Promise<boolean>}
   */
  isReady(tool) {
    const known = this.#answers.get(tool)
    if (known) return known
    const answer = this.#ask(tool)
    this.#answers.set(tool, answer)
    return answer
  }

  /**
   * @param {string} tool
   * @returns {Promise<boolean>}
   */
  async #ask(tool) {
    const words = [ToolChecks.versionFlags.get(tool) ?? ToolChecks.usualVersionFlag]
    try {
      await this.#runCommand(tool, words, { timeout: this.#startLimit.milliseconds() })
      return true
    } catch (error) {
      return ToolChecks.falseUnlessLate(error)
    }
  }

  /**
   * @param {unknown} error
   * @returns {false}
   */
  static falseUnlessLate(error) {
    if (error instanceof LateCommand) throw error
    return false
  }

  /**
   * @param {string[]} tools
   * @returns {Promise<ToolState[]>}
   */
  async #states(tools) {
    /** @type {ToolState[]} */
    const states = []
    for (const tool of tools) states.push(await this.#state(tool))
    return states
  }

  /**
   * @param {string} tool
   * @returns {Promise<ToolState>}
   */
  #state(tool) {
    return this.isReady(tool).then(ready => ready ? 'ready' : 'missing', () => 'late')
  }

  /**
   * @param {string[]} tools
   * @param {ToolState[]} states
   * @param {ToolState} wanted
   * @returns {string}
   */
  static #withState(tools, states, wanted) {
    return tools.filter((_, index) => states[index] === wanted).join(', ')
  }
}
