import assert from 'node:assert/strict'
import { spawnSync } from 'node:child_process'
import { existsSync, mkdtempSync, readFileSync, writeFileSync } from 'node:fs'
import { tmpdir } from 'node:os'
import path from 'node:path'
import { test } from 'node:test'
import { fileURLToPath } from 'node:url'

class SetupRun {
  static script = fileURLToPath(new URL('./pinned-typescript.mjs', import.meta.url))
  static searchPath = ['first', 'second'].join(path.delimiter)

  /** @param {string[]} programs @param {NodeJS.ProcessEnv} variables */
  static in(programs, variables = {}) {
    const folder = mkdtempSync(path.join(tmpdir(), 'pinned-typescript-'))
    for (const program of programs) writeFileSync(path.join(folder, program), '')
    const file = path.join(folder, 'nextest-environment')
    const environment = { PATH: SetupRun.searchPath, NEXTEST_ENV: file, ...variables }
    const result = spawnSync(process.execPath, [SetupRun.script, folder], { env: environment, encoding: 'utf8' })
    return { folder, status: result.status, stderr: result.stderr, written: existsSync(file) ? readFileSync(file, 'utf8') : '' }
  }
}

test('the pinned compiler folder goes first on the search path of the tests', () => {
  const run = SetupRun.in(['tsc'])
  assert.equal(run.status, 0, run.stderr)
  assert.equal(run.written, `PATH=${[run.folder, SetupRun.searchPath].join(path.delimiter)}\n`)
})

test('a Windows install of the pinned compiler is found', () => {
  const run = SetupRun.in(['tsc.exe'])
  assert.equal(run.status, 0, run.stderr)
  assert.ok(run.written.startsWith(`PATH=${run.folder}`))
})

test('a missing pinned compiler stops a CI run and names the install command', () => {
  const run = SetupRun.in([], { CI: '1' })
  assert.equal(run.status, 1)
  assert.match(run.stderr, /bun install --frozen-lockfile/)
  assert.equal(run.written, '')
})

test('a missing pinned compiler warns outside CI and leaves the search path alone', () => {
  const run = SetupRun.in([])
  assert.equal(run.status, 0)
  assert.match(run.stderr, /bun install --frozen-lockfile/)
  assert.equal(run.written, '')
})
