import assert from 'node:assert/strict'
import { spawnSync } from 'node:child_process'
import { chmodSync, mkdtempSync, readFileSync, realpathSync, writeFileSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { join } from 'node:path'
import { fileURLToPath } from 'node:url'
import { test } from 'node:test'
import { ProductBinaries } from './product-binaries.mjs'
import { SiteArtifacts } from './site-artifacts.mjs'

class SitePreview {
  static script = fileURLToPath(new URL('./run-site.mjs', import.meta.url))
  static shellRecorder = { skip: process.platform === 'win32' ? 'the launcher recorder is a shell script' : false }
  static executableMode = 0o755
  static version = ProductBinaries.engineVersion
  static wholeApp = ['--kw', '--k', '--kw-version', SitePreview.version, '--k-version', SitePreview.version]

  /** @param {string[]} rest @returns {{status: number|null, stderr: string, folder: string, arguments: string[]}} */
  static run(rest) {
    const folder = realpathSync(mkdtempSync(join(tmpdir(), 'run-site-preview-')))
    writeFileSync(join(folder, 'frontend'), 'frontend bytes')
    writeFileSync(join(folder, 'backend'), 'backend bytes')
    const recorded = join(folder, 'launcher-arguments.txt')
    writeFileSync(join(folder, 'launcher'), `#!/bin/sh\nprintf '%s\\n' "$@" > '${recorded}'\n`)
    chmodSync(join(folder, 'launcher'), SitePreview.executableMode)
    const environment = { ...process.env, KWYCKR_BIN: join(folder, 'frontend'), KYCKR_BIN: join(folder, 'backend'), YCKR_BIN: join(folder, 'launcher'), CARGO_TARGET_DIR: join(folder, 'target') }
    const result = spawnSync(process.execPath, [SitePreview.script, 'preview', ...rest], { cwd: folder, env: environment, encoding: 'utf8' })
    return { status: result.status, stderr: result.stderr, folder, arguments: readFileSync(recorded, 'utf8').trimEnd().split('\n') }
  }
}

test('run-site preview gives yckr the project right after the command and the default output folder after it', SitePreview.shellRecorder, () => {
  const project = join(tmpdir(), 'site-project')
  const run = SitePreview.run([project])
  assert.equal(run.status, 0, run.stderr)
  assert.deepEqual(run.arguments, [...SitePreview.wholeApp, 'preview', project, '--out-dir', SiteArtifacts.web(run.folder)])
})

test('run-site preview without a project gives yckr only the default output folder', SitePreview.shellRecorder, () => {
  const run = SitePreview.run([])
  assert.equal(run.status, 0, run.stderr)
  assert.deepEqual(run.arguments, [...SitePreview.wholeApp, 'preview', '--out-dir', SiteArtifacts.web(run.folder)])
})
