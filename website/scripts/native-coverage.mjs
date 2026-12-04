import { readFileSync } from 'node:fs'
import { homedir } from 'node:os'
import path from 'node:path'
import { fileURLToPath } from 'node:url'

/** @typedef {'covered'|'close'|'none'} Coverage */
/** @typedef {{arguments:string, coverage:Coverage, steps:string[], note:string}} NativeEntry */

export class NativeCoverage {
  static file = fileURLToPath(new URL('./native-coverage.json', import.meta.url))
  static releaseExtras = path.join(homedir(), '.local', 'share', 'tachyon-ci', 'release-extras.zsh')
  static unknownNote = 'not listed in website/scripts/native-coverage.json'
  static noGate = 'no gate runs it'
  /** @type {BufferEncoding} */
  static encoding = 'utf8'
  /** @type {Coverage} */
  static noCoverage = 'none'
  static labels = { covered: 'native covered', close: 'native close form', none: 'native not covered' }
  static phrases = { covered: 'covered by release-extras', close: 'close form in release-extras', none: '' }
  static flagWithValue = /^(--[^=]+)=(.*)$/
  static specialCharacters = /[.*+?^${}()|[\]\\]/g
  static #table = NativeCoverage.#read()

  /**
   * @param {string[]} words
   * @returns {NativeEntry}
   */
  static of(words) {
    const key = NativeCoverage.#key(words)
    return NativeCoverage.#found(NativeCoverage.#table.get(key), key)
  }

  /**
   * @param {NativeEntry} entry
   * @returns {string}
   */
  static describe(entry) {
    return `${NativeCoverage.#where(entry)}${NativeCoverage.#noteText(entry.note)}`
  }

  /** @returns {NativeEntry[]} */
  static entries() {
    return [...NativeCoverage.#table.values()]
  }

  /** @returns {string[]} */
  static steps() {
    return NativeCoverage.entries().flatMap(entry => entry.steps)
  }

  /**
   * @param {string} [scriptFile]
   * @returns {string[]}
   */
  static warnings(scriptFile = NativeCoverage.releaseExtras) {
    const text = NativeCoverage.#readable(scriptFile)
    const missing = NativeCoverage.#absent(String(text), NativeCoverage.#stepsToCheck(text))
    return missing.map(step => NativeCoverage.#warning(step, scriptFile))
  }

  /** @returns {Map<string, NativeEntry>} */
  static #read() {
    const document = JSON.parse(readFileSync(NativeCoverage.file, NativeCoverage.encoding))
    return new Map(document.forms.map(/** @param {NativeEntry} entry */ entry => [NativeCoverage.#key(entry.arguments.split(' ')), entry]))
  }

  /**
   * @param {string[]} words
   * @returns {string}
   */
  static #key(words) {
    return words.flatMap(NativeCoverage.#splitFlag).join(' ')
  }

  /**
   * @param {string} word
   * @returns {string[]}
   */
  static #splitFlag(word) {
    const match = word.match(NativeCoverage.flagWithValue)
    return match ? [match[1], match[2]] : [word]
  }

  /**
   * @param {NativeEntry | undefined} entry
   * @param {string} key
   * @returns {NativeEntry}
   */
  static #found(entry, key) {
    if (entry) return entry
    return { arguments: key, coverage: NativeCoverage.noCoverage, steps: [], note: NativeCoverage.unknownNote }
  }

  /**
   * @param {NativeEntry} entry
   * @returns {string}
   */
  static #where(entry) {
    if (entry.coverage === NativeCoverage.noCoverage) return NativeCoverage.noGate
    return `${NativeCoverage.phrases[entry.coverage]} ${entry.steps.join(', ')}`
  }

  /**
   * @param {string} note
   * @returns {string}
   */
  static #noteText(note) {
    return note ? ` (${note})` : ''
  }

  /**
   * @param {string} file
   * @returns {string | undefined}
   */
  static #readable(file) {
    try {
      return readFileSync(file, NativeCoverage.encoding)
    } catch {
      return undefined
    }
  }

  /**
   * @param {string | undefined} text
   * @returns {string[]}
   */
  static #stepsToCheck(text) {
    if (text === undefined) return []
    return NativeCoverage.steps()
  }

  /**
   * @param {string} text
   * @param {string[]} steps
   * @returns {string[]}
   */
  static #absent(text, steps) {
    return steps.filter(step => !NativeCoverage.#stepPattern(step).test(text))
  }

  /**
   * @param {string} step
   * @returns {RegExp}
   */
  static #stepPattern(step) {
    const [group, name] = step.split('/')
    const short = name.replace(new RegExp(`^${group}-`), '')
    const names = [name, short].map(word => word.replace(NativeCoverage.specialCharacters, '\\$&'))
    return new RegExp(`(^|[^\\w-])(${names.join('|')})($|[^\\w-])`, 'm')
  }

  /**
   * @param {string} step
   * @param {string} scriptFile
   * @returns {string}
   */
  static #warning(step, scriptFile) {
    return `WARNING: native-coverage.json names the release-extras step ${step}, which ${scriptFile} does not contain`
  }
}
