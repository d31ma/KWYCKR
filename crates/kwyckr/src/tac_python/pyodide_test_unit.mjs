#!/usr/bin/env node
import { spawnSync } from 'node:child_process'
import { readFileSync, writeFileSync } from 'node:fs'
import path from 'node:path'
import { pathToFileURL } from 'node:url'

class PyodideTestUnit {
  static suspensionFlag = '--experimental-wasm-jspi'

  static refusedOption = 9

  static main() {
    if ('Suspending' in WebAssembly) return PyodideTestUnit.run()
    if (process.execArgv.includes(PyodideTestUnit.suspensionFlag)) throw new Error(PyodideTestUnit.unsupported())
    return PyodideTestUnit.restart()
  }

  static restart() {
    const options = [PyodideTestUnit.suspensionFlag, ...process.argv.slice(1)]
    const result = spawnSync(process.execPath, options, { stdio: 'inherit' })
    process.exitCode = result.status ?? 1
    if (process.exitCode === PyodideTestUnit.refusedOption) console.error(PyodideTestUnit.unsupported())
  }

  static unsupported() {
    return `Node ${process.version} cannot run Pyodide here, because it has no WebAssembly.Suspending. Node 24 and Node 26 have it.`
  }

  static async run() {
    const core = path.join(process.env.KWYCKR_TEST_PYTHON_CORE, path.sep)
    const loader = await import(pathToFileURL(path.join(core, 'pyodide.mjs')).href)
    const runtime = await loader.loadPyodide({
      indexURL: core,
      lockFileURL: path.join(core, 'pyodide-lock.json'),
      stdLibURL: path.join(core, 'python_stdlib.zip'),
      stdout: (line) => process.stdout.write(`${line}\n`),
      stderr: (line) => process.stderr.write(`${line}\n`),
    })
    await runtime.runPythonAsync(readFileSync(process.argv[2], 'utf8'))
    PyodideTestUnit.receipt(runtime)
  }

  static receipt(runtime) {
    const platform = runtime.runPython('import sys\nsys.platform')
    const receipt = { platform, pyodide: runtime.version }
    writeFileSync(process.env.KWYCKR_TEST_PYTHON_UNIT_RECEIPT, JSON.stringify(receipt))
  }
}

await PyodideTestUnit.main()
