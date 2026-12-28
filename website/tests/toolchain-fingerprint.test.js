import { describe, expect, test } from 'bun:test'
import { SnippetStartLimit } from '../scripts/snippet-start-limit.mjs'
import { ToolchainFingerprint } from '../scripts/toolchain-fingerprint.mjs'

describe('the tool versions follow the start limit', () => {
  test('a tool that answers in time gives its version', async () => {
    const version = await ToolchainFingerprint.version(['node', ['--version']], SnippetStartLimit.parse('60'))
    expect(version).toMatch(/^node --version: v\d+/)
  }, 70_000)

  test('a tool that is slower than the limit says so and names the limit', async () => {
    const version = await ToolchainFingerprint.version(['node', ['-e', 'setTimeout(() => {}, 30000)']], SnippetStartLimit.parse('1'))
    expect(version).toEndWith(': no answer within 1000 ms')
  }, 70_000)

  test('a tool that is not installed is unavailable', async () => {
    const version = await ToolchainFingerprint.version(['no-such-tool', ['--version']], SnippetStartLimit.parse('60'))
    expect(version).toBe('no-such-tool --version: unavailable')
  })
})
