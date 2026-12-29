import assert from 'node:assert/strict'

/** @typedef {{readinessTimeoutMilliseconds: number, requestTimeoutMilliseconds: number, timeoutMilliseconds: number}} StartOptions */

export class SnippetStartLimit {
  static option = '--start-limit='
  static pattern = /^[1-9][0-9]{0,3}$/
  static usage = 'Use --start-limit=<seconds> with a whole number from 1 to 9999, for example --start-limit=300'
  static defaultSeconds = '120'
  static millisecondsPerSecond = 1000
  static probeMilliseconds = 20 * 60 * 1000
  static launcherOption = '--start-limit'
  static launcherMaximumSeconds = 3600

  /** @type {number} */
  seconds

  /** @param {number} seconds */
  constructor(seconds) {
    this.seconds = seconds
  }

  /**
   * @param {string|undefined} text
   * @returns {SnippetStartLimit}
   */
  static parse(text) {
    return SnippetStartLimit.#fromText(text ?? SnippetStartLimit.defaultSeconds)
  }

  /**
   * @param {string[]} words
   * @returns {SnippetStartLimit}
   */
  static fromArguments(words) {
    const argument = words.find(word => word.startsWith(SnippetStartLimit.option))
    return SnippetStartLimit.parse(argument?.slice(SnippetStartLimit.option.length))
  }

  /** @returns {number} */
  milliseconds() {
    return this.seconds * SnippetStartLimit.millisecondsPerSecond
  }

  /**
   * @param {number} workMilliseconds
   * @returns {number}
   */
  plus(workMilliseconds) {
    return this.milliseconds() + workMilliseconds
  }

  /** @returns {StartOptions} */
  probeOptions() {
    return {
      readinessTimeoutMilliseconds: this.milliseconds(),
      requestTimeoutMilliseconds: this.milliseconds(),
      timeoutMilliseconds: this.plus(SnippetStartLimit.probeMilliseconds),
    }
  }

  /** @returns {string[]} */
  launcherArguments() {
    return [SnippetStartLimit.launcherOption, String(Math.min(this.seconds, SnippetStartLimit.launcherMaximumSeconds))]
  }

  /** @returns {string} */
  describe() {
    return `${this.seconds} s for a server or tool to start (--start-limit=<seconds> changes it)`
  }

  /**
   * @param {string} text
   * @returns {SnippetStartLimit}
   */
  static #fromText(text) {
    assert.ok(SnippetStartLimit.pattern.test(text), `${SnippetStartLimit.usage}, not "${text}"`)
    return new SnippetStartLimit(Number(text))
  }
}
