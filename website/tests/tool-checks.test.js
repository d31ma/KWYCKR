import { describe, expect, test } from 'bun:test'
import { readFileSync } from 'node:fs'
import { LateCommand } from '../scripts/late-command.mjs'
import { SnippetStartLimit } from '../scripts/snippet-start-limit.mjs'
import { ToolChecks } from '../scripts/tool-checks.mjs'

class FakeTools {
  static limit = SnippetStartLimit.parse('60')

  /** @type {string[]} */
  calls = []

  /**
   * @param {Record<string, Error>} problems
   */
  constructor(problems) {
    this.problems = problems
    this.checks = new ToolChecks(this.run, FakeTools.limit)
  }

  /**
   * @param {string} tool
   * @param {string[]} words
   * @param {{timeout: number}} options
   * @returns {Promise<string>}
   */
  run = async (tool, words, options) => {
    this.calls.push(`${tool} ${words.join(' ')} ${options.timeout}`)
    const problem = this.problems[tool]
    if (problem) throw problem
    return 'version 1'
  }
}

class CheckSource {
  static snippets = readFileSync(new URL('../scripts/verify-snippets.mjs', import.meta.url), 'utf8')

  /**
   * @param {string} name
   * @returns {string}
   */
  static step(name) {
    return new RegExp(`function ${name}\\([\\s\\S]*?\\n}`).exec(CheckSource.snippets)?.[0] ?? ''
  }
}

describe('the check of the tools of an example', () => {
  test('reports nothing when every tool answers', async () => {
    const tools = new FakeTools({})
    expect(await tools.checks.report(['javac', 'java'])).toBeUndefined()
    expect(tools.calls).toEqual(['javac -version 60000', 'java --version 60000'])
  })

  test('names a tool that is not installed, and it is not late', async () => {
    const tools = new FakeTools({ dart: new Error('spawn dart ENOENT') })
    const report = await tools.checks.report(['dart'])
    expect(report?.late).toBe(false)
    expect(report?.reason).toContain('unavailable')
    expect(report?.reason).toEndWith(': dart')
  })

  test('says that a tool is late when it does not answer within the limit', async () => {
    const tools = new FakeTools({ kotlinc: new LateCommand('kotlinc', 60_000) })
    expect(await tools.checks.report(['kotlinc', 'java'])).toEqual({ late: true, reason: 'no answer within 60000 ms: kotlinc' })
  })

  test('is late when one tool is missing and another one is late', async () => {
    const tools = new FakeTools({ go: new Error('spawn go ENOENT'), php: new LateCommand('php', 60_000) })
    expect(await tools.checks.report(['go', 'php'])).toEqual({ late: true, reason: 'no answer within 60000 ms: php' })
  })

  test('asks each tool only once', async () => {
    const tools = new FakeTools({ ruby: new LateCommand('ruby', 60_000) })
    await tools.checks.report(['ruby', 'node'])
    await tools.checks.report(['ruby', 'node'])
    expect(tools.calls).toHaveLength(2)
  })

  test('gives an error for a late tool where only yes or no is asked', async () => {
    const tools = new FakeTools({ swiftc: new LateCommand('swiftc', 60_000), javac: new Error('spawn javac ENOENT') })
    await expect(tools.checks.isReady('swiftc')).rejects.toBeInstanceOf(LateCommand)
    expect(await tools.checks.isReady('javac')).toBe(false)
  })
})

describe('verify-snippets with a tool that is too slow', () => {
  test('stops a command at its limit with the late error', () => {
    expect(CheckSource.step('runCommand')).toContain('terminate(new LateCommand(command, timeout))')
  })

  test('makes the example fail and does not skip it', () => {
    expect(CheckSource.step('reportUnreadyTools')).toContain('if (report.late || required) fail(label, new Error(report.reason))')
    for (const name of ['canRun', 'canRunTestUnits', 'verifyTypeChecks']) {
      expect(CheckSource.step(name)).toContain('reportUnreadyTools(')
    }
  })

  test('does not call a late web toolchain missing', () => {
    expect(CheckSource.step('hasWebTarget')).toContain('findWebTarget(extension).catch(ToolChecks.falseUnlessLate)')
    expect(() => ToolChecks.falseUnlessLate(new LateCommand('dotnet', 60_000))).toThrow('dotnet: exceeded 60000ms')
    expect(ToolChecks.falseUnlessLate(new Error('spawn dotnet ENOENT'))).toBe(false)
  })
})
