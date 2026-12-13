import { afterEach, describe, expect, test } from 'bun:test'
import { appendFileSync, mkdtempSync, rmSync, writeFileSync } from 'node:fs'
import { tmpdir } from 'node:os'
import path from 'node:path'
import { SharedParts } from '../scripts/shared-parts.mjs'

class SharedPartsFixture {
  /** @type {string[]} */
  static folders = []

  /** @returns {string} */
  static copied() {
    const folder = mkdtempSync(path.join(tmpdir(), 'shared-parts-'))
    SharedPartsFixture.folders.push(folder)
    SharedParts.copy(SharedParts.website, folder)
    return folder
  }

  /** @returns {void} */
  static clean() {
    for (const folder of SharedPartsFixture.folders.splice(0)) rmSync(folder, { recursive: true, force: true })
  }
}

afterEach(() => SharedPartsFixture.clean())

describe('shared site parts', () => {
  test('lists the design-rule topics, the glossary, the family strip, the layout, the styles, the docs menu and the DuVay SDK parts', () => {
    expect(SharedParts.parts().length).toBe(23)
    expect(SharedParts.parts()).toContain('content/docs/glossary')
    expect(SharedParts.parts()).toContain('client/shared/styles/site.css')
  })

  test('a fresh copy matches the source', () => {
    expect(SharedParts.differences(SharedParts.website, SharedPartsFixture.copied())).toEqual([])
  })

  test('a changed copy is reported', () => {
    const folder = SharedPartsFixture.copied()
    appendFileSync(path.join(folder, 'client/shared/data/family.json'), ' ')
    expect(SharedParts.differences(SharedParts.website, folder)).toEqual(['client/shared/data/family.json'])
  })

  test('an extra file in a copied folder is reported', () => {
    const folder = SharedPartsFixture.copied()
    writeFileSync(path.join(folder, 'content/docs/glossary/extra.md'), 'extra\n')
    expect(SharedParts.differences(SharedParts.website, folder)).toEqual(['content/docs/glossary/extra.md'])
  })

  test('a missing copy is reported', () => {
    const folder = SharedPartsFixture.copied()
    rmSync(path.join(folder, 'client/components/site/family'), { recursive: true })
    expect(SharedParts.differences(SharedParts.website, folder)).toContain('client/components/site/family/tac.html')
  })

  test('the check command fails on a difference', () => {
    const folder = SharedPartsFixture.copied()
    appendFileSync(path.join(folder, 'client/shared/styles/site.css'), '\n')
    expect(SharedParts.run([SharedParts.CHECK, folder])).toBe(1)
  })
})
