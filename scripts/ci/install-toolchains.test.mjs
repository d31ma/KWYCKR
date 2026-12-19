import assert from 'node:assert/strict'
import { execFileSync, spawnSync } from 'node:child_process'
import { createHash } from 'node:crypto'
import { copyFileSync, mkdirSync, mkdtempSync, readFileSync, realpathSync, writeFileSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { join } from 'node:path'
import { test } from 'node:test'
import { fileURLToPath, pathToFileURL } from 'node:url'

class PyodideInstall {
  static scripts = fileURLToPath(new URL('..', import.meta.url))
  static posixOnly = { skip: process.platform === 'win32' ? 'the stand-in archive is made with tar and bzip2' : false }
  static files = ['pyodide.mjs', 'pyodide.asm.mjs', 'pyodide.asm.wasm', 'python_stdlib.zip', 'pyodide-lock.json']
  static version = '314.0.7'
  static archive = 'pyodide-core-314.0.7.tar.bz2'
  static defaults = { darwin: 'Library/Caches/Yckr', linux: '.cache/yckr' }

  /** @returns {{ home: string, script: string }} */
  static create() {
    const home = realpathSync(mkdtempSync(join(tmpdir(), 'install-toolchains-')))
    mkdirSync(join(home, 'scripts', 'ci'), { recursive: true })
    for (const name of ['machine-config.mjs', 'machine-toolchains.mjs']) copyFileSync(join(PyodideInstall.scripts, name), join(home, 'scripts', name))
    const script = join(home, 'scripts', 'ci', 'install-toolchains.mjs')
    writeFileSync(script, PyodideInstall.pinnedScript(PyodideInstall.standInArchive(home)))
    return { home, script }
  }

  /** @param {string} home @returns {string} */
  static standInArchive(home) {
    mkdirSync(join(home, 'source', 'pyodide'), { recursive: true })
    for (const name of PyodideInstall.files) writeFileSync(join(home, 'source', 'pyodide', name), name)
    const archive = join(home, PyodideInstall.archive)
    execFileSync('tar', ['-cjf', archive, '-C', join(home, 'source'), 'pyodide'])
    return archive
  }

  /** @param {string} archive @returns {string} */
  static pinnedScript(archive) {
    const source = readFileSync(join(PyodideInstall.scripts, 'ci', 'install-toolchains.mjs'), 'utf8')
    const sum = createHash('sha256').update(readFileSync(archive)).digest('hex')
    const pin = /(static pyodide = \{\s*url: ')[^']+(',\s*sha256: ')[^']+/
    assert.match(source, pin)
    return source.replace(pin, `$1${pathToFileURL(archive)}$2${sum}`)
  }

  /** @param {{ home: string, script: string }} install @param {Record<string, string>} [extra] */
  static run(install, extra = {}) {
    const environment = { PATH: process.env.PATH ?? '', HOME: install.home, ...extra }
    const result = spawnSync(process.execPath, [install.script, join(install.home, 'toolchains'), 'pyodide'], { env: environment, encoding: 'utf8' })
    assert.equal(result.status, 0, result.stderr)
  }

  /** @param {string} cache */
  static assertInstalled(cache) {
    for (const name of PyodideInstall.files) assert.equal(readFileSync(join(cache, 'python-web', PyodideInstall.version, name), 'utf8'), name)
  }
}

test('Pyodide goes into the default cache folder that kwyckr reads', PyodideInstall.posixOnly, () => {
  const install = PyodideInstall.create()
  PyodideInstall.run(install, { TAC_CACHE_DIR: join(install.home, 'old-name') })
  PyodideInstall.assertInstalled(join(install.home, PyodideInstall.defaults[process.platform] ?? PyodideInstall.defaults.linux))
})

test('Pyodide goes into the cache folder that the machine config names', PyodideInstall.posixOnly, () => {
  const install = PyodideInstall.create()
  const cache = join(install.home, 'chosen-cache')
  mkdirSync(join(install.home, '.yckr'))
  writeFileSync(join(install.home, '.yckr', 'config.json'), JSON.stringify({ format: 1, cache: { dir: cache } }))
  PyodideInstall.run(install)
  PyodideInstall.assertInstalled(cache)
})
