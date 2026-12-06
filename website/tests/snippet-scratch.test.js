import { afterAll, describe, expect, test } from 'bun:test'
import { spawnSync } from 'node:child_process'
import { existsSync, mkdirSync, mkdtempSync, readdirSync, rmSync, utimesSync } from 'node:fs'
import { tmpdir } from 'node:os'
import path from 'node:path'
import { fileURLToPath } from 'node:url'
import { SnippetScratch } from '../scripts/snippet-scratch.mjs'

class ScratchFolders {
  static parent = mkdtempSync(path.join(tmpdir(), 'snippet-scratch-'))
  static monthMilliseconds = 30 * 24 * 60 * 60 * 1000
  static gate = fileURLToPath(new URL('../scripts/verify-snippets.mjs', import.meta.url))

  /** @param {string} name @returns {string} */
  static path(name) {
    return path.join(ScratchFolders.parent, name)
  }

  /** @param {string} root @param {string} name @returns {string} */
  static oldFolder(root, name) {
    const folder = path.join(root, name)
    mkdirSync(folder, { recursive: true })
    const old = new Date(Date.now() - ScratchFolders.monthMilliseconds)
    utimesSync(folder, old, old)
    return folder
  }
}

afterAll(() => rmSync(ScratchFolders.parent, { recursive: true, force: true }))

describe('verify-snippets cleans only a scratch folder that it made itself', () => {
  test('a root without the marker keeps all its folders', () => {
    const root = ScratchFolders.path('shared')
    const old = ScratchFolders.oldFolder(root, 'another-tool')
    expect(SnippetScratch.prepare(root)).toBe(root)
    expect(SnippetScratch.isOwned(root)).toBe(false)
    expect(SnippetScratch.removeOldFolders(root)).toEqual([])
    expect(existsSync(old)).toBe(true)
  })

  test('a root that the gate creates gets the marker, and only its old folders go', () => {
    const root = ScratchFolders.path('own')
    SnippetScratch.prepare(root)
    expect(SnippetScratch.isOwned(root)).toBe(true)
    const old = ScratchFolders.oldFolder(root, 'old-step')
    mkdirSync(path.join(root, 'new-step'))
    expect(SnippetScratch.removeOldFolders(root)).toEqual([old])
    expect(readdirSync(root).sort()).toEqual([SnippetScratch.markerName, 'new-step'])
  })

  test('the variable names the root', () => {
    expect(SnippetScratch.root({ TAC_SNIPPETS_SCRATCH: 'relative/scratch' })).toBe(path.resolve('relative/scratch'))
  })

  test('without TAC_SNIPPETS_SCRATCH there is no root', () => {
    expect(() => SnippetScratch.root({})).toThrow('Set TAC_SNIPPETS_SCRATCH')
    expect(() => SnippetScratch.root({ TAC_SNIPPETS_SCRATCH: '' })).toThrow('Set TAC_SNIPPETS_SCRATCH')
  })

  test('without TAC_SNIPPETS_SCRATCH the gate stops at once and writes nothing to the temporary folder', () => {
    const temporary = ScratchFolders.path('system-temporary')
    mkdirSync(temporary)
    const { TAC_SNIPPETS_SCRATCH: _scratch, TAC_BIN: _binary, KWYCKR_BIN: _frontend, KYCKR_BIN: _backend, ...environment } = process.env
    const result = spawnSync('node', [ScratchFolders.gate, '--suite=commands'], {
      env: { ...environment, TMPDIR: temporary, CARGO_TARGET_DIR: ScratchFolders.path('no-target') },
      encoding: 'utf8',
      timeout: 60_000,
    })
    expect(result.status).toBe(2)
    expect(result.stderr).toContain('Set TAC_SNIPPETS_SCRATCH')
    expect(readdirSync(temporary)).toEqual([])
  })
})
