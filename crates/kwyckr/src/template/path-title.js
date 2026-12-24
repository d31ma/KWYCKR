class PathTitle {
  static show() {
    const title = PathTitle.read(document, location)
    if (title !== document.title) document.title = title
  }

  static read(page, address) {
    const parts = page.querySelector('title[data-path-title]')?.getAttribute('data-path-title')
    return parts ? PathTitle.#filled(JSON.parse(parts), address) : page.title
  }

  static #filled(parts, address) {
    const values = address.pathname.replace(/\/index\.html$/, '').split('/').filter(Boolean).reverse()
    return parts.map((part) => typeof part === 'number' ? PathTitle.#decoded(values[part] ?? '') : part).join('')
  }

  static #decoded(value) {
    try { return decodeURIComponent(value) } catch { return value }
  }
}
