export class LateCommand extends Error {
  /**
   * @param {string} command
   * @param {number} milliseconds
   */
  constructor(command, milliseconds) {
    super(`${command}: exceeded ${milliseconds}ms`)
    this.name = 'LateCommand'
  }
}
