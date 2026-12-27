import { describe, expect, test } from 'bun:test'
import { readFileSync } from 'node:fs'
import { SnippetStartLimit } from '../scripts/snippet-start-limit.mjs'
import { withServer } from '../../scripts/release/server-probe.mjs'

class SlowServer {
  static startMilliseconds = 1500
  static program = `
    const server = require('node:http').createServer((_, response) => response.end('started'))
    setTimeout(() => server.listen(0, '127.0.0.1', () => console.log('ready at http://127.0.0.1:' + server.address().port + '/')), ${SlowServer.startMilliseconds})`

  /** @param {string} seconds @returns {Promise<string>} */
  static answer(seconds) {
    const options = SnippetStartLimit.parse(seconds).probeOptions()
    return withServer('node', ['-e', SlowServer.program], async request => (await request('/')).text(), options)
  }
}

class StartSources {
  static snippets = readFileSync(new URL('../scripts/verify-snippets.mjs', import.meta.url), 'utf8')
  static configuration = readFileSync(new URL('../scripts/verify-configuration-binding.mjs', import.meta.url), 'utf8')
}

describe('the start limit of verify-snippets', () => {
  test('is two minutes when no option is given', () => {
    expect(SnippetStartLimit.parse(undefined).probeOptions().readinessTimeoutMilliseconds).toBe(120_000)
  })

  test('is the number of seconds that a slow machine asks for', () => {
    expect(SnippetStartLimit.parse('300').probeOptions().readinessTimeoutMilliseconds).toBe(300_000)
  })

  test('leaves the full command time for the probe after a slow start', () => {
    const options = SnippetStartLimit.parse('3600').probeOptions()
    expect(options.timeoutMilliseconds - options.readinessTimeoutMilliseconds).toBe(20 * 60 * 1000)
  })

  test('refuses a value that is not a whole number of seconds', () => {
    for (const text of ['', '0', '-5', '1.5', '30s', '99999']) {
      expect(() => SnippetStartLimit.parse(text)).toThrow('Use --start-limit=<seconds>')
    }
  })

  test('names itself and its option for the run header', () => {
    expect(SnippetStartLimit.parse('45').describe()).toBe('45 s for a server or tool to start (--start-limit=<seconds> changes it)')
  })

  test('lets a slow server start when the limit is long enough', async () => {
    expect(await SlowServer.answer('60')).toBe('started')
  }, 70_000)

  test('stops a server that is slower than the limit and names the limit', async () => {
    await expect(SlowServer.answer('1')).rejects.toThrow('Server readiness timed out after 1000 ms')
  }, 70_000)

  test('covers the first answer of a tool, which had its own fixed 15 seconds', () => {
    expect(StartSources.snippets).toContain('[versionFlag(tool)], { timeout: Settings.startLimit.milliseconds() }')
  })

  test('covers each syntax, scaffold and type command, which had fixed limits of 30 and 60 seconds', () => {
    expect(StartSources.snippets).not.toMatch(/timeout: [36]0_000/)
  })

  test('reaches the command examples, which had a fixed limit of 60 seconds', () => {
    expect(StartSources.snippets).toContain('new CommandExampleRun(Settings.binary, Settings.products, Settings.scratchRoot, Settings.startLimit)')
  })

  test('reaches every server that the check starts', () => {
    expect(StartSources.snippets).toContain('{ ...Settings.startLimit.probeOptions(), env: app.environment }')
    expect(StartSources.snippets).toContain('checkConfigurationBrowser(Settings.binary, root, Settings.startLimit)')
    expect(StartSources.configuration).toContain('startLimit.probeOptions())')
  })
})
