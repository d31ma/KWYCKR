import { describe, expect, test } from 'bun:test'
import { readFileSync } from 'node:fs'

class AccentContrast {
  static css = readFileSync(new URL('../client/shared/styles/site.css', import.meta.url), 'utf8')
  static WHITE = '#ffffff'
  static NIGHT = '#07090d'
  static AA_TEXT = 4.5
  static AA_LARGE = 3

  /** @param {string} selector @param {string} name @returns {string} */
  static value(selector, name) {
    const start = AccentContrast.css.indexOf(`${selector} {`)
    const block = AccentContrast.css.slice(start, AccentContrast.css.indexOf('}', start))
    return block.match(new RegExp(`${name}: (#[0-9a-f]{6})`))[1]
  }

  /** @param {string} hex @returns {number} */
  static luminance(hex) {
    const channels = [1, 3, 5].map((index) => parseInt(hex.slice(index, index + 2), 16) / 255)
    const linear = channels.map((channel) => (channel <= 0.03928 ? channel / 12.92 : ((channel + 0.055) / 1.055) ** 2.4))
    return 0.2126 * linear[0] + 0.7152 * linear[1] + 0.0722 * linear[2]
  }

  /** @param {string} first @param {string} second @returns {number} */
  static ratio(first, second) {
    const [light, dark] = [AccentContrast.luminance(first), AccentContrast.luminance(second)].sort((a, b) => b - a)
    return (light + 0.05) / (dark + 0.05)
  }
}

describe('site accents meet WCAG AA', () => {
  const kyckrLight = ':root[w-theme="auto"] [data-site="kyckr"]'
  const kyckrDark = ':root[w-theme="dark"] [data-site="kyckr"]'
  const kwyckrLight = ':root[w-theme="light"],\n:root[w-theme="auto"]'
  const kwyckrDark = ':root[w-theme="dark"]'

  test('kyckr light accent and primary text', () => {
    expect(AccentContrast.ratio(AccentContrast.value(kyckrLight, '--w-primary'), AccentContrast.WHITE)).toBeGreaterThanOrEqual(AccentContrast.AA_TEXT)
    expect(AccentContrast.ratio(AccentContrast.value(kyckrLight, '--site-to'), AccentContrast.WHITE)).toBeGreaterThanOrEqual(AccentContrast.AA_TEXT)
    expect(AccentContrast.ratio(AccentContrast.value(kyckrLight, '--w-on-primary'), AccentContrast.value(kyckrLight, '--w-primary'))).toBeGreaterThanOrEqual(AccentContrast.AA_TEXT)
    expect(AccentContrast.ratio(AccentContrast.value(kyckrLight, '--w-selected-text'), AccentContrast.WHITE)).toBeGreaterThanOrEqual(AccentContrast.AA_TEXT)
  })

  test('kyckr dark accent and primary text', () => {
    expect(AccentContrast.ratio(AccentContrast.value(kyckrDark, '--w-primary'), AccentContrast.NIGHT)).toBeGreaterThanOrEqual(AccentContrast.AA_TEXT)
    expect(AccentContrast.ratio(AccentContrast.value(kyckrDark, '--site-to'), AccentContrast.NIGHT)).toBeGreaterThanOrEqual(AccentContrast.AA_TEXT)
    expect(AccentContrast.ratio(AccentContrast.value(kyckrDark, '--w-on-primary'), AccentContrast.value(kyckrDark, '--w-primary'))).toBeGreaterThanOrEqual(AccentContrast.AA_TEXT)
    expect(AccentContrast.ratio(AccentContrast.value(kyckrDark, '--w-selected-text'), AccentContrast.NIGHT)).toBeGreaterThanOrEqual(AccentContrast.AA_TEXT)
  })

  test('kwyckr light accent and primary text', () => {
    expect(AccentContrast.ratio(AccentContrast.value(kwyckrLight, '--w-primary'), AccentContrast.WHITE)).toBeGreaterThanOrEqual(AccentContrast.AA_TEXT)
    expect(AccentContrast.ratio(AccentContrast.value(kwyckrLight, '--site-to'), AccentContrast.WHITE)).toBeGreaterThanOrEqual(AccentContrast.AA_LARGE)
  })

  test('kwyckr dark accent and primary text', () => {
    expect(AccentContrast.ratio(AccentContrast.value(kwyckrDark, '--w-primary'), AccentContrast.NIGHT)).toBeGreaterThanOrEqual(AccentContrast.AA_TEXT)
    expect(AccentContrast.ratio(AccentContrast.value(kwyckrDark, '--w-on-primary'), AccentContrast.value(kwyckrDark, '--w-primary'))).toBeGreaterThanOrEqual(AccentContrast.AA_TEXT)
    expect(AccentContrast.ratio(AccentContrast.value(kwyckrDark, '--w-selected-text'), AccentContrast.NIGHT)).toBeGreaterThanOrEqual(AccentContrast.AA_TEXT)
  })
})
