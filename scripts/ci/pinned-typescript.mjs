import { appendFileSync, existsSync } from 'node:fs'
import path from 'node:path'
import { fileURLToPath } from 'node:url'

class PinnedTypeScript {
  static programs = ['tsc', 'tsc.exe', 'tsc.cmd']
  static strictVariables = ['CI', 'KWYCKR_TEST_UNITS_REQUIRE_TOOLCHAINS']
  static defaultFolder = fileURLToPath(new URL('../../node_modules/.bin', import.meta.url))

  static main() {
    const folder = path.resolve(process.argv[2] ?? PinnedTypeScript.defaultFolder)
    if (PinnedTypeScript.#isInstalled(folder)) return PinnedTypeScript.#putFirst(folder)
    PinnedTypeScript.#reportMissing(folder)
  }

  /** @param {string} folder @returns {boolean} */
  static #isInstalled(folder) {
    return PinnedTypeScript.programs.some(program => existsSync(path.join(folder, program)))
  }

  /** @param {string} folder */
  static #putFirst(folder) {
    const searchPath = [folder, process.env.PATH ?? ''].join(path.delimiter)
    appendFileSync(PinnedTypeScript.#environmentFile(), `PATH=${searchPath}\n`)
  }

  /** @returns {string} */
  static #environmentFile() {
    const file = process.env.NEXTEST_ENV
    if (!file) throw new Error('NEXTEST_ENV is not set. cargo nextest runs this script; .config/nextest.toml names it.')
    return file
  }

  /** @param {string} folder */
  static #reportMissing(folder) {
    console.error(`The TypeScript compiler that this repository pins is not in ${folder}. The TypeScript tests need it. Run \`bun install --frozen-lockfile\` in the repository root.`)
    if (PinnedTypeScript.strictVariables.some(name => process.env[name] !== undefined)) process.exitCode = 1
  }
}

PinnedTypeScript.main()
