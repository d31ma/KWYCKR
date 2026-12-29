import assert from 'node:assert/strict'
import { spawnSync } from 'node:child_process'
import { createHash } from 'node:crypto'
import { existsSync, mkdirSync, mkdtempSync, readFileSync, readdirSync, rmSync, writeFileSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { delimiter, join } from 'node:path'
import { test } from 'node:test'
import { fileURLToPath } from 'node:url'

class LatestRelease {
  static ROOT = fileURLToPath(new URL('../../', import.meta.url))
  static ADDRESS = 'https://github.com/d31ma/KWYCKR/releases/latest/download'
  static FIXED_ADDRESS = /d31ma\/KWYCKR\/releases\/download\/v\d/
  static OTHER_SETTING = /\b(?!KWYCKR_)[A-Z]+_(?:BASE_URL|INSTALL_DIR)\b/
  static EXECUTABLE_MODE = 0o755
  static UNIX_SYSTEMS = [
    ['Darwin', 'arm64', 'kwyckr-macos-arm64'],
    ['Darwin', 'x86_64', 'kwyckr-macos-x64'],
    ['Linux', 'aarch64', 'kwyckr-linux-arm64'],
    ['Linux', 'x86_64', 'kwyckr-linux-x64'],
  ]
  static INSTALL_TEXTS = [
    'docs/GUIDE.md',
    'website/content/docs/introduction/install/example.sh',
    'website/content/docs/introduction/install/section.json',
    'website/client/shared/data/docs.json',
    'website/client/shared/data/hero.json',
    'website/client/shared/data/quickstart.json',
  ]
  static CURL = '#!/bin/sh\nset -eu\ncase "$2" in\n  "$RELEASE_ADDRESS"/*) cp "$RELEASE_FILES/${2##*/}" "$4" ;;\n  *) echo "no such address: $2" >&2; exit 22 ;;\nesac\n'
  static UNAME = '#!/bin/sh\ncase "$1" in -s) echo "$SYSTEM_NAME" ;; *) echo "$SYSTEM_MACHINE" ;; esac\n'

  /** @param {string} path @returns {string} */
  static text(path) {
    return readFileSync(join(LatestRelease.ROOT, path), 'utf8')
  }

  /** @returns {string[]} */
  static programs() {
    const names = LatestRelease.text('.github/workflows/publish.yml').matchAll(/^ +(?:- )?asset: (kwyckr-\S+)$/gm)
    return [...new Set([...names].map(([, name]) => name))].sort()
  }

  /** @param {string} name @returns {string} */
  static program(name) {
    return `program ${name}\n`
  }

  /** @returns {string} */
  static folder() {
    const folder = mkdtempSync(join(tmpdir(), 'latest-release-'))
    for (const name of ['tools', 'files', 'installed']) mkdirSync(join(folder, name))
    writeFileSync(join(folder, 'tools/curl'), LatestRelease.CURL, { mode: LatestRelease.EXECUTABLE_MODE })
    writeFileSync(join(folder, 'tools/uname'), LatestRelease.UNAME, { mode: LatestRelease.EXECUTABLE_MODE })
    LatestRelease.programs().forEach((name) => LatestRelease.writeProgram(join(folder, 'files', name), name))
    return folder
  }

  /** @param {string} path @param {string} name */
  static writeProgram(path, name) {
    writeFileSync(path, LatestRelease.program(name))
    writeFileSync(`${path}.sha256`, LatestRelease.checksum(name))
  }

  /** @param {string} name @returns {string} */
  static checksum(name) {
    return `${createHash('sha256').update(LatestRelease.program(name)).digest('hex')}  ${name}\n`
  }

  /** @param {string} folder @param {string[]} system @param {Record<string, string>} [settings] */
  static install(folder, [name, machine], settings = {}) {
    return spawnSync('sh', [join(LatestRelease.ROOT, 'install.sh')], {
      cwd: folder,
      encoding: 'utf8',
      env: {
        PATH: `${join(folder, 'tools')}${delimiter}${process.env.PATH}`,
        HOME: folder,
        TMPDIR: folder,
        KWYCKR_INSTALL_DIR: join(folder, 'installed'),
        RELEASE_ADDRESS: LatestRelease.ADDRESS,
        RELEASE_FILES: join(folder, 'files'),
        SYSTEM_NAME: name,
        SYSTEM_MACHINE: machine,
        ...settings,
      },
    })
  }

  /** @param {string} folder @returns {string[]} */
  static installed(folder) {
    return readdirSync(join(folder, 'installed'))
  }

  /** @returns {string} */
  static windowsAddress() {
    const address = LatestRelease.text('install.ps1').match(/return "(https:\/\/github\.com\/\$repo\/[^"]+)"/)
    return String(address?.[1]).replace('$repo', 'd31ma/KWYCKR')
  }
}

