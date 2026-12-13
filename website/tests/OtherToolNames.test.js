import { describe, expect, test } from 'bun:test'
import { existsSync, readFileSync, readdirSync, statSync } from 'node:fs'
import path from 'node:path'
import { fileURLToPath } from 'node:url'

class OtherToolNames {
  static website = fileURLToPath(new URL('..', import.meta.url))
  static PATTERN = /(^|[^w])kyckr|(^|[^w.])k\.yckr\.dev/i
  static TEXT_FILES = /\.(html|css|js|mjs|json|txt|svg|xml|webmanifest|md)$/
  static SKIPPED_FOLDERS = new Set(['tests', 'node_modules'])

  /** @param {string} folder @returns {string[]} */
  static files(folder) {
    if (!existsSync(folder)) return []
    return readdirSync(folder).flatMap((name) => OtherToolNames._entry(path.join(folder, name)))
  }

  /** @param {string} entry @returns {string[]} */
  static _entry(entry) {
    if (statSync(entry).isDirectory()) return OtherToolNames._folder(entry)
    return OtherToolNames.TEXT_FILES.test(entry) ? [entry] : []
  }

  /** @param {string} folder @returns {string[]} */
  static _folder(folder) {
    if (OtherToolNames.SKIPPED_FOLDERS.has(path.basename(folder))) return []
    return OtherToolNames.files(folder)
  }

  /** @param {string} folder @returns {string[]} */
  static hits(folder) {
    const files = OtherToolNames.files(path.join(OtherToolNames.website, folder))
    return files.filter((file) => OtherToolNames.PATTERN.test(readFileSync(file, 'utf8')))
  }
}

describe('the KWYCKR site never names the backend tool', () => {
  test('the served sources hold no other tool name or host', () => {
    expect(OtherToolNames.hits('client')).toEqual([])
  })

  test('the built site holds no other tool name or host', () => {
    expect(OtherToolNames.hits('dist/web')).toEqual([])
  })

  test('the pattern finds the name and the host but not the own name', () => {
    expect(OtherToolNames.PATTERN.test('see KYCKR')).toBe(true)
    expect(OtherToolNames.PATTERN.test('https://k.yckr.dev')).toBe(true)
    expect(OtherToolNames.PATTERN.test('KWYCKR at kw.yckr.dev')).toBe(false)
  })
})
