@Service
export default class StartupService {
  /** @type {TacLoginItem} */
  @Needs
  loginItem;

  /** @type {string} */
  status = "";

  /** @returns {Promise<void>} */
  async turnOn() {
    this.status = await this.loginItem.register();
  }

  /** @returns {Promise<void>} */
  async turnOff() {
    this.status = await this.loginItem.unregister();
  }
}
