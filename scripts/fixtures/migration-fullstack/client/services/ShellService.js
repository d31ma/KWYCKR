// @ts-check

@Service
export default class ShellService {
  /** @type {string} */
  headline = 'Full-stack fixture'

  @OnStart
  initialize() {
    if (typeof document !== 'undefined') {
      document.title = this.headline
    }
  }
}
