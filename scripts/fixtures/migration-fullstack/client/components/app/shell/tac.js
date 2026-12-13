// @ts-check

export default class {
  /** @type {string} */
  headline = 'Full-stack fixture'

  constructor() {
    if (typeof document !== 'undefined') {
      document.title = 'Full-stack fixture'
    }
  }
}
