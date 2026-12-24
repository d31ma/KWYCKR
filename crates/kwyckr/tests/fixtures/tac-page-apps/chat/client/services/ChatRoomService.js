@Service
@NeedsAll
@Lifetime({"value":"prototype"})
export default class ChatRoomService {
  @Needs
  documentTitle

  /** @type {string} */
  path
  state = 'Waiting'

  @OnStart
  open() {
    this.#name()
    this.state = 'Ready'
  }

  #name() {
    if (this.path.endsWith('/named')) this.documentTitle.set('Title from the service')
  }
}
