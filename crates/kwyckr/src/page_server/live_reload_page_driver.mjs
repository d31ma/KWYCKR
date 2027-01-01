import { setImmediate as nextTurn } from 'node:timers/promises'

class PageNode {
  constructor(tag) {
    this.tag = tag
    this.style = {}
    this.dataset = {}
    this.attributes = new Map()
    this.children = []
    this.parent = null
  }

  append(...nodes) {
    for (const node of nodes) node.parent = this
    this.children.push(...nodes)
  }

  replaceChildren() { this.children = [] }

  remove() { this.parent.children = this.parent.children.filter((node) => node !== this) }

  setAttribute(name, value) { this.attributes.set(name, value) }

  hasAttribute(name) { return this.attributes.has(name) }

  addEventListener() {}

  focus() { document.activeElement = this }

  everyNode() { return [this, ...this.children.flatMap((node) => node.everyNode())] }

  contains(node) { return this.everyNode().includes(node) }

  text() { return this.everyNode().map((node) => node.textContent || '').join(' ') }
}

class PageEvents {
  static listeners = new Map()

  addEventListener(name, listener) { PageEvents.listeners.set(name, listener) }

  static send(name, value) { PageEvents.listeners.get(name)({ data: JSON.stringify(value) }) }
}

class OpenPage {
  static problem = { code: 'KW1002', message: 'The paragraph is not closed.', locations: ['view.html:2:1'], help: null }
  static answers = {
    problem: () => ({ ok: true, json: async () => [OpenPage.problem] }),
    empty: () => ({ ok: true, json: async () => [] }),
    unreadable: () => ({ ok: false })
  }

  static prepare(answers) {
    const body = new PageNode('body')
    globalThis.document = {
      body,
      documentElement: new PageNode('html'),
      activeElement: body,
      createElement: (tag) => new PageNode(tag),
      getElementById: (id) => body.everyNode().find((node) => node.id === id) || null,
      querySelector: () => null,
      addEventListener: () => {}
    }
    globalThis.location = { reload: () => { throw new Error('The page was loaded again.') } }
    globalThis.EventSource = PageEvents
    globalThis.fetch = async () => OpenPage.answers[answers.shift()]()
  }

  static box() {
    const dialog = document.body.children.find((node) => node.attributes.get('role') === 'alertdialog')
    return dialog ? dialog.text() : ''
  }

  static async run(answers) {
    OpenPage.prepare(answers)
    await import('./live-reload.mjs')
    await nextTurn()
    const opened = OpenPage.box()
    PageEvents.send('diagnostics', [OpenPage.problem])
    PageEvents.send('hot', { contract_version: 2, kind: 'diagnostics' })
    await nextTurn()
    console.log(JSON.stringify({ opened, updated: OpenPage.box() }))
  }
}

await OpenPage.run(process.argv.slice(2))
