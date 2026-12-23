declare class DuvayElement extends HTMLElement {
  static attrs: string[]
  _attr(name: string, fallback: string): string
  _dataAttr(name: string, fallback: string): unknown
  _setData(name: string, value: unknown): void
  _esc(value: unknown): string
  _template(): string
}

declare var WElement: typeof DuvayElement
