import { afterAll, describe, expect, setDefaultTimeout, test } from 'bun:test'
import { chmodSync, existsSync, mkdirSync, mkdtempSync, readdirSync, rmSync, writeFileSync } from 'node:fs'
import { tmpdir } from 'node:os'
import path from 'node:path'
import { CommandExampleRun } from '../scripts/command-example-run.mjs'
import { CommandExamples } from '../scripts/command-examples.mjs'
import { SnippetStartLimit } from '../scripts/snippet-start-limit.mjs'

class FakeProducts {
  static busyMachineMilliseconds = 120_000
  static folder = mkdtempSync(path.join(tmpdir(), 'command-example-run-'))

  static product = `#!/usr/bin/env node
const fs = require('node:fs')
const http = require('node:http')
const given = process.argv.slice(2)
const limitPlace = given.indexOf('--start-limit')
const startLimit = limitPlace < 0 ? 'none' : given.splice(limitPlace, 2)[1]
const words = given.filter(word => !['--kw', '--k'].includes(word))
const [command, ...rest] = words
const launcher = require('node:path').basename(process.argv[1]) === 'yckr'
const frontend = process.argv.includes('--kw')
const say = launcher ? text => console.error(text) : text => console.log(text)
if (launcher && !fs.existsSync('yckr.lock') && !fs.existsSync('../yckr.lock')) { console.error('no yckr.lock'); process.exit(2) }
if (launcher && !process.env.XDG_CACHE_HOME) { console.error('no XDG_CACHE_HOME'); process.exit(2) }
if (launcher && startLimit === 'none' && ['serve', 'preview', 'start'].includes(command)) { console.error('no start limit'); process.exit(2) }
if (rest.includes('--show-limit')) { console.error('start limit ' + startLimit); process.exit(6) }
if (command === 'init') { fs.mkdirSync(rest[0] ?? '.', { recursive: true }); process.exit(rest.includes('--skip-tools') ? 0 : 4) }
if (command === 'fails') process.exit(3)
if (command === 'quits') { say('ready at http://127.0.0.1:1/'); process.exit(0) }
if (command === 'start' && !fs.existsSync('dist')) { console.error('nothing bundled'); process.exit(5) }
if (command === 'bundle') { fs.mkdirSync('dist', { recursive: true }); process.exit(0) }
if (command === 'serve' && !frontend) {
  const answerDelay = process.argv.includes('--slow-answer') ? 6000 : 0
  const server = http.createServer((request, response) => setTimeout(() => response.end('ok'), answerDelay))
  server.listen(0, '127.0.0.1', () => {
    fs.writeFileSync('backend.ready', '')
    const line = 'yckr: kyckr 26.46.02 ready at 127.0.0.1:' + server.address().port + ', waiting for a frontend\\n'
    if (process.argv.includes('--split-ready')) {
      const cut = line.indexOf('127.0.0.1:') + '127.0.0.1:'.length
      process.stderr.write(line.slice(0, cut))
      setTimeout(() => process.stderr.write(line.slice(cut)), 50)
    } else if (process.argv.includes('--slow-ready')) setTimeout(() => process.stderr.write(line), 3000)
    else process.stderr.write(line)
  })
  process.on('SIGTERM', () => server.close(() => { fs.rmSync('backend.ready', { force: true }); process.exit(0) }))
} else if (command === 'serve') {
  const server = http.createServer((request, response) => { response.statusCode = fs.existsSync('backend.ready') ? 200 : 503; response.end('ok') })
  server.listen(0, '127.0.0.1', () => say('yckr: kwyckr 26.46.02 ready at http://127.0.0.1:' + server.address().port + '/'))
  process.on('SIGTERM', () => server.close(() => process.exit(0)))
} else if (['preview', 'start'].includes(command)) {
  const server = http.createServer((request, response) => response.end('ok'))
  server.listen(0, '127.0.0.1', () => say((launcher ? 'yckr: kwyckr ' : '') + 'ready at http://127.0.0.1:' + server.address().port + '/'))
  process.on('SIGTERM', () => server.close(() => process.exit(0)))
} else process.exit(0)
`

  /** @param {string} name @returns {string} */
  static write(name) {
    const file = path.join(FakeProducts.folder, name)
    writeFileSync(file, FakeProducts.product)
    chmodSync(file, 0o755)
    return file
  }

  /** @param {string} file */
  static resolved(file) {
    return { name: path.basename(file), path: file, sha256: 'test' }
  }

  /** @param {{launcher?: string, startSeconds?: string}} [choice] */
  static run(choice = {}) {
    const frontend = FakeProducts.write('kwyckr')
    const engine = FakeProducts.resolved(FakeProducts.write('engine'))
    const launcher = choice.launcher ?? FakeProducts.write('yckr')
    const products = { frontend: engine, backend: engine, launcher: { name: 'yckr', path: launcher, sha256: choice.launcher ? 'missing' : 'test' } }
    return new CommandExampleRun(frontend, products, mkdtempSync(path.join(FakeProducts.folder, 'scratch-')), SnippetStartLimit.parse(choice.startSeconds))
  }

