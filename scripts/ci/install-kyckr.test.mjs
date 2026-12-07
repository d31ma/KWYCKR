import assert from 'node:assert/strict'
import { spawnSync } from 'node:child_process'
import { mkdirSync, mkdtempSync, readFileSync, writeFileSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { join } from 'node:path'
import { test } from 'node:test'
import { fileURLToPath } from 'node:url'
import { ProductBinaries } from '../product-binaries.mjs'

class InstallRun {
  static script = fileURLToPath(new URL('./install-kyckr.mjs', import.meta.url))
  static posixOnly = { skip: process.platform === 'win32' ? 'the installed engine is a POSIX path' : false }

  /** @returns {{folder: string, backend: string}} */
  static installed() {
    const folder = mkdtempSync(join(tmpdir(), 'install-kyckr-'))
    const backend = join(folder, 'target', 'kyckr-engine', ProductBinaries.backendRevision, 'bin', 'kyckr')
    mkdirSync(join(backend, '..'), { recursive: true })
    writeFileSync(backend, 'installed backend bytes')
    return { folder, backend }
  }

  /** @param {string} folder @returns {{status: number|null, stderr: string}} */
  static run(folder) {
    const environment = { ...process.env, HOME: folder, CARGO_TARGET_DIR: join(folder, 'target') }
    const result = spawnSync(process.execPath, [InstallRun.script], { env: environment, encoding: 'utf8' })
    return { status: result.status, stderr: result.stderr }
  }

  /** @param {string} folder @returns {string} */
  static config(folder) {
    return join(folder, '.yckr', 'config.json')
  }
}

test('the CI install writes a new machine config that names the installed kyckr', InstallRun.posixOnly, () => {
  const { folder, backend } = InstallRun.installed()
  const result = InstallRun.run(folder)
  assert.equal(result.status, 0, result.stderr)
  assert.deepEqual(JSON.parse(readFileSync(InstallRun.config(folder), 'utf8')), { format: 1, engines: { kyckr: backend } })
})

test('the CI install accepts a machine config that already names the same kyckr', InstallRun.posixOnly, () => {
  const { folder, backend } = InstallRun.installed()
  mkdirSync(join(folder, '.yckr'))
  writeFileSync(InstallRun.config(folder), JSON.stringify({ format: 1, engines: { kyckr: backend } }))
  const result = InstallRun.run(folder)
  assert.equal(result.status, 0, result.stderr)
})

test('the CI install never changes a machine config that names another kyckr', InstallRun.posixOnly, () => {
  const { folder } = InstallRun.installed()
  mkdirSync(join(folder, '.yckr'))
  const text = JSON.stringify({ format: 1, engines: { kyckr: '/other/kyckr' } })
  writeFileSync(InstallRun.config(folder), text)
  const result = InstallRun.run(folder)
  assert.notEqual(result.status, 0)
  assert.match(result.stderr, /already exists and does not name \S+kyckr in "engines"."kyckr"/)
  assert.equal(readFileSync(InstallRun.config(folder), 'utf8'), text)
})
