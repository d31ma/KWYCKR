/** @typedef {{ id: string, kind: string, properties: Record<string, string>, events: Record<string, string>, children: NativeViewNode[] }} NativeViewNode */
/** @typedef {NativeViewNode & { onTap(method: string): NativeViewNode }} NativeViewButton */
/** @typedef {{ version: number, root: NativeViewNode }} NativeViewDocument */

class NativeViewBuilder {
  /** @type {number} */
  static version = 1
  /** @type {string} */
  static verticalStackKind = 'verticalStack'
  /** @type {string} */
  static textKind = 'text'
  /** @type {string} */
  static buttonKind = 'button'
  /** @type {string} */
  static tapEvent = 'tap'

  /** @param {string} id @param {readonly NativeViewNode[]} children @returns {NativeViewNode} */
  verticalStack(id, children) {
    const copied = NativeViewBuilder.#childList(children)
    return NativeViewBuilder.#node(id, NativeViewBuilder.verticalStackKind, {}, copied)
  }

  /** @param {string} id @param {string} text @returns {NativeViewNode} */
  text(id, text) {
    return NativeViewBuilder.#node(id, NativeViewBuilder.textKind, { text: String(text) }, [])
  }

  /** @param {string} id @param {string} label @returns {NativeViewButton} */
  button(id, label) {
    const node = NativeViewBuilder.#node(id, NativeViewBuilder.buttonKind, { label: String(label) }, [])
    return NativeViewBuilder.#withTapMethod(node)
  }

  /** @param {NativeViewNode} root @returns {NativeViewDocument} */
  toDocument(root) {
    const plain = NativeViewBuilder.#plainNode(root)
    return { version: NativeViewBuilder.version, root: plain }
  }

  /** @param {string} id @param {string} kind @param {Record<string, string>} properties @param {NativeViewNode[]} children @returns {NativeViewNode} */
  static #node(id, kind, properties, children) {
    const checkedId = NativeViewBuilder.#name(id, 'A native view node needs an id.')
    return { id: checkedId, kind, properties, events: {}, children }
  }

  /** @param {NativeViewNode} node @returns {NativeViewButton} */
  static #withTapMethod(node) {
    Object.defineProperty(node, 'onTap', { value: NativeViewBuilder.#tapSetter(node) })
    return node
  }

  /** @param {NativeViewNode} node @returns {(method: string) => NativeViewNode} */
  static #tapSetter(node) {
    return (method) => NativeViewBuilder.#addTap(node, method)
  }

  /** @param {NativeViewNode} node @param {string} method @returns {NativeViewNode} */
  static #addTap(node, method) {
    node.events[NativeViewBuilder.tapEvent] = NativeViewBuilder.#name(method, 'onTap needs the name of a service method.')
    return node
  }

  /** @param {unknown} value @param {string} problem @returns {string} */
  static #name(value, problem) {
    if (typeof value === 'string' && value !== '') return value
    throw new TypeError(problem)
  }

  /** @param {readonly NativeViewNode[]} children @returns {NativeViewNode[]} */
  static #childList(children) {
    if (Array.isArray(children)) return [...children]
    throw new TypeError('A native view stack needs a list of child nodes.')
  }

  /** @param {NativeViewNode} root @returns {NativeViewNode} */
  static #plainNode(root) {
    if (typeof root?.kind === 'string') return JSON.parse(JSON.stringify(root))
    throw new TypeError('A native view method must return a node from its builder.')
  }
}