  /** @param {string} line */
  static check(line) {
    const command = CommandExamples.parse(line)[0]
    return { label: line, source: 'test.sh', command, plan: CommandExamples.plan(command) }
  }
}

setDefaultTimeout(FakeProducts.busyMachineMilliseconds)

afterAll(() => rmSync(FakeProducts.folder, { recursive: true, force: true }))

describe('the command check runs each yckr line through the launcher', () => {
  test('a one-time command passes when it exits 0', async () => {
    await FakeProducts.run().run(FakeProducts.check('yckr --kw bundle'))
  })

  test('a one-time command fails when it exits with another code', async () => {
    await expect(FakeProducts.run().run(FakeProducts.check('yckr --kw fails'))).rejects.toThrow('the command exited 3')
  })

  test('an init line runs in an empty folder without installing tools', async () => {
    await FakeProducts.run().run(FakeProducts.check('yckr --kw init my-app --yes'))
  })

  test('a server passes when it is ready, answers and stops', async () => {
    await FakeProducts.run().run(FakeProducts.check('yckr --kw --k preview'))
  })

  test('a start line serves a bundle that the gate made first', async () => {
    await FakeProducts.run().run(FakeProducts.check('yckr --kw start --port 8080'))
  })

  test('a server that stops by itself fails', async () => {
    const check = { ...FakeProducts.check('yckr --kw quits'), plan: { ...FakeProducts.check('yckr --kw quits').plan, kind: /** @type {'server'} */ ('server') } }
    await expect(FakeProducts.run().run(check)).rejects.toThrow()
  })

  test('a yckr server line runs through the launcher with pinned staged engines', async () => {
    await FakeProducts.run().run(FakeProducts.check('yckr --kw preview'))
  })

  test('a yckr frontend line starts its backend first and answers 200', async () => {
    await FakeProducts.run().run(FakeProducts.check('yckr --kw serve'))
  })

  test('a yckr ready line that arrives in two pieces still names the whole port', async () => {
    await FakeProducts.run().run(FakeProducts.check('yckr --k serve --split-ready'))
  })

  test('a yckr backend line passes when its ready line has no URL scheme', async () => {
    await FakeProducts.run({ startSeconds: '2' }).run(FakeProducts.check('yckr --k serve'))
  })

  test('a server that is slower than the start limit fails, and the message names the limit', async () => {
    await expect(FakeProducts.run({ startSeconds: '1' }).run(FakeProducts.check('yckr --k serve --slow-ready'))).rejects.toThrow('no "ready at" line within 1000 ms')
  })

  test('the same slow server passes with a longer start limit', async () => {
    await FakeProducts.run({ startSeconds: '60' }).run(FakeProducts.check('yckr --k serve --slow-ready'))
  })

  test('the launcher gets the start limit with each server line', async () => {
    await expect(FakeProducts.run({ startSeconds: '300' }).run(FakeProducts.check('yckr --k serve --show-limit'))).rejects.toThrow('start limit 300')
    await expect(FakeProducts.run({ startSeconds: '9999' }).run(FakeProducts.check('yckr --kw preview --show-limit'))).rejects.toThrow('start limit 3600')
  })

  test('a server that answers slower than the start limit fails', async () => {
    await expect(FakeProducts.run({ startSeconds: '3' }).run(FakeProducts.check('yckr --k serve --slow-answer'))).rejects.toThrow(/timed out|timeout/)
  })

  test('the same slow answer passes with a longer start limit', async () => {
    await FakeProducts.run({ startSeconds: '60' }).run(FakeProducts.check('yckr --k serve --slow-answer'))
  })

  test('a yckr init line finds the pin above its empty folder', async () => {
    await FakeProducts.run().run(FakeProducts.check('yckr --kw init my-app'))
  })

  test('a run removes only the folder it made itself', async () => {
    const scratch = mkdtempSync(path.join(FakeProducts.folder, 'shared-'))
    const older = path.join(scratch, 'commands', 'run-older')
    mkdirSync(older, { recursive: true })
    const frontend = FakeProducts.write('kwyckr')
    const engine = FakeProducts.resolved(frontend)
    const run = new CommandExampleRun(frontend, { frontend: engine, backend: engine, launcher: engine }, scratch, SnippetStartLimit.parse(undefined))
    await run.run(FakeProducts.check('yckr --kw bundle'))
    const own = run.finish()
    expect(own && existsSync(own)).toBe(false)
    expect(readdirSync(path.join(scratch, 'commands'))).toEqual(['run-older'])
    expect(run.finish()).toBeUndefined()
  })

  test('a yckr line fails when the launcher is missing, and nothing is installed', async () => {
    const run = FakeProducts.run({ launcher: path.join(FakeProducts.folder, 'no-yckr') })
    await expect(run.run(FakeProducts.check('yckr --kw preview'))).rejects.toThrow('the yckr binary is missing')
  })
})
