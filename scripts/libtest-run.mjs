export class LibtestRun {
  static runningLine = /^running (\d+) tests?$/gm

  /** @param {string} output @returns {number} */
  static count(output) {
    return LibtestRun.#sum(output.matchAll(LibtestRun.runningLine))
  }

  /** @param {string} output @param {string[]} filter @returns {string} */
  static checked(output, filter) {
    LibtestRun.#refuseEmpty(LibtestRun.count(output), filter)
    return output
  }

  /** @param {IterableIterator<RegExpMatchArray>} matches @returns {number} */
  static #sum(matches) {
    let total = 0
    for (const match of matches) total += Number(match[1])
    return total
  }

  /** @param {number} count @param {string[]} filter */
  static #refuseEmpty(count, filter) {
    if (count > 0) return
    throw new Error(`The test filter "${filter.join(' ')}" ran no test, so it proves nothing. Check that the test names and the crate are still right.`)
  }
}
