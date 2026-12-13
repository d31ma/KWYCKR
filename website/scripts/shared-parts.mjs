import { cpSync, existsSync, readFileSync, readdirSync, rmSync, statSync } from 'node:fs'
import path from 'node:path'
import { fileURLToPath } from 'node:url'

export class SharedParts {
  static website = fileURLToPath(new URL('..', import.meta.url))
  static RULE_TOPICS = [
    'cohesive-services',
    'utilities',
    'delegates',
    'dependency-direction',
    'plain-english-names',
    'small-signatures',
    'named-values',
    'public-only-when-used',
    'simpler-forms',
    'types-in-every-language',
  ]
  static OTHER_PARTS = [
    'content/docs/glossary',
    'client/components/site/family',
    'client/shared/data/family.json',
    'client/shared/styles/site.css',
    'client/components/site/layout',
    'client/components/docs/sidebar',
    'client/services/DrawerService.js',
    'client/tests/DrawerServiceTest.js',
    'client/shared/assets/duvay',
    'scripts/build-duvay.mjs',
    'duvay.project.json',
    'vendor/duvay',
    'ui',
  ]
  static COPY = '--copy'
  static CHECK = '--check'
  static USAGE = 'usage: node scripts/shared-parts.mjs --copy|--check <other website folder>'

  /** @returns {string[]} */
  static parts() {
    const topics = SharedParts.RULE_TOPICS.map((topic) => `content/docs/${topic}`)
    return [...topics, ...SharedParts.OTHER_PARTS]
  }

  /** @param {string} source @param {string} target @returns {void} */
  static copy(source, target) {
    for (const part of SharedParts.parts()) SharedParts._copyPart(source, target, part)
  }

  /** @param {string} source @param {string} target @returns {string[]} */
  static differences(source, target) {
    const files = SharedParts.parts().flatMap((part) => SharedParts._files(source, part))
    const missing = SharedParts.parts().flatMap((part) => SharedParts._files(target, part))
    const names = [...new Set([...files, ...missing])].sort()
    return names.filter((name) => !SharedParts._same(source, target, name))
  }

  /** @param {string[]} argumentsList @returns {number} */
  static run(argumentsList) {
    const [mode, folder] = argumentsList
    if (!folder) return SharedParts._fail(SharedParts.USAGE)
    if (mode === SharedParts.COPY) return SharedParts._copyAndReport(path.resolve(folder))
    if (mode === SharedParts.CHECK) return SharedParts._checkAndReport(path.resolve(folder))
    return SharedParts._fail(SharedParts.USAGE)
  }

  /** @param {string} target @returns {number} */
  static _copyAndReport(target) {
    SharedParts.copy(SharedParts.website, target)
    process.stdout.write(`Copied ${SharedParts.parts().length} shared parts to ${target}\n`)
    return 0
  }

  /** @param {string} target @returns {number} */
  static _checkAndReport(target) {
    const changed = SharedParts.differences(SharedParts.website, target)
    if (changed.length > 0) return SharedParts._fail(`These shared files differ in ${target}:\n${changed.join('\n')}`)
    process.stdout.write(`The shared parts in ${target} match.\n`)
    return 0
  }

  /** @param {string} message @returns {number} */
  static _fail(message) {
    process.stderr.write(`${message}\n`)
    return 1
  }

  /** @param {string} source @param {string} target @param {string} part @returns {void} */
  static _copyPart(source, target, part) {
    const to = path.join(target, part)
    rmSync(to, { recursive: true, force: true })
    cpSync(path.join(source, part), to, { recursive: true })
  }

  /** @param {string} root @param {string} part @returns {string[]} */
  static _files(root, part) {
    const full = path.join(root, part)
    if (!existsSync(full)) return []
    if (statSync(full).isFile()) return [part]
    return readdirSync(full, { recursive: true, withFileTypes: true })
      .filter((entry) => entry.isFile())
      .map((entry) => path.relative(root, path.join(entry.parentPath, entry.name)))
  }

  /** @param {string} source @param {string} target @param {string} name @returns {boolean} */
  static _same(source, target, name) {
    const left = path.join(source, name)
    const right = path.join(target, name)
    if (!existsSync(left) || !existsSync(right)) return false
    return readFileSync(left).equals(readFileSync(right))
  }
}

if (process.argv[1] === fileURLToPath(import.meta.url)) process.exitCode = SharedParts.run(process.argv.slice(2))
