import { readdirSync, readFileSync } from 'node:fs'
import path from 'node:path'
import { NativeCoverage } from './native-coverage.mjs'

/** @typedef {{text:string, program:string, arguments:string[], environment:Record<string,string>}} Command */
/** @typedef {{kind:'once'|'server'|'init'|'skip', product?:string, engines?:string[], arguments?:string[], environment?:Record<string,string>, needsBundle?:boolean, reason?:string, coverage?:import('./native-coverage.mjs').Coverage, steps?:string[]}} CommandPlan */
/** @typedef {{reason?:string, coverage?:import('./native-coverage.mjs').Coverage, steps?:string[]}} NativeSkip */
/** @typedef {{label:string, source:string, command:Command, plan:CommandPlan}} CommandCheck */
/** @typedef {{engines:string[], rest:string[]}} EngineCall */

export class CommandExamples {
  static suffix = '.sh'
  static labelPrefix = 'commands'
  static products = new Set(['ty', 'yckr'])
  static launcher = 'yckr'
  static engineFlags = new Map([['--kw', 'kw'], ['--k', 'k'], ['--b', 'b']])
  static versionFlags = new Set(['--kw-version', '--k-version', '--b-version'])
  static launcherFlags = new Set(['--quiet'])
  static serverCommands = new Set(['serve', 'dev', 'preview', 'start'])
  static bundleFirstCommand = 'start'
  static initCommand = 'init'
  static cacheCommand = 'cache'
  static cacheClean = 'clean'
  static webTarget = 'web'
  static targetFlags = new Set(['--target', '--targets'])
  static nativeFlags = new Set(['--native', '--device', '--arch'])
  static portFlag = '--port'
  static portPrefix = '--port='
  static localPort = '0'
  static skipTools = '--skip-tools'
  static storageEngine = 'b'
  static pipe = '|'
  static commentMark = '#'
  static environmentWord = /^([A-Z][A-Z0-9_]*)=(.*)$/
  static placeholder = /[<>]/
  static continuation = /\\\n\s*/g
  static word = /"([^"]*)"|'([^']*)'|(\S+)/g
  static pinFormat = 'format = "1"'
  static otherKind = 'other program'
  static reasons = {
    otherProgram: 'not a ty or yckr command',
    placeholder: 'the line has a placeholder such as <command>',
    pipeline: 'the line pipes into another program',
    native: 'native target',
    sharedCache: 'clears the shared runtime cache of this machine',
    storageEngine: 'needs the byckr storage engine, which this gate does not stage',
  }

  /**
   * @param {string} contentFolder
   * @returns {CommandCheck[]}
   */
  static checks(contentFolder) {
    const blocks = CommandExamples.#commandFiles(contentFolder, '')
    return CommandExamples.#numbered(blocks.flatMap(source => CommandExamples.#fileChecks(contentFolder, source)))
  }

  /**
   * @param {string} text
   * @returns {Command[]}
   */
  static parse(text) {
    const lines = text.replace(CommandExamples.continuation, ' ').split('\n').map(line => line.trim())
    return lines.filter(CommandExamples.#isCommandLine).map(CommandExamples.#command)
  }

  /**
   * @param {Command} command
   * @returns {CommandPlan}
   */
  static plan(command) {
    const call = CommandExamples.#engineCall(command)
    const reason = CommandExamples.#skipReason(command, call)
    const native = CommandExamples.#nativeSkip(reason, call.rest)
    return CommandExamples.#planFor(command, call, reason, native)
  }

  /**
   * @param {Command} command
   * @returns {string}
   */
  static kindOf(command) {
    const engines = CommandExamples.#engineCall(command).engines
    return CommandExamples.#kindName(command.program, engines)
  }

  /**
   * @param {string} program
   * @param {string[]} engines
   * @returns {string}
   */
  static #kindName(program, engines) {
    if (!CommandExamples.products.has(program)) return CommandExamples.otherKind
    return [program, ...engines.map(engine => `--${engine}`)].join(' ')
  }

  /**
   * @param {string} version
   * @returns {string}
   */
  static pinFile(version) {
    return `${CommandExamples.pinFormat}\n\n[engines]\nkw = "${version}"\nk = "${version}"\n`
  }

  /**
   * @param {string} root
   * @param {string} relative
   * @returns {string[]}
   */
  static #commandFiles(root, relative) {
    const entries = readdirSync(path.join(root, relative), { withFileTypes: true })
    const sorted = entries.sort((left, right) => left.name.localeCompare(right.name))
    return sorted.flatMap(entry => CommandExamples.#entryFiles(root, path.posix.join(relative, entry.name), entry.isDirectory()))
  }

  /**
   * @param {string} root
   * @param {string} relative
   * @param {boolean} isFolder
   * @returns {string[]}
   */
  static #entryFiles(root, relative, isFolder) {
    if (isFolder) return CommandExamples.#commandFiles(root, relative)
    return relative.endsWith(CommandExamples.suffix) ? [relative] : []
  }

  /**
   * @param {string} root
   * @param {string} source
   * @returns {CommandCheck[]}
   */
  static #fileChecks(root, source) {
    const commands = CommandExamples.parse(readFileSync(path.join(root, source), 'utf8'))
    return commands.map(command => ({
      label: `${CommandExamples.labelPrefix} / ${source} / ${command.text}`,
      source,
      command,
      plan: CommandExamples.plan(command),
    }))
  }

  /**
   * @param {CommandCheck[]} checks
   * @returns {CommandCheck[]}
   */
  static #numbered(checks) {
    /** @type {Map<string, number>} */
    const seen = new Map()
    for (const check of checks) {
      const count = (seen.get(check.label) ?? 0) + 1
      seen.set(check.label, count)
      check.label = CommandExamples.#withCount(check.label, count)
    }
    return checks
  }

  /**
   * @param {string} label
   * @param {number} count
   * @returns {string}
   */
  static #withCount(label, count) {
    return count === 1 ? label : `${label} (${count})`
  }

  /**
   * @param {string} line
   * @returns {boolean}
   */
  static #isCommandLine(line) {
    return line !== '' && !line.startsWith(CommandExamples.commentMark)
  }

  /**
   * @param {string} line
   * @returns {Command}
   */
  static #command(line) {
    const words = CommandExamples.#words(line)
    const settings = CommandExamples.#leadingSettings(words)
    const [program = '', ...rest] = words.slice(settings.length)
    return { text: line.replace(/\s+/g, ' '), program, arguments: rest, environment: Object.fromEntries(settings) }
  }

  /**
   * @param {string} line
   * @returns {string[]}
   */
  static #words(line) {
    return [...line.matchAll(CommandExamples.word)].map(match => match[1] ?? match[2] ?? match[3])
  }

  /**
   * @param {string[]} words
   * @returns {[string, string][]}
   */
  static #leadingSettings(words) {
    /** @type {[string, string][]} */
    const settings = []
    for (const word of words) {
      const match = word.match(CommandExamples.environmentWord)
      if (!match) break
      settings.push([match[1], match[2]])
    }
    return settings
  }

  /**
   * @param {Command} command
   * @returns {EngineCall}
   */
  static #engineCall(command) {
    if (command.program !== CommandExamples.launcher) return { engines: [], rest: command.arguments }
    return CommandExamples.#launcherCall(command.arguments)
  }

  /**
   * @param {string[]} words
   * @returns {EngineCall}
   */
  static #launcherCall(words) {
    /** @type {string[]} */
    const engines = []
    let index = 0
    while (index < words.length && CommandExamples.#isLauncherWord(words[index])) {
      engines.push(...CommandExamples.#engineOf(words[index]))
      index += CommandExamples.#launcherWordLength(words[index])
    }
    return { engines, rest: words.slice(index) }
  }

  /**
   * @param {string} word
   * @returns {boolean}
   */
  static #isLauncherWord(word) {
    return CommandExamples.engineFlags.has(word) || CommandExamples.versionFlags.has(word) || CommandExamples.launcherFlags.has(word)
  }

  /**
   * @param {string} word
   * @returns {string[]}
   */
  static #engineOf(word) {
    const engine = CommandExamples.engineFlags.get(word)
    return engine ? [engine] : []
  }

  /**
   * @param {string} word
   * @returns {number}
   */
  static #launcherWordLength(word) {
    return CommandExamples.versionFlags.has(word) ? 2 : 1
  }

  /**
   * @param {Command} command
   * @param {EngineCall} call
   * @returns {string | undefined}
   */
  static #skipReason(command, call) {
    const rules = [
      { reason: CommandExamples.reasons.otherProgram, applies: !CommandExamples.products.has(command.program) },
      { reason: CommandExamples.reasons.placeholder, applies: CommandExamples.placeholder.test(command.text) },
      { reason: CommandExamples.reasons.pipeline, applies: command.arguments.includes(CommandExamples.pipe) },
      { reason: CommandExamples.reasons.storageEngine, applies: call.engines.includes(CommandExamples.storageEngine) },
      { reason: CommandExamples.reasons.sharedCache, applies: CommandExamples.#clearsCache(call.rest) },
      { reason: CommandExamples.reasons.native, applies: CommandExamples.#buildsNative(call.rest) },
    ]
    return rules.find(rule => rule.applies)?.reason
  }

  /**
   * @param {string[]} rest
   * @returns {boolean}
   */
  static #clearsCache(rest) {
    return rest[0] === CommandExamples.cacheCommand && rest[1] === CommandExamples.cacheClean
  }

  /**
   * @param {string[]} rest
   * @returns {boolean}
   */
  static #buildsNative(rest) {
    if (rest[0] === CommandExamples.initCommand) return false
    return rest.some(CommandExamples.#isNativeFlag) || CommandExamples.#targets(rest).some(CommandExamples.#isNativeTarget)
  }

  /**
   * @param {string} word
   * @returns {boolean}
   */
  static #isNativeFlag(word) {
    return CommandExamples.nativeFlags.has(word.split('=')[0])
  }

  /**
   * @param {string} target
   * @returns {boolean}
   */
  static #isNativeTarget(target) {
    return target !== CommandExamples.webTarget
  }

  /**
   * @param {string[]} rest
   * @returns {string[]}
   */
  static #targets(rest) {
    const values = rest.flatMap((word, index) => CommandExamples.#targetValue(word, rest[index + 1]))
    return values.flatMap(value => value.split(','))
  }

  /**
   * @param {string} word
   * @param {string | undefined} next
   * @returns {string[]}
   */
  static #targetValue(word, next) {
    const [flag, inline] = word.split('=')
    if (!CommandExamples.targetFlags.has(flag)) return []
    return [inline ?? next ?? '']
  }

  /**
   * @param {string | undefined} reason
   * @param {string[]} rest
   * @returns {NativeSkip}
   */
  static #nativeSkip(reason, rest) {
    if (reason !== CommandExamples.reasons.native) return {}
    const entry = NativeCoverage.of(rest)
    return { reason: `${reason}; ${NativeCoverage.describe(entry)}`, coverage: entry.coverage, steps: entry.steps }
  }

  /**
   * @param {Command} command
   * @param {EngineCall} call
   * @param {string | undefined} reason
   * @param {NativeSkip} native
   * @returns {CommandPlan}
   */
  static #planFor(command, call, reason, native) {
    if (reason) return { kind: 'skip', reason, ...native }
    const kind = CommandExamples.#kind(call.rest[0])
    const launcherWords = command.arguments.slice(0, command.arguments.length - call.rest.length)
    return {
      kind,
      product: command.program,
      engines: call.engines,
      arguments: [...launcherWords, ...CommandExamples.#rewritten(kind, call.rest)],
      environment: command.environment,
      needsBundle: call.rest[0] === CommandExamples.bundleFirstCommand,
    }
  }

  /**
   * @param {string | undefined} subcommand
   * @returns {'once'|'server'|'init'}
   */
  static #kind(subcommand) {
    if (subcommand === CommandExamples.initCommand) return 'init'
    return CommandExamples.serverCommands.has(subcommand ?? '') ? 'server' : 'once'
  }

  /**
   * @param {'once'|'server'|'init'} kind
   * @param {string[]} rest
   * @returns {string[]}
   */
  static #rewritten(kind, rest) {
    if (kind === 'init') return CommandExamples.#withoutInstalls(rest)
    return kind === 'server' ? CommandExamples.#withLocalPort(rest) : rest
  }

  /**
   * @param {string[]} rest
   * @returns {string[]}
   */
  static #withoutInstalls(rest) {
    return rest.includes(CommandExamples.skipTools) ? rest : [...rest, CommandExamples.skipTools]
  }

  /**
   * @param {string[]} rest
   * @returns {string[]}
   */
  static #withLocalPort(rest) {
    const kept = rest.filter((word, index) => !CommandExamples.#isPortWord(word, rest[index - 1]))
    return [...kept, CommandExamples.portFlag, CommandExamples.localPort]
  }

  /**
   * @param {string} word
   * @param {string | undefined} previous
   * @returns {boolean}
   */
  static #isPortWord(word, previous) {
    return word === CommandExamples.portFlag || word.startsWith(CommandExamples.portPrefix) || previous === CommandExamples.portFlag
  }
}
