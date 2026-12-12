/** @typedef {{ service: Record<string, Function>, view: string, key: string, refresh: () => Promise<void> }} NativeViewTarget */
/** @typedef {{ placeholderId: string, nodeId: string, event: string, value?: unknown }} NativeViewMessage */
/** @typedef {{ x: number, y: number, width: number, height: number }} NativeViewFrame */

class NativeViewRuntime extends (globalThis.HTMLElement ?? Object) {
  /** @type {string} */
  static tagName = 'native-view'
  /** @type {string} */
  static componentTag = 'tachyon-component'
  /** @type {string} */
  static renderedEvent = 'tachyon:rendered'
  /** @type {string} */
  static placeholderPrefix = 'native-view-'
  /** @type {string} */
  static keySeparator = '/'

  /** @type {string} */
  static memberSeparator = '.'
  /** @type {Map<string, NativeViewRuntime>} */
  static shown = new Map()
  /** @type {number} */
  static placeholderCount = 0
  /** @type {boolean} */
  static frameRequested = false
  /** @type {ResizeObserver | null} */
  static resizeObserver = null
  /** @type {boolean} */
  static installed = NativeViewRuntime.#install()

  /** @type {string} */
  #placeholderId = ''
  /** @type {NativeViewDocument | null} */
  #lastDocument = null
  /** @type {string} */
  #lastDocumentText = ''
  /** @type {string} */
  #lastFrameText = ''
  /** @type {boolean} */
  #changedDisplay = false
  /** @type {Promise<void>} */
  #work = Promise.resolve()

  /** @param {NativeViewMessage | string} event @returns {Promise<void>} */
  static receive(event) {
    return Promise.resolve(event).then(NativeViewRuntime.#dispatch).catch(NativeViewRuntime.#report)
  }

  /** @returns {void} */
  connectedCallback() {
    NativeViewRuntime.#afterLayout(() => this.#queue(() => this.#attach()))
  }

  /** @returns {void} */
  disconnectedCallback() {
    NativeViewRuntime.#afterLayout(() => this.#queue(() => this.#detachIfGone()))
  }

  /** @returns {boolean} */
  static #install() {
    if (!NativeViewRuntime.#enabled()) return false
    customElements.define(NativeViewRuntime.tagName, NativeViewRuntime)
    NativeViewRuntime.#listen()
    globalThis.__nativeViewEvent = NativeViewRuntime.receive
    return true
  }

  /** @returns {boolean} */
  static #enabled() {
    return [
      typeof globalThis.__tachyonNativeHostCall === 'function',
      globalThis.__nativeViewsEnabled === true,
      Boolean(globalThis.customElements),
      !globalThis.customElements?.get(NativeViewRuntime.tagName),
    ].every(Boolean)
  }

  /** @returns {void} */
  static #listen() {
    const frames = () => NativeViewRuntime.#requestFrames()
    globalThis.addEventListener('scroll', frames, { capture: true, passive: true })
    globalThis.addEventListener('resize', frames, { passive: true })
    document.addEventListener(NativeViewRuntime.renderedEvent, () => NativeViewRuntime.#refreshAll())
    NativeViewRuntime.resizeObserver = NativeViewRuntime.#newResizeObserver(frames)
  }

