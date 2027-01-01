import assert from 'node:assert/strict'
import { spawnSync } from 'node:child_process'
import { chmodSync, copyFileSync, existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs'
import { tmpdir } from 'node:os'
import path from 'node:path'
import { after, test } from 'node:test'
import { fileURLToPath } from 'node:url'

class DrillStage {
  static scripts = fileURLToPath(new URL('./', import.meta.url))
  static copied = ['lifecycle-drill.sh', 'release-version.mjs']
  static executable = 0o755
  static releasesPage = 'https://github.com/d31ma/KWYCKR/releases'
  static candidateVersion = '27.01.02.01'
  static systems = { darwin: 'macos', linux: 'linux' }
  static architectures = { arm64: 'aarch64', x64: 'x86_64' }
  static folders = []

  static curl = `#!/usr/bin/env bash
for last in "$@"; do case "$last" in http*) url=$last ;; esac; done
case "$url" in http://127.0.0.1:*) PATH="\${PATH#*:}" exec curl "$@" ;; esac
echo "$url" >> "$STAGE/requests"
case "$url" in
  */latest) printf 'HTTP/2 302\\r\\nlocation: ${DrillStage.releasesPage}/tag/v%s\\r\\n' "$LATEST_RELEASE"; exit 0 ;;
esac
file="$STAGE/published/\${url##*/download/}"
[ -f "$file" ] || exit 22
while [ $# -gt 0 ]; do [ "$1" = -o ] && cp "$file" "$2"; shift; done
`

  static launcher = `#!/usr/bin/env node
import { appendFileSync, readFileSync, statSync } from 'node:fs'
import { createServer } from 'node:http'
const [engine, pathFlag, program, command, project, ...rest] = process.argv.slice(2)
appendFileSync(process.env.STAGE + '/caches', JSON.parse(readFileSync(process.env.HOME + '/.yckr/config.json', 'utf8')).cache.dir + '\\n')
const option = (name) => rest[rest.indexOf(name) + 1]
const key = readFileSync(option('--key-file'), 'utf8').trim()
if ((statSync(option('--key-file')).mode & 0o777) !== 0o600 || key.length < 32) throw new Error('the key file is not private')
if (!statSync(program).isFile()) throw new Error('no program')
const call = [engine, pathFlag, command].join(' ')
if (call === '--k --k-path serve' && rest.includes('--production')) {
  if (process.env.NO_CONFINEMENT && option('--egress-floor') !== 'proxy') { console.error('KY2113'); process.exit(1) }
  if (process.env.NO_CONFINEMENT && JSON.parse(readFileSync(project + '/server/application.drill.json', 'utf8')).egress.enforcement !== 'proxy') throw new Error('no proxy profile')
  createServer((request, response) => response.end(request.headers.key === key ? readFileSync(project + '/server/data/notes.json') : 'refused')).listen(Number(option('--port')), '127.0.0.1', () => console.log('ready at ' + option('--port')))
} else if (call === '--kw --kw-path start') {
  createServer(async (_, response) => response.end(await (await fetch(option('--backend'), { headers: { key } })).text())).listen(Number(option('--port')), '127.0.0.1')
} else throw new Error('unknown start ' + call)
`

  static productBinaries = `import { fileURLToPath } from 'node:url'
export class ProductBinaries {
  static launcher() { return fileURLToPath(new URL('../tools/yckr.mjs', import.meta.url)) }
  static presentKyckr() { return ProductBinaries.launcher() }
}
`

  constructor() {
    this.root = mkdtempSync(path.join(tmpdir(), 'lifecycle-drill-test-'))
    DrillStage.folders.push(this.root)
    for (const folder of ['scripts/release', 'tools', 'published', 'work', 'logs']) mkdirSync(path.join(this.root, folder), { recursive: true })
    for (const name of DrillStage.copied) copyFileSync(path.join(DrillStage.scripts, name), path.join(this.root, 'scripts/release', name))
    writeFileSync(path.join(this.root, 'scripts/product-binaries.mjs'), DrillStage.productBinaries)
    this.#program(path.join(this.root, 'tools/curl'), DrillStage.curl)
    this.#program(path.join(this.root, 'tools/yckr.mjs'), DrillStage.launcher)
    this.candidate = this.#archive('candidate', DrillStage.candidateVersion)
  }

  static removeAll() {
    for (const folder of DrillStage.folders) rmSync(folder, { recursive: true, force: true })
  }

  /** @param {string} version */
  static archiveName(version) {
    return `kwyckr-${version}-${DrillStage.architectures[process.arch]}-${DrillStage.systems[process.platform]}`
  }

  /** @param {string} version */
  publish(version) {
    const folder = `published/v${version}`
    const archive = this.#archive(folder, version)
    this.#shell('shasum -a 256 *.tar.gz > SHA256SUMS', path.dirname(archive))
  }

  /** @param {{from?: string, latest?: string, confined?: boolean, settings?: Record<string, string>}} run */
  drill({ from, latest = 'none', confined = true, settings = {} }) {
    const start = from === undefined ? [] : ['--from', from]
    const { DRILL_FROM: _from, DRILL_RELEASE_URL: _url, ...inherited } = process.env
    const environment = { ...inherited, ...settings, STAGE: this.root, LATEST_RELEASE: latest, NO_CONFINEMENT: confined ? '' : 'yes', TMPDIR: path.join(this.root, 'work'), PATH: `${path.join(this.root, 'tools')}${path.delimiter}${process.env.PATH}` }
    const script = path.join(this.root, 'scripts/release/lifecycle-drill.sh')
    const result = spawnSync('bash', [script, ...start, '--candidate', this.candidate, '--log-dir', path.join(this.root, 'logs')], { env: environment, encoding: 'utf8' })
    const requests = path.join(this.root, 'requests')
    return { status: result.status, output: result.stdout + result.stderr, requests: existsSync(requests) ? readFileSync(requests, 'utf8').trim().split('\n') : [] }
  }

  /** @param {string} name @returns {string[]} */
  lines(name) {
    return readFileSync(path.join(this.root, name), 'utf8').trim().split('\n')
  }

  damageCandidate() {
    const folder = path.join(this.root, 'candidate')
    this.#shell('tar -xzf *.tar.gz && rm *.tar.gz && printf damaged >> */bin/kwyckr && tar -czf damaged.tar.gz kwyckr-*', folder)
    this.candidate = path.join(folder, 'damaged.tar.gz')
  }

  /** @param {string} folder @param {string} version */
  #archive(folder, version) {
    const parent = path.join(this.root, folder)
    const name = DrillStage.archiveName(version)
    mkdirSync(path.join(parent, name, 'bin'), { recursive: true })
    writeFileSync(path.join(parent, name, 'manifest.json'), JSON.stringify({ release_version: version }))
    this.#program(path.join(parent, name, 'bin/kwyckr'), DrillStage.#kwyckr(version))
    this.#shell(`cd ${name} && find . -type f ! -name SHA256SUMS -print0 | xargs -0 shasum -a 256 > SHA256SUMS && cd .. && tar -czf ${name}.tar.gz ${name} && rm -r ${name}`, parent)
    return path.join(parent, `${name}.tar.gz`)
  }

  /** @param {string} version */
  static #kwyckr(version) {
    return `#!/usr/bin/env bash
set -euo pipefail
case "$1" in
  --version) echo "${version} (stand-in)" ;;
  init) mkdir -p "$2/client/pages" "$2/server/controllers" "$2/server/data"; echo '<main />' > "$2/client/pages/view.html"; echo '{}' > "$2/package.json" ;;
  bundle) node -p 'JSON.parse(require("node:fs").readFileSync(process.env.HOME + "/.yckr/config.json", "utf8")).cache.dir' >> "$STAGE/caches"; cp "$2/.env" "$STAGE/sample.env"; mkdir -p "$2/dist"; echo ${version} > "$2/dist/index.html" ;;
  migrate) test ! -e "$3/server/routes" ;;
esac
`
  }

  /** @param {string} file @param {string} text */
  #program(file, text) {
    writeFileSync(file, text)
    chmodSync(file, DrillStage.executable)
  }

  /** @param {string} command @param {string} folder */
  #shell(command, folder) {
    const result = spawnSync('bash', ['-euo', 'pipefail', '-c', command], { cwd: folder, encoding: 'utf8' })
    assert.equal(result.status, 0, result.stderr)
  }
}

