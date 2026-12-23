import { describe, expect, test } from 'bun:test'
import { readFileSync } from 'node:fs'
import { LoadFailures } from '../scripts/load-failures.mjs'

class CheckSource {
  static snippets = readFileSync(new URL('../scripts/verify-snippets.mjs', import.meta.url), 'utf8')
  static step = /function stopAfterRepeatedLoadFailures\([\s\S]*?\n}/.exec(CheckSource.snippets)?.[0] ?? ''
}

describe('a language that gives up under load', () => {
  test('is tried again until the limit is reached', () => {
    const failures = new LoadFailures(2)
    failures.add('.kt', 'Server readiness timed out\nmore text')
    expect(failures.refusal('.kt')).toBeUndefined()
  })

  test('gives an error with the first reason at the limit', () => {
    const failures = new LoadFailures(2)
    failures.add('.kt', 'Server readiness timed out\nmore text')
    failures.add('.kt', 'deadline')
    failures.add('.kt', 'the refusal of a later example')
    const message = failures.refusal('.kt')?.message
    expect(message).toContain('the kt toolchain gave up 2 times under load')
    expect(message).toEndWith('Server readiness timed out')
    expect(failures.refusal('.js')).toBeUndefined()
  })

  test('makes the check fail, so a run with examples that did not run is not green', () => {
    expect(CheckSource.step).toContain('fail(label, refusal)')
    expect(CheckSource.step).not.toContain('skip(')
  })
})