  /** @param {() => void} frames @returns {ResizeObserver | null} */
  static #newResizeObserver(frames) {
    return globalThis.ResizeObserver ? new ResizeObserver(frames) : null
  }

  /** @param {() => void} task @returns {void} */
  static #afterLayout(task) {
    requestAnimationFrame(() => task())
  }

  /** @param {unknown} error @returns {void} */
  static #report(error) {
    globalThis.reportError?.(error)
  }

  /** @param {NativeViewMessage | string} event @returns {Promise<void> | undefined} */
  static #dispatch(event) {
    const message = NativeViewRuntime.#message(event)
    const view = NativeViewRuntime.shown.get(message?.placeholderId)
    return view?.#queue(() => view.#tap(message))
  }

  /** @param {NativeViewMessage | string} event @returns {NativeViewMessage} */
  static #message(event) {
    return typeof event === 'string' ? JSON.parse(event) : event
  }

  /** @returns {void} */
  static #refreshAll() {
    for (const view of NativeViewRuntime.shown.values()) view.#queue(() => view.#refresh())
    NativeViewRuntime.#requestFrames()
  }

  /** @returns {void} */
  static #requestFrames() {
    if (NativeViewRuntime.frameRequested) return
    NativeViewRuntime.frameRequested = true
    requestAnimationFrame(() => NativeViewRuntime.#sendFrames())
  }

  /** @returns {void} */
  static #sendFrames() {
    NativeViewRuntime.frameRequested = false
    for (const view of NativeViewRuntime.shown.values()) view.#queue(() => view.#sendFrame())
  }

  /** @returns {string} */
  static #nextPlaceholderId() {
    NativeViewRuntime.placeholderCount += 1
    return `${NativeViewRuntime.placeholderPrefix}${NativeViewRuntime.placeholderCount}`
  }

  /** @param {NativeViewTarget} target @returns {Promise<NativeViewDocument>} */
  static async #build(target) {
    const builder = new NativeViewBuilder()
    const root = await target.service[target.view](builder)
    return builder.toDocument(root)
  }

  /** @param {Element | null} host @param {string} name @returns {Record<string, Function> | null} */
  static #serviceOf(host, name) {
    return host?.tachyonComponent?.instance?.[name] ?? null
  }

  /** @param {Record<string, Function> | null} service @param {string} name @returns {boolean} */
  static #hasMethod(service, name) {
    return typeof service?.[name] === 'function'
  }

  /** @param {NativeViewDocument} document @param {NativeViewMessage} message @returns {string} */
  static #eventMethod(document, message) {
    const node = NativeViewRuntime.#allNodes(document.root).find((candidate) => candidate.id === message.nodeId)
    return NativeViewRuntime.#methodName(node?.events?.[message.event])
  }

  /** @param {NativeViewNode} node @returns {NativeViewNode[]} */
  static #allNodes(node) {
    return [node, ...node.children.flatMap(NativeViewRuntime.#allNodes)]
  }

  /** @param {unknown} method @returns {string} */
  static #methodName(method) {
    if (typeof method === 'string' && method !== '') return method
    throw new TypeError('The native view has no service method for that event.')
  }

  /** @param {NativeViewTarget} target @param {string} method @returns {Promise<void>} */
  static async #callAndRender(target, method) {
    await NativeViewRuntime.#handler(target.service, method).call(target.service)
    await target.refresh()
  }

  /** @param {Record<string, Function>} service @param {string} method @returns {Function} */
  static #handler(service, method) {
    const handler = service[method]
    if (typeof handler === 'function') return handler
    throw new TypeError(`The service has no method '${method}' for the native view.`)
  }

  /** @returns {void} */
  static #handled() {
    document.documentElement.dataset.tachyonEvents = 'handled'
  }

  /** @param {unknown} error @returns {never} */
  static #failed(error) {
    document.documentElement.dataset.tachyonEventError = 'handler_failed'
    throw error
  }

  /** @param {NativeViewFrame} frame @returns {boolean} */
  static #visible(frame) {
    return [
      frame.width > 0,
      frame.height > 0,
      frame.x < globalThis.innerWidth,
      frame.y < globalThis.innerHeight,
      frame.x + frame.width > 0,
      frame.y + frame.height > 0,
    ].every(Boolean)
  }

  /** @param {string} operation @param {object} payload @returns {Promise<unknown>} */
  static #send(operation, payload) {
    return Promise.resolve()
      .then(() => globalThis.__tachyonNativeHostCall(operation, JSON.stringify(payload)))
      .then(NativeViewRuntime.#checked)
  }

  /** @param {unknown} raw @returns {unknown} */
  static #checked(raw) {
    const answer = NativeViewRuntime.#parsed(raw)
    if (answer?.ok === false || answer?.error) throw new Error('The host refused a native view operation.')
    return answer
  }

  /** @param {unknown} raw @returns {unknown} */
  static #parsed(raw) {
    return typeof raw === 'string' && raw !== '' ? JSON.parse(raw) : raw
  }

  /** @param {() => Promise<void> | void} task @returns {Promise<void>} */
  #queue(task) {
    this.#work = this.#work.then(task).catch(NativeViewRuntime.#report)
    return this.#work
  }

  /** @returns {Promise<void> | undefined} */
  #attach() {
    return this.isConnected ? this.#showOrMove() : undefined
  }

  /** @returns {Promise<void> | undefined} */
  #showOrMove() {
    if (NativeViewRuntime.shown.has(this.#placeholderId)) return NativeViewRuntime.#requestFrames()
    return this.#show()
  }

  /** @returns {Promise<void> | undefined} */
  #show() {
    const target = this.#target()
    return target ? this.#showTarget(target) : undefined
  }

  /** @param {NativeViewTarget} target @returns {Promise<void>} */
  async #showTarget(target) {
    const document = await NativeViewRuntime.#build(target)
    this.#placeholderId = NativeViewRuntime.#nextPlaceholderId()
    this.#remember(document)
    this.#hideContent()
    NativeViewRuntime.shown.set(this.#placeholderId, this)
    NativeViewRuntime.resizeObserver?.observe(this)
    await this.#sendShow(target.key, document).catch((error) => this.#undoShow(error))
  }

  /** @param {string} key @param {NativeViewDocument} document @returns {Promise<unknown>} */
  #sendShow(key, document) {
    const frame = this.#frame()
    this.#lastFrameText = this.#frameText(frame)
    return NativeViewRuntime.#send('view.show', { placeholderId: this.#placeholderId, key, document, frame })
  }

  /** @param {unknown} error @returns {void} */
  #undoShow(error) {
    this.#forget()
    this.#revealContent()
    NativeViewRuntime.#report(error)
  }

  /** @returns {NativeViewTarget | null} */
  #target() {
    const host = this.closest(NativeViewRuntime.componentTag)
    const service = NativeViewRuntime.#serviceOf(host, this.#serviceName())
    return NativeViewRuntime.#hasMethod(service, this.#viewName()) ? this.#targetFor(host, service) : null
  }

  /** @param {Element} host @param {Record<string, Function>} service @returns {NativeViewTarget} */
  #targetFor(host, service) {
    const view = this.#viewName()
    const key = [host.dataset.tachyonComponent, this.#serviceName(), view].join(NativeViewRuntime.keySeparator)
    return { service, view, key, refresh: host.tachyonComponent.refresh }
  }

  /** @returns {string} */
  #serviceName() {
    return this.#viewParts()[0]
  }

  /** @returns {string} */
  #viewName() {
    return this.#viewParts()[1]
  }

  /** @returns {[string, string]} */
  #viewParts() {
    const written = this.getAttribute('view') ?? ''
    const at = written.indexOf(NativeViewRuntime.memberSeparator)
    return at < 0 ? ['', ''] : [written.slice(0, at), written.slice(at + 1)]
  }

  /** @param {NativeViewMessage} message @returns {Promise<void>} */
  async #tap(message) {
    const method = NativeViewRuntime.#eventMethod(this.#lastDocument, message)
    const target = this.#target()
    await NativeViewRuntime.#callAndRender(target, method).then(NativeViewRuntime.#handled, NativeViewRuntime.#failed)
    await this.#sendPatch(await NativeViewRuntime.#build(target))
  }

  /** @returns {Promise<void> | undefined} */
  #refresh() {
    const target = this.#target()
    return target ? this.#rebuild(target) : undefined
  }

  /** @param {NativeViewTarget} target @returns {Promise<void>} */
  async #rebuild(target) {
    const document = await NativeViewRuntime.#build(target)
    await this.#patchIfChanged(document)
  }

  /** @param {NativeViewDocument} document @returns {Promise<unknown> | undefined} */
  #patchIfChanged(document) {
    if (JSON.stringify(document) === this.#lastDocumentText) return undefined
    return this.#sendPatch(document)
  }

  /** @param {NativeViewDocument} document @returns {Promise<unknown>} */
  #sendPatch(document) {
    this.#remember(document)
    return NativeViewRuntime.#send('view.patch', { placeholderId: this.#placeholderId, document })
  }

  /** @returns {Promise<unknown> | undefined} */
  #sendFrame() {
    const frame = this.#frame()
    const text = this.#frameText(frame)
    if (text === this.#lastFrameText) return undefined
    this.#lastFrameText = text
    return NativeViewRuntime.#send('view.frame', { placeholderId: this.#placeholderId, ...frame, visible: NativeViewRuntime.#visible(frame) })
  }

  /** @returns {NativeViewFrame} */
  #frame() {
    const box = this.getBoundingClientRect()
    return { x: box.x, y: box.y, width: box.width, height: box.height }
  }

  /** @param {NativeViewFrame} frame @returns {string} */
  #frameText(frame) {
    return JSON.stringify({ ...frame, visible: NativeViewRuntime.#visible(frame) })
  }

  /** @returns {Promise<unknown> | undefined} */
  #detachIfGone() {
    return this.isConnected ? undefined : this.#removeShown()
  }

  /** @returns {Promise<unknown> | undefined} */
  #removeShown() {
    const placeholderId = this.#placeholderId
    if (!NativeViewRuntime.shown.has(placeholderId)) return undefined
    this.#forget()
    this.#revealContent()
    return NativeViewRuntime.#send('view.remove', { placeholderId })
  }

  /** @param {NativeViewDocument} document @returns {void} */
  #remember(document) {
    this.#lastDocument = document
    this.#lastDocumentText = JSON.stringify(document)
  }

  /** @returns {void} */
  #forget() {
    NativeViewRuntime.shown.delete(this.#placeholderId)
    NativeViewRuntime.resizeObserver?.unobserve(this)
    this.#placeholderId = ''
    this.#lastDocument = null
    this.#lastDocumentText = ''
    this.#lastFrameText = ''
  }

  /** @returns {void} */
  #hideContent() {
    this.style.setProperty('visibility', 'hidden')
    this.#blockIfInline()
  }

  /** @returns {void} */
  #blockIfInline() {
    if (getComputedStyle(this).display !== 'inline') return
    this.style.setProperty('display', 'block')
    this.#changedDisplay = true
  }

  /** @returns {void} */
  #revealContent() {
    this.style.removeProperty('visibility')
    this.#restoreDisplay()
  }

  /** @returns {void} */
  #restoreDisplay() {
    if (!this.#changedDisplay) return
    this.style.removeProperty('display')
    this.#changedDisplay = false
  }
}
