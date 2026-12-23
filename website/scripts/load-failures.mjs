export class LoadFailures {
  static #longestReason = 160

  /** @type {Map<string, {count: number, reason: string}>} */
  #entries = new Map()
  /** @type {number} */
  #limit

  /** @param {number} limit */
  constructor(limit) {
    this.#limit = limit
  }

  /**
   * @param {string} extension
   * @param {string} message
   * @returns {void}
   */
  add(extension, message) {
    if (this.refusal(extension)) return
    const reason = message.split('\n')[0].slice(0, LoadFailures.#longestReason)
    const entry = this.#entries.get(extension) ?? { count: 0, reason }
    this.#entries.set(extension, { ...entry, count: entry.count + 1 })
  }

  /**
   * @param {string} extension
   * @returns {Error | undefined}
   */
  refusal(extension) {
    const entry = this.#entries.get(extension)
    if (!entry || entry.count < this.#limit) return undefined
    return new Error(`Not executed: the ${extension.slice(1)} toolchain gave up ${entry.count} times under load, so the rest are not attempted: ${entry.reason}`)
  }
}
