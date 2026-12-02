import assert from 'node:assert/strict'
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
