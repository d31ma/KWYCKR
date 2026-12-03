import { spawn } from 'node:child_process'
import { ProductBinaries } from './product-binaries.mjs'
import { SiteArtifacts } from './site-artifacts.mjs'

class SiteCommand {
    /** @type {'debug'|'release'} */
    static profile = 'release'
    static preview = 'preview'

    static async run() {
        const [command, ...arguments_] = process.argv.slice(2)
        if (!['bundle', 'preview'].includes(command)) {
            throw new Error('Usage: run-site.mjs <bundle|preview> [options]')
        }
        const output = arguments_.some((value) => value === '--out-dir' || value.startsWith('--out-dir='))
            ? []
            : ['--out-dir', SiteArtifacts.web()]
        const launch = SiteCommand.#launch(command, [...output, ...arguments_])
        const child = spawn(launch.binary, launch.arguments, {
            stdio: 'inherit',
            env: launch.environment
        })
        for (const signal of ['SIGINT', 'SIGTERM']) {
            process.on(signal, () => child.kill(signal))
        }
        child.once('error', (error) => { throw error })
        child.once('exit', (code) => process.exit(code ?? 1))
    }

    /** @param {string} command @param {string[]} rest @returns {{binary: string, arguments: string[], environment: NodeJS.ProcessEnv}} */
    static #launch(command, rest) {
        if (command === SiteCommand.preview) return SiteCommand.#wholeApp(command, rest)
        return { binary: ProductBinaries.kwyckr(SiteCommand.profile), arguments: [command, ...rest], environment: process.env }
    }

    /** @param {string} command @param {string[]} rest @returns {{binary: string, arguments: string[], environment: NodeJS.ProcessEnv}} */
    static #wholeApp(command, rest) {
        const app = ProductBinaries.wholeApp(SiteCommand.profile)
        const [first, ...others] = rest
        return { binary: app.binary, arguments: ProductBinaries.wholeAppArguments(command, first, others), environment: app.environment }
    }
}

await SiteCommand.run()
