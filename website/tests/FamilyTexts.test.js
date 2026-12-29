import { describe, expect, test } from 'bun:test'
import { existsSync, readFileSync, readdirSync, statSync } from 'node:fs'
import path from 'node:path'
import { fileURLToPath } from 'node:url'

class FamilyTexts {
  static website = fileURLToPath(new URL('..', import.meta.url))
  static REMOVED_NAME = ['vy', 'ckr'].join('')
  static SKIPPED_FOLDERS = new Set(['node_modules'])
  static FAMILY = 'client/shared/data/family.json'
  static FOOTER = 'client/components/site/footer/view.html'
  static PROVENANCE = 'client/shared/assets/duvay/PROVENANCE.json'
  static MANIFEST = 'client/manifest.json'
  static STYLE = '/shared/assets/duvay/vy-components.css'

  /** @param {string} file @returns {string} */
  static text(file) {
    return readFileSync(path.join(FamilyTexts.website, file), 'utf8')
  }

  /** @param {string} folder @returns {string[]} */
  static files(folder) {
    if (!existsSync(folder)) return []
    return readdirSync(folder).flatMap((name) => FamilyTexts._entry(path.join(folder, name)))
  }

  /** @param {string} entry @returns {string[]} */
  static _entry(entry) {
    return statSync(entry).isDirectory() ? FamilyTexts._folder(entry) : [entry]
  }

  /** @param {string} folder @returns {string[]} */
  static _folder(folder) {
    if (FamilyTexts.SKIPPED_FOLDERS.has(path.basename(folder))) return []
    return FamilyTexts.files(folder)
  }

  /** @param {string} text @returns {boolean} */
  static found(text) {
    return text.toLowerCase().includes(FamilyTexts.REMOVED_NAME)
  }

  /** @param {string} folder @returns {string[]} */
  static hits(folder) {
    const files = FamilyTexts.files(path.join(FamilyTexts.website, folder))
    return files.filter((file) => FamilyTexts.found(file.slice(FamilyTexts.website.length) + readFileSync(file, 'latin1')))
  }
}

describe('the site speaks of one family of tools and names no company', () => {
  test.each(['client', 'content', 'runs', 'runner', 'server', 'scripts', 'tests', 'ui', 'vendor', 'dist/web'])('%s does not hold the removed name', (folder) => {
    expect(FamilyTexts.hits(folder)).toEqual([])
  })

  test('the family data has a title and no company', () => {
    const family = JSON.parse(FamilyTexts.text(FamilyTexts.FAMILY))
    expect(family.title).toBe('One family of tools')
    expect(family).not.toHaveProperty('company')
  })

  test('the footer says that the tool is part of one family', () => {
    const footer = FamilyTexts.text(FamilyTexts.FOOTER)
    expect(footer).toContain('A frontend tool. Folders define the routes.')
    expect(footer).toContain('MIT licensed. Part of one family of tools.')
  })

  test('the manifest and the provenance file describe the site styles alike', () => {
    const provenance = JSON.parse(FamilyTexts.text(FamilyTexts.PROVENANCE)).assets[FamilyTexts.STYLE]
    const { kind, ...declared } = JSON.parse(FamilyTexts.text(FamilyTexts.MANIFEST)).tac.styleSources[FamilyTexts.STYLE]
    expect(kind).toBe('vendor')
    expect(declared).toEqual(provenance)
    expect(provenance.package).toBe('site-ui')
  })

  test('the build record names the origin of the neutral words in the SDK notes', () => {
    const { source } = JSON.parse(FamilyTexts.text(FamilyTexts.PROVENANCE)).build
    expect(source).toContain('with neutral text in sdk/NEEDS.md from DuVay commit 7f27d872')
  })

  test('the removed name is found in any letter case and inside longer words', () => {
    expect(FamilyTexts.found(FamilyTexts.REMOVED_NAME.toUpperCase())).toBe(true)
    expect(FamilyTexts.found(`${FamilyTexts.REMOVED_NAME}-ui`)).toBe(true)
    expect(FamilyTexts.found('YCKR, KWYCKR and BYCKR')).toBe(false)
  })
})
