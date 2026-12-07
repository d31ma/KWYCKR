import { existsSync, mkdirSync, writeFileSync } from 'node:fs'
import { dirname } from 'node:path'
import { MachineConfig } from '../machine-config.mjs'
import { ProductBinaries } from '../product-binaries.mjs'

class KyckrInstall {
  static configFormat = 1

  static main() {
    const backend = ProductBinaries.installKyckr()
    KyckrInstall.#record(MachineConfig.file(), backend)
    console.log(`kyckr ${ProductBinaries.backendRevision} is ${backend}; ${MachineConfig.shownFile} names it in "engines"."kyckr"`)
  }

  /** @param {string} file @param {string} backend */
  static #record(file, backend) {
    if (existsSync(file)) return KyckrInstall.#checkRecorded(file, backend)
    mkdirSync(dirname(file), { recursive: true })
    writeFileSync(file, `${JSON.stringify({ format: KyckrInstall.configFormat, engines: { kyckr: backend } }, null, 2)}\n`)
  }

  /** @param {string} file @param {string} backend */
  static #checkRecorded(file, backend) {
    if (MachineConfig.engine('kyckr') === backend) return
    throw new Error(`${file} already exists and does not name ${backend} in "engines"."kyckr". This script writes only a new file; change that file yourself.`)
  }
}

KyckrInstall.main()