after(() => DrillStage.removeAll())

test('the drill skips the upgrade from 26.46.02, says so, and still runs the candidate', () => {
  const run = new DrillStage().drill({ from: '26.46.02' })
  assert.equal(run.status, 0, run.output)
  assert.match(run.output, /^SKIPPED: .*26\.46\.02/m)
  assert.match(run.output, /candidate served the stored data/)
  assert.match(run.output, /uninstall left nothing behind/)
  assert.doesNotMatch(run.output, /=== (fetch-previous|upgrade|rollback) /)
  assert.match(run.output, /^PASS: .*without the upgrade/m)
  assert.deepEqual(run.requests, [])
})

test('every program of the sample app uses the cache folder of the drill', () => {
  const stage = new DrillStage()
  const run = stage.drill({ from: '26.46.02' })
  assert.equal(run.status, 0, run.output)
  const caches = stage.lines('caches')
  assert.equal(caches.length, 3)
  assert.equal(new Set(caches).size, 1)
  assert.match(caches[0], /\/work\/kwyckr-lifecycle-[^/]+\/cache$/)
})

test('the sample app keeps a secret with a neutral name', () => {
  const stage = new DrillStage()
  const run = stage.drill({ from: '26.46.02' })
  assert.equal(run.status, 0, run.output)
  assert.deepEqual(stage.lines('sample.env'), ['DRILL_SECRET=kept'])
})

