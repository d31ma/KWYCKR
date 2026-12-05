import assert from 'node:assert/strict'
import { test } from 'node:test'
import { LibtestRun } from './libtest-run.mjs'

class LibtestSamples {
  static empty = 'running 0 tests\n\ntest result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 54 filtered out; finished in 0.00s'
  static one = 'running 1 test\ntest storage::tests::redis_real_json_ttl_and_delete ... ok\n\ntest result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 33 filtered out; finished in 0.20s'
  static many = 'running 31 tests\ntest storage::tests::a ... ok\n\ntest result: ok. 31 passed; 0 failed; 0 ignored; 0 measured; 3 filtered out; finished in 4.10s'
  static filter = ['storage::tests::redis_real_json_ttl_and_delete', '--exact', '--ignored']
}

test('a run that matched no test has a count of zero', () => {
  assert.equal(LibtestRun.count(LibtestSamples.empty), 0)
})

test('a run of one test has a count of one', () => {
  assert.equal(LibtestRun.count(LibtestSamples.one), 1)
})

test('the counts of several test binaries in one output are added', () => {
  assert.equal(LibtestRun.count(`${LibtestSamples.empty}\n${LibtestSamples.many}`), 31)
})

test('output without a running line has a count of zero', () => {
  assert.equal(LibtestRun.count('Finished `test` profile'), 0)
})

test('a run that matched no test is refused and names its filter', () => {
  assert.throws(() => LibtestRun.checked(LibtestSamples.empty, LibtestSamples.filter), /"storage::tests::redis_real_json_ttl_and_delete --exact --ignored" ran no test/)
})

test('a run that matched a test returns its output unchanged', () => {
  assert.equal(LibtestRun.checked(LibtestSamples.one, LibtestSamples.filter), LibtestSamples.one)
})
