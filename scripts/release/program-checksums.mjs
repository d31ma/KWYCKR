import { createHash } from 'node:crypto';
import { readFileSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { pathToFileURL } from 'node:url';

export class ProgramChecksums {
  static ENDING = '.sha256';
  static HELP = 'usage: program-checksums.mjs <folder>';
  static PROGRAMS = [
    'kwyckr-linux-x64',
    'kwyckr-linux-arm64',
    'kwyckr-macos-x64',
    'kwyckr-macos-arm64',
    'kwyckr-windows-x64.exe',
    'kwyckr-windows-arm64.exe',
  ];

  /**
   * @param {string[]} argv
   * @returns {number}
   */
  static main(argv) {
    try {
      ProgramChecksums.write(ProgramChecksums.#folder(argv));
      return 0;
    } catch (error) {
      process.stderr.write(`${error instanceof Error ? error.message : String(error)}\n`);
      return 1;
    }
  }

  /**
   * @param {string} folder
   * @returns {void}
   */
  static write(folder) {
    const lines = ProgramChecksums.PROGRAMS.map((name) => ProgramChecksums.#line(folder, name));
    lines.forEach((line, index) => writeFileSync(join(folder, `${ProgramChecksums.PROGRAMS[index]}${ProgramChecksums.ENDING}`), line));
  }

  /**
   * @param {string[]} argv
   * @returns {string}
   */
  static #folder([folder]) {
    if (!folder) {
      throw new Error(ProgramChecksums.HELP);
    }
    return folder;
  }

  /**
   * @param {string} folder
   * @param {string} name
   * @returns {string}
   */
  static #line(folder, name) {
    const sum = createHash('sha256').update(readFileSync(join(folder, name))).digest('hex');
    return `${sum}  ${name}\n`;
  }
}

if (import.meta.url === pathToFileURL(process.argv[1] ?? '').href) {
  process.exitCode = ProgramChecksums.main(process.argv.slice(2));
}