test('the drill skips the upgrade when 26.46.02 is the latest published release', () => {
  const run = new DrillStage().drill({ latest: '26.46.02' })
  assert.equal(run.status, 0, run.output)
  assert.match(run.output, /^SKIPPED: .*26\.46\.02/m)
  assert.deepEqual(run.requests, [`${DrillStage.releasesPage}/latest`])
})

test('DRILL_FROM chooses the release to start from when --from is missing', () => {
  const run = new DrillStage().drill({ settings: { DRILL_FROM: '26.46.02' } })
  assert.equal(run.status, 0, run.output)
  assert.match(run.output, /^SKIPPED: .*26\.46\.02/m)
  assert.deepEqual(run.requests, [])
})

test('DRILL_RELEASE_URL replaces the download folder of the release to start from', () => {
  const folder = 'https://mirror.example/kept'
  const run = new DrillStage().drill({ from: '26.46.03', settings: { DRILL_RELEASE_URL: folder } })
  assert.notEqual(run.status, 0, run.output)
  assert.deepEqual(run.requests, [`${folder}/${DrillStage.archiveName('26.46.03')}.tar.gz`])
})

test('the drill runs the app with egress enforcement proxy on a host that cannot confine handlers', () => {
  const run = new DrillStage().drill({ from: '26.46.02', confined: false })
  assert.equal(run.status, 0, run.output)
  assert.match(run.output, /this host cannot confine handler egress \(KY2113\)/)
  assert.match(run.output, /candidate backend got ready with handler egress enforcement proxy/)
})

test('the drill still refuses a damaged candidate when it skips the upgrade', () => {
  const stage = new DrillStage()
  stage.damageCandidate()
  const run = stage.drill({ from: '26.46.02' })
  assert.notEqual(run.status, 0, run.output)
  assert.match(run.output, /candidate archive contents do not match/)
})

for (const version of ['26.46.01', '26.46.03', '26.46.02-1', '26.12.05.01']) {
  test(`the drill never skips the upgrade from ${version}`, () => {
    const run = new DrillStage().drill({ from: version })
    assert.notEqual(run.status, 0, run.output)
    assert.doesNotMatch(run.output, /SKIPPED/)
    assert.deepEqual(run.requests, [`${DrillStage.releasesPage}/download/v${version}/${DrillStage.archiveName(version)}.tar.gz`])
  })
}

test('the drill upgrades from the latest published release with a four-part version', () => {
  const stage = new DrillStage()
  stage.publish('26.12.05.01')
  const run = stage.drill({ latest: '26.12.05.01' })
  assert.equal(run.status, 0, run.output)
  assert.doesNotMatch(run.output, /SKIPPED/)
  assert.match(run.output, /=== upgrade rc=0/)
  assert.match(run.output, /=== rollback rc=0/)
  assert.match(run.output, /^PASS: release lifecycle drill 26\.12\.05\.01 -> candidate -> 26\.12\.05\.01$/m)
})

for (const version of ['26.13.05.01', '26.12', 'nightly']) {
  test(`the drill refuses the latest published release ${version}, which is not a version`, () => {
    const run = new DrillStage().drill({ latest: version })
    assert.notEqual(run.status, 0, run.output)
    assert.match(run.output, new RegExp(`the latest published release is '${version}', not a version`))
  })
}
