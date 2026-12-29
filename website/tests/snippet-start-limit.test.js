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

class SlowAnswer {
  static answerMilliseconds = 4000
  static requestMilliseconds = 500
  static program = `
    const server = require('node:http').createServer((_, response) => setTimeout(() => response.end('answered'), ${SlowAnswer.answerMilliseconds}))
    server.listen(0, '127.0.0.1', () => console.log('ready at http://127.0.0.1:' + server.address().port + '/'))`

  /** @param {number} requestTimeoutMilliseconds @returns {Promise<string>} */
  static read(requestTimeoutMilliseconds) {
    const options = { ...SnippetStartLimit.parse('60').probeOptions(), requestTimeoutMilliseconds }
    return withServer('node', ['-e', SlowAnswer.program], async request => (await request('/')).text(), options)
  }
}

class StartSources {
  static snippets = readFileSync(new URL('../scripts/verify-snippets.mjs', import.meta.url), 'utf8')
  static configuration = readFileSync(new URL('../scripts/verify-configuration-binding.mjs', import.meta.url), 'utf8')
  static commandRun = readFileSync(new URL('../scripts/command-example-run.mjs', import.meta.url), 'utf8')
  static migration = readFileSync(new URL('../scripts/check-migration.mjs', import.meta.url), 'utf8')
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

  test('is read from the arguments of a script', () => {
    expect(SnippetStartLimit.fromArguments(['node', 'check.mjs', '--start-limit=300']).milliseconds()).toBe(300_000)
    expect(SnippetStartLimit.fromArguments(['node', 'check.mjs']).milliseconds()).toBe(120_000)
  })

  test('goes to the launcher as its own start limit', () => {
    expect(SnippetStartLimit.parse('300').launcherArguments()).toEqual(['--start-limit', '300'])
    expect(SnippetStartLimit.parse(undefined).launcherArguments()).toEqual(['--start-limit', '120'])
  })

  test('is never more than the hour that the launcher accepts', () => {
    expect(SnippetStartLimit.parse('3600').launcherArguments()).toEqual(['--start-limit', '3600'])
    expect(SnippetStartLimit.parse('9999').launcherArguments()).toEqual(['--start-limit', '3600'])
  })

  test('comes on top of the time that a long command may work', () => {
    expect(SnippetStartLimit.parse('300').plus(60_000)).toBe(360_000)
  })

  test('is also the limit for one answer of a server, which had a fixed 10 seconds', () => {
    expect(SnippetStartLimit.parse('300').probeOptions().requestTimeoutMilliseconds).toBe(300_000)
  })

  test('stops a request that is slower than its limit', async () => {
    await expect(SlowAnswer.read(SlowAnswer.requestMilliseconds)).rejects.toThrow(/timed out|timeout/)
  }, 70_000)

  test('lets a slow request end when the limit is long enough', async () => {
    expect(await SlowAnswer.read(60_000)).toBe('answered')
  }, 70_000)

  test('reaches every command, so no command has a fixed number of milliseconds', () => {
    expect(StartSources.snippets).not.toMatch(/timeout(?: =|:) \d/)
    expect(StartSources.snippets).toContain('timeout = Settings.startLimit.milliseconds()')
  })

  test('reaches the socket probe, the Ruby warm-up and the tool versions', () => {
    expect(StartSources.snippets).toContain('SocketProbe.firstMessage(url, Settings.startLimit)')
    expect(StartSources.snippets).toContain('startLimit: Settings.startLimit }')
    expect(StartSources.snippets).toContain('Object.values(Settings.products), Settings.startLimit)')
  })

  test('comes on top of the time of a one-time command example', () => {
    expect(StartSources.commandRun).toContain('this.startLimit.plus(CommandExampleRun.onceMilliseconds)')
  })

  test('reaches the browser and the server of the migration check, which had a fixed 45 seconds', () => {
    expect(StartSources.migration).not.toContain('45_000')
    expect(StartSources.migration).toContain('SnippetStartLimit.fromArguments(process.argv)')
    expect(StartSources.migration).toContain('WebsiteMigrationAcceptance.#startLimit.probeOptions())')
  })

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
    expect(StartSources.snippets).toContain("['--no-watch', '--port', '0', ...Settings.startLimit.launcherArguments()]")
    expect(StartSources.snippets).toContain('checkConfigurationBrowser(Settings.binary, root, Settings.startLimit)')
    expect(StartSources.configuration).toContain('startLimit.probeOptions())')
  })
})
