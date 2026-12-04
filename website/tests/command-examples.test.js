import { describe, expect, test } from 'bun:test'
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from 'node:fs'
import { tmpdir } from 'node:os'
import path from 'node:path'
import { CommandExamples } from '../scripts/command-examples.mjs'

/** @param {Record<string, string>} files @returns {string} */
function contentFolder(files) {
  const folder = mkdtempSync(path.join(tmpdir(), 'command-examples-'))
  for (const [name, text] of Object.entries(files)) {
    mkdirSync(path.dirname(path.join(folder, name)), { recursive: true })
    writeFileSync(path.join(folder, name), text)
  }
  return folder
}

/** @param {string} line */
function planOf(line) {
  return CommandExamples.plan(CommandExamples.parse(line)[0])
}

describe('verify-snippets runs the yckr command examples of the docs', () => {
  test('a yckr --kw serve line in a docs command block becomes a checked server command', () => {
    const folder = contentFolder({ 'docs/preview/serve/example.sh': 'yckr --kw serve\n' })
    try {
      const checks = CommandExamples.checks(folder)
      expect(checks.map(check => check.label)).toEqual(['commands / docs/preview/serve/example.sh / yckr --kw serve'])
      expect(checks[0].plan).toMatchObject({ kind: 'server', product: 'yckr', arguments: ['--kw', 'serve', '--port', '0'] })
    } finally {
      rmSync(folder, { recursive: true, force: true })
    }
  })

  test('a yckr --k start line runs on a local port after a bundle', () => {
    expect(planOf('yckr --k start --port 8080')).toMatchObject({
      kind: 'server', product: 'yckr', arguments: ['--k', 'start', '--port', '0'], needsBundle: true,
    })
  })

  test('the whole-app form names both engines', () => {
    expect(planOf('yckr --kw --k preview')).toMatchObject({ kind: 'server', product: 'yckr', engines: ['kw', 'k'] })
  })

  test('ty and yckr lines of the same command get the same kind', () => {
    expect(planOf('ty bundle').kind).toBe('once')
    expect(planOf('yckr --kw bundle').kind).toBe('once')
    expect(planOf('ty preview').kind).toBe('server')
    expect(planOf('yckr --kw preview').kind).toBe('server')
  })

  test('an init line never installs a tool', () => {
    expect(planOf('ty init my-app --tac rs --yes')).toMatchObject({
      kind: 'init', arguments: ['init', 'my-app', '--tac', 'rs', '--yes', '--skip-tools'],
    })
    expect(planOf('yckr --kw init my-app').arguments).toEqual(['--kw', 'init', 'my-app', '--skip-tools'])
  })

  test('a written port becomes a free local port, and a missing port is added', () => {
    expect(planOf('ty start --host admin.localhost --port 8080').arguments).toEqual(['start', '--host', 'admin.localhost', '--port', '0'])
    expect(planOf('ty preview --port=3000').arguments).toEqual(['preview', '--port', '0'])
    expect(planOf('ty preview').arguments).toEqual(['preview', '--port', '0'])
  })

  test('leading variables become the command environment', () => {
    const [command] = CommandExamples.parse('TAC_DIST_PATH=dist/web \\\nYON_JAVASCRIPT_RUNTIME=node \\\n  ty start --port 8080\n')
    expect(command.text).toBe('TAC_DIST_PATH=dist/web YON_JAVASCRIPT_RUNTIME=node ty start --port 8080')
    expect(command.environment).toEqual({ TAC_DIST_PATH: 'dist/web', YON_JAVASCRIPT_RUNTIME: 'node' })
    expect(command.program).toBe('ty')
  })

  test('quoted words stay one argument', () => {
    expect(planOf('ty init my-app --name "My App"').arguments).toEqual(['init', 'my-app', '--name', 'My App', '--skip-tools'])
  })

  test('comments and empty lines are not commands', () => {
    expect(CommandExamples.parse('# Answer the questions:\n\nty init my-app\n').map(command => command.text)).toEqual(['ty init my-app'])
  })

  test('lines that cannot run here say why', () => {
    expect(planOf('ty <command> --help')).toMatchObject({ kind: 'skip', reason: CommandExamples.reasons.placeholder })
    expect(planOf('ty bundle --target macos').reason).toStartWith(CommandExamples.reasons.native)
    expect(planOf('yckr --kw bundle --target all').reason).toStartWith(CommandExamples.reasons.native)
    expect(planOf('ty bundle --target ios --device').reason).toStartWith(CommandExamples.reasons.native)
    expect(planOf('ty cache clean')).toMatchObject({ kind: 'skip', reason: CommandExamples.reasons.sharedCache })
    expect(planOf('yckr --b serve')).toMatchObject({ kind: 'skip', reason: CommandExamples.reasons.storageEngine })
    expect(planOf('cd my-app')).toMatchObject({ kind: 'skip', reason: CommandExamples.reasons.otherProgram })
    expect(planOf('curl -fsSL https://example.test/install.sh | sh')).toMatchObject({ kind: 'skip', reason: CommandExamples.reasons.otherProgram })
  })

  test('a native line that a release-extras step runs names that step', () => {
    const plan = planOf('ty bundle --target macos')
    expect(plan).toMatchObject({ kind: 'skip', coverage: 'covered' })
    expect(plan.steps).toContain('macos/page-services-macos')
    expect(plan.reason).toBe(`${CommandExamples.reasons.native}; covered by release-extras macos/page-services-macos, macos/page-checks-macos, macos/macos-release`)
  })

  test('a native line that no step runs says so', () => {
    expect(planOf('ty bundle --target all')).toMatchObject({ kind: 'skip', coverage: 'none', steps: [] })
    expect(planOf('yckr --kw bundle --target all').coverage).toBe('none')
  })

  test('a native line with only a close form in release-extras says which form runs', () => {
    const plan = planOf('ty bundle --target linux')
    expect(plan).toMatchObject({ kind: 'skip', coverage: 'close', steps: ['linux/linux-native', 'linux/linux-icon'] })
    expect(plan.reason).toStartWith(`${CommandExamples.reasons.native}; close form in release-extras linux/linux-native, linux/linux-icon (`)
  })

  test('an unknown native line gets no coverage, never a guess', () => {
    expect(planOf('ty bundle --target macos --unknown-flag')).toMatchObject({ kind: 'skip', coverage: 'none', steps: [] })
  })

  test('lines that are not native carry no coverage', () => {
    expect(planOf('ty cache clean').coverage).toBeUndefined()
    expect(planOf('ty bundle --target web').coverage).toBeUndefined()
  })

  test('a web target still runs', () => {
    expect(planOf('ty bundle --target web').kind).toBe('once')
  })

  test('output transcripts are not command blocks', () => {
    const folder = contentFolder({ 'features/doctor/shell.txt': '$ ty doctor\nready\n', 'features/cli/shell.sh': 'ty doctor\n' })
    try {
      expect(CommandExamples.checks(folder).map(check => check.label)).toEqual(['commands / features/cli/shell.sh / ty doctor'])
    } finally {
      rmSync(folder, { recursive: true, force: true })
    }
  })

  test('the same line twice in one block gets two check names', () => {
    const folder = contentFolder({ 'docs/a/example.sh': 'ty preview\nty bundle\nty preview\n' })
    try {
      expect(CommandExamples.checks(folder).map(check => check.label)).toEqual([
        'commands / docs/a/example.sh / ty preview',
        'commands / docs/a/example.sh / ty bundle',
        'commands / docs/a/example.sh / ty preview (2)',
      ])
    } finally {
      rmSync(folder, { recursive: true, force: true })
    }
  })

  test('each line names its kind for the counts', () => {
    const kinds = ['ty bundle', 'yckr --kw serve', 'yckr --k start', 'yckr --kw --k preview', 'yckr --kw-version 1.0 --kw bundle', 'cd my-app']
      .map(line => CommandExamples.kindOf(CommandExamples.parse(line)[0]))
    expect(kinds).toEqual(['ty', 'yckr --kw', 'yckr --k', 'yckr --kw --k', 'yckr --kw', 'other program'])
  })

  test('the yckr.lock of a check pins the staged local engines', () => {
    expect(CommandExamples.pinFile('0.0.0-local')).toBe('format = "1"\n\n[engines]\nkw = "0.0.0-local"\nk = "0.0.0-local"\n')
  })
})