for (const system of LatestRelease.UNIX_SYSTEMS) {
  test(`a plain install on ${system[0]} ${system[1]} gets ${system[2]} from the latest release`, () => {
    const folder = LatestRelease.folder()
    const answer = LatestRelease.install(folder, system)
    assert.equal(answer.status, 0, answer.stderr)
    assert.equal(readFileSync(join(folder, 'installed/kwyckr'), 'utf8'), LatestRelease.program(system[2]))
  })
}

test('an install from a named download folder asks only that folder', () => {
  const folder = LatestRelease.folder()
  const address = 'https://example.test/release'
  const answer = LatestRelease.install(folder, LatestRelease.UNIX_SYSTEMS[0], { KWYCKR_BASE_URL: address, RELEASE_ADDRESS: address })
  assert.equal(answer.status, 0, answer.stderr)
  assert.ok(existsSync(join(folder, 'installed/kwyckr')))
})

test('a release without the program installs nothing', () => {
  const folder = LatestRelease.folder()
  rmSync(join(folder, 'files/kwyckr-macos-arm64'))
  assert.notEqual(LatestRelease.install(folder, LatestRelease.UNIX_SYSTEMS[0]).status, 0)
  assert.deepEqual(LatestRelease.installed(folder), [])
})

test('a release without the checksum file of the program installs nothing', () => {
  const folder = LatestRelease.folder()
  rmSync(join(folder, 'files/kwyckr-macos-arm64.sha256'))
  const answer = LatestRelease.install(folder, LatestRelease.UNIX_SYSTEMS[0])
  assert.notEqual(answer.status, 0)
  assert.match(answer.stderr, /No checksum published for kwyckr-macos-arm64\. Aborting\./)
  assert.deepEqual(LatestRelease.installed(folder), [])
})

test('a checksum file that states another checksum or another program installs nothing', () => {
  for (const record of [`${'0'.repeat(64)}  kwyckr-macos-arm64\n`, LatestRelease.checksum('kwyckr-macos-x64')]) {
    const folder = LatestRelease.folder()
    writeFileSync(join(folder, 'files/kwyckr-macos-arm64.sha256'), record)
    assert.notEqual(LatestRelease.install(folder, LatestRelease.UNIX_SYSTEMS[0]).status, 0)
    assert.deepEqual(LatestRelease.installed(folder), [])
  }
})

test('the Windows installer reads the checksum file beside the program', () => {
  assert.ok(LatestRelease.text('install.ps1').includes('Invoke-WebRequest -Uri "$BaseUrl/$asset.sha256"'))
})

test('the Windows installer asks the latest release for a program that the release has', () => {
  assert.equal(LatestRelease.windowsAddress(), LatestRelease.ADDRESS)
  assert.ok(LatestRelease.text('install.ps1').includes('return "kwyckr-windows-$Architecture.exe"'))
  for (const architecture of ['x64', 'arm64']) assert.ok(LatestRelease.programs().includes(`kwyckr-windows-${architecture}.exe`), architecture)
})

test('the publish job marks the finished release as the latest', () => {
  assert.match(LatestRelease.text('.github/workflows/publish.yml'), /gh release edit "\$\{TAG\}" --repo "\$\{REPOSITORY\}" --draft=false --latest\n/)
})

for (const path of LatestRelease.INSTALL_TEXTS) {
  test(`${path} installs the latest release with the settings that the installers read`, () => {
    const text = LatestRelease.text(path)
    assert.ok(text.includes(`${LatestRelease.ADDRESS}/install.`))
    assert.doesNotMatch(text, LatestRelease.FIXED_ADDRESS)
    assert.doesNotMatch(text, LatestRelease.OTHER_SETTING)
  })
}

test('the release documentation names no fixed release and no other setting', () => {
  const text = LatestRelease.text('docs/RELEASE_ENGINEERING.md')
  assert.doesNotMatch(text, LatestRelease.FIXED_ADDRESS)
  assert.doesNotMatch(text, LatestRelease.OTHER_SETTING)
})
