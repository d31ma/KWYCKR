@Service
export default class StartupService {
  @Needs
  loginItem!: TacLoginItem;

  status: string = '';

  async turnOn(): Promise<void> {
    this.status = await this.loginItem.register();
  }

  async turnOff(): Promise<void> {
    this.status = await this.loginItem.unregister();
  }
}
