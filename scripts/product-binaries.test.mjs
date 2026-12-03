import assert from 'node:assert/strict'
import { spawnSync } from 'node:child_process'
import { mkdtempSync, readFileSync, statSync, writeFileSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { join } from 'node:path'
import { test } from 'node:test'
import { ProductBinaries } from './product-binaries.mjs'

class LockSamples {
  static commit = 'cd57e516552b9b0e5c4a496bdc4472c9aaa7e428'

  /** @param {string} source @returns {string} */
  static withSource(source) {
    return `version = 4\n\n[[package]]\nname = "serde"\nversion = "1.0.0"\nsource = "registry+https://github.com/rust-lang/crates.io-index"\n\n[[package]]\nname = "yckr-core"\nversion = "0.1.0"\nsource = "${source}"\n`
  }
}

test('the launcher source is the https address and the full commit after the hash', () => {
  const lock = LockSamples.withSource(`git+https://github.com/d31ma/YCKR?rev=cd57e516#${LockSamples.commit}`)
  assert.deepEqual(ProductBinaries.sourceFromLock(lock), { url: 'https://github.com/d31ma/YCKR', revision: LockSamples.commit })
})

test('a branch or tag query is ignored because the commit is the exact build', () => {
  const lock = LockSamples.withSource(`git+https://example.test/YCKR?branch=develop#${LockSamples.commit}`)
  assert.deepEqual(ProductBinaries.sourceFromLock(lock), { url: 'https://example.test/YCKR', revision: LockSamples.commit })
})

test('a lock file with Windows line endings still gives the launcher source', () => {
  const lock = LockSamples.withSource(`git+https://github.com/d31ma/YCKR?rev=cd57e516#${LockSamples.commit}`).replaceAll('\n', '\r\n')
  assert.equal(ProductBinaries.sourceFromLock(lock).revision, LockSamples.commit)
})

test('a lock file without the yckr-core package is refused', () => {
  assert.throws(() => ProductBinaries.sourceFromLock('version = 4\n\n[[package]]\nname = "serde"\nversion = "1.0.0"\n'), /no yckr-core package with a source/)
})

test('a lock file that names two yckr-core packages is refused', () => {
  const first = LockSamples.withSource(`git+https://github.com/d31ma/YCKR?rev=a#${LockSamples.commit}`)
  const second = `\n[[package]]\nname = "yckr-core"\nversion = "0.2.0"\nsource = "git+https://github.com/d31ma/YCKR?rev=b#${'b'.repeat(40)}"\n`
  assert.throws(() => ProductBinaries.sourceFromLock(first + second), /names 2 yckr-core packages/)
})

test('a yckr-core package that is not a git source is refused', () => {
  assert.throws(() => ProductBinaries.sourceFromLock(LockSamples.withSource('registry+https://github.com/rust-lang/crates.io-index')), /is not a git source/)
})

test('a git source that is not https is refused', () => {
  assert.throws(() => ProductBinaries.sourceFromLock(LockSamples.withSource(`git+ssh://git@github.com/d31ma/YCKR?rev=x#${LockSamples.commit}`)), /is not https/)
})

test('a git source without a 40-character commit is refused', () => {
  assert.throws(() => ProductBinaries.sourceFromLock(LockSamples.withSource('git+https://github.com/d31ma/YCKR?rev=cd57e516#cd57e516')), /40-character commit/)
})

test('the repository lock file names the pinned launcher source', () => {
  const source = ProductBinaries.launcherSource()
  assert.match(source.url, /^https:\/\//)
  assert.match(source.revision, /^[0-9a-f]{40}$/)
})

test('a key file holds one 32-byte secret in base64url and only its owner may read it', () => {
  const file = ProductBinaries.keyFile(mkdtempSync(join(tmpdir(), 'product-binaries-key-')))
  const secret = readFileSync(file, 'utf8')
  assert.match(secret, /^[A-Za-z0-9_-]{43}$/)
  assert.equal(Buffer.from(secret, 'base64url').length, 32)
  assert.equal(statSync(file).mode & 0o777, 0o600)
})

test('the whole app runs the chosen launcher with both engines staged in one cache', () => {
  const folder = mkdtempSync(join(tmpdir(), 'product-binaries-app-'))
  writeFileSync(join(folder, 'frontend'), 'frontend bytes')
  writeFileSync(join(folder, 'backend'), 'backend bytes')
  const helper = new URL('./product-binaries.mjs', import.meta.url).href
  const script = `const { ProductBinaries } = await import(${JSON.stringify(helper)}); const app = ProductBinaries.wholeApp('debug'); console.log(JSON.stringify({ binary: app.binary, cache: app.environment.YCKR_CACHE_DIR, base: app.environment.YCKR_RELEASE_BASE ?? null }))`
  const environment = { ...process.env, KWYCKR_BIN: join(folder, 'frontend'), KYCKR_BIN: join(folder, 'backend'), YCKR_BIN: join(folder, 'launcher'), CARGO_TARGET_DIR: join(folder, 'target'), YCKR_RELEASE_BASE: 'https://example.test' }
  const result = spawnSync(process.execPath, ['--input-type=module', '-e', script], { env: environment, encoding: 'utf8' })
  assert.equal(result.status, 0, result.stderr)
  assert.deepEqual(JSON.parse(result.stdout), { binary: join(folder, 'launcher'), cache: join(folder, 'target', 'yckr-engines', 'debug'), base: null })
})
