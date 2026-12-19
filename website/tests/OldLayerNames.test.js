import { describe, expect, test } from 'bun:test'
import { existsSync, readFileSync, readdirSync, statSync } from 'node:fs'
import path from 'node:path'
import { fileURLToPath } from 'node:url'

class OldLayerNames {
  static website = fileURLToPath(new URL('..', import.meta.url))
  static PATTERN = /\b(Tac|TAC|Yon|YON)\b/
  static CODE_NAMES = /\bYon(\.|::)[rR]elay\b|\bwindow\.Tac\b/g
  static TEXT_FILES = /\.(html|css|js|mjs|ts|json|txt|svg|xml|webmanifest|md|go|rs|dart|rb|cs|py|java|kt|swift|lua|php|groovy|fs|hpp)$/
  static SKIPPED_FOLDERS = new Set(['node_modules', 'duvay'])

  /** @param {string} folder @returns {string[]} */
  static files(folder) {
    if (!existsSync(folder)) return []
    return readdirSync(folder).flatMap((name) => OldLayerNames._entry(path.join(folder, name)))
  }

  /** @param {string} entry @returns {string[]} */
  static _entry(entry) {
    if (statSync(entry).isDirectory()) return OldLayerNames._folder(entry)
    return OldLayerNames.TEXT_FILES.test(entry) ? [entry] : []
  }

  /** @param {string} folder @returns {string[]} */
  static _folder(folder) {
    if (OldLayerNames.SKIPPED_FOLDERS.has(path.basename(folder))) return []
    return OldLayerNames.files(folder)
  }

  /** @param {string} text @returns {boolean} */
  static found(text) {
    return OldLayerNames.PATTERN.test(text.replace(OldLayerNames.CODE_NAMES, ''))
  }

  /** @param {string} folder @returns {string[]} */
  static hits(folder) {
    const files = OldLayerNames.files(path.join(OldLayerNames.website, folder))
    return files.filter((file) => OldLayerNames.found(readFileSync(file, 'utf8')))
  }
}

describe('the site says client and server, never the old layer names', () => {
  test('the page content holds no old layer name', () => {
    expect(OldLayerNames.hits('content')).toEqual([])
  })

  test('the served sources hold no old layer name', () => {
    expect(OldLayerNames.hits('client')).toEqual([])
  })

  test('the recorded runs hold no old layer name', () => {
    expect(OldLayerNames.hits('runs')).toEqual([])
  })

  test('the built site data holds no old layer name', () => {
    expect(OldLayerNames.hits('dist/web/shared')).toEqual([])
  })

  test('an old layer name in a sentence is found', () => {
    expect(OldLayerNames.found('A Tac view')).toBe(true)
    expect(OldLayerNames.found('In Yon, a controller')).toBe(true)
  })

  test('a relay call and a longer code name are allowed', () => {
    expect(OldLayerNames.found('Yon.relay(command, exchange)')).toBe(false)
    expect(OldLayerNames.found('Yon::relay(command)')).toBe(false)
    expect(OldLayerNames.found('TacStore and YON_PROFILE')).toBe(false)
  })
})
