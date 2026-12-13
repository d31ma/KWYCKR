/** @import { TaskScheduler } from '/models/TaskScheduler.ts' */
@Service
export default class DrawerService {
  static _toggleSelector = '.docs-nav-toggle'
  static _linkSelector = '#docs-nav-panel a[href]'
  static _resizeReason = 'resize'
  /** @type {TaskScheduler} */
  @Needs
  taskScheduler
  open = false
  wide = false
  _measuring = setTimeout(() => this._measure(), 0)

  toggle() {
    this.open = !this.open
    setTimeout(() => this._moveFocus(), 0)
  }

  /** @returns {boolean} */
  covering() {
    return this._coversPage()
  }

  /** @param {CustomEvent<{ open: boolean, reason: string }>} event */
  changed(event) {
    const detail = this._ownDetail(event)
    this.open = detail.open
    this.wide = DrawerService._buttonHidden()
    this._returnFocus(detail.reason)
  }

  _measure() {
    this.wide = DrawerService._buttonHidden()
    this.taskScheduler.render()
  }

  /** @returns {boolean} */
  _coversPage() {
    return this.open && !this.wide
  }

  /**
   * @param {CustomEvent<{ open: boolean, reason: string }>} event
   * @returns {{ open: boolean, reason: string }}
   */
  _ownDetail(event) {
    if (event.target !== event.currentTarget) return { open: this.open, reason: DrawerService._resizeReason }
    return event.detail
  }

  _moveFocus() {
    if (this.open) return DrawerService._focusFirst(DrawerService._linkSelector)
    DrawerService._focusFirst(DrawerService._toggleSelector)
  }

  /** @param {string} reason */
  _returnFocus(reason) {
    if (this.open || reason === DrawerService._resizeReason) return
    DrawerService._focusFirst(DrawerService._toggleSelector)
  }

  /** @param {string} selector */
  static _focusFirst(selector) {
    /** @type {HTMLElement | null} */ (document.querySelector(selector))?.focus()
  }

  /** @returns {boolean} */
  static _buttonHidden() {
    return document.querySelector(DrawerService._toggleSelector)?.checkVisibility() === false
  }
}
