@Service
export default class DrawerService {
  static wideScreen = '(min-width: 52rem)'
  static panelId = 'docs-nav-panel'
  static toggleSelector = '.docs-nav-toggle'
  static linkSelector = '#docs-nav-panel a[href]'
  static resizeReason = 'resize'
  open = false
  wide = DrawerService._isWide()

  toggle() {
    this.open = !this.open
    setTimeout(() => this._moveFocus(), 0)
  }

  /** @returns {boolean} */
  covering() {
    return this.open && !this.wide
  }

  /** @param {CustomEvent<{ open: boolean, reason: string }>} event */
  changed(event) {
    if (event.target !== event.currentTarget) return
    this.open = event.detail.open
    this.wide = DrawerService._isWide()
    this._returnFocus(event.detail.reason)
  }

  _moveFocus() {
    if (this.open) return DrawerService._focusFirst(DrawerService.linkSelector)
    DrawerService._focusFirst(DrawerService.toggleSelector)
  }

  /** @param {string} reason */
  _returnFocus(reason) {
    if (this.open || reason === DrawerService.resizeReason) return
    DrawerService._focusFirst(DrawerService.toggleSelector)
  }

  /** @param {string} selector */
  static _focusFirst(selector) {
    /** @type {HTMLElement | null} */ (document.querySelector(selector))?.focus()
  }

  /** @returns {boolean} */
  static _isWide() {
    return globalThis.matchMedia?.(DrawerService.wideScreen).matches ?? false
  }
}
