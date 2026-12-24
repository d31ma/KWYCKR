@Service
@Lifetime({"value":"prototype"})
export default class ChatRoomService {
  @Needs
  documentTitle

  path = ''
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
