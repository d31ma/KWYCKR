import { afterAll, describe, expect, test } from 'bun:test'
import { mkdtempSync, rmSync, writeFileSync } from 'node:fs'
import { tmpdir } from 'node:os'
import path from 'node:path'
import { NativeCoverage } from '../scripts/native-coverage.mjs'

class StandInScripts {
  static folder = mkdtempSync(path.join(tmpdir(), 'native-coverage-'))

  /** @param {string} name @param {string} text @returns {string} */
  static write(name, text) {
    const file = path.join(StandInScripts.folder, name)
    writeFileSync(file, text)
    return file
  }
}

afterAll(() => rmSync(StandInScripts.folder, { recursive: true, force: true }))

describe('native-coverage.json says which release-extras step runs each native doc line', () => {
  test('a listed form gives its coverage and steps', () => {
    expect(NativeCoverage.of(['bundle', '--native', '--target', 'macos'])).toMatchObject({ coverage: 'covered', steps: ['macos/companion'] })
  })

  test('the --flag=value spelling finds the same form', () => {
    expect(NativeCoverage.of(['bundle', '--target=android', '--release'])).toEqual(NativeCoverage.of(['bundle', '--target', 'android', '--release']))
  })

  test('a form that is not listed gets no coverage and says why', () => {
    expect(NativeCoverage.of(['bundle', '--target', 'tvos'])).toEqual({
      arguments: 'bundle --target tvos', coverage: 'none', steps: [], note: NativeCoverage.unknownNote,
    })
  })

  test('signed builds count as not covered until signing is set up', () => {
    expect(NativeCoverage.of(['bundle', '--target', 'ios', '--device']).coverage).toBe('none')
    expect(NativeCoverage.of(['bundle', '--target', 'ios', '--release']).coverage).toBe('none')
    expect(NativeCoverage.of(['bundle', '--target', 'macos', '--arch', 'universal']).coverage).toBe('none')
  })

  test('each coverage has its own words in the report', () => {
    expect(NativeCoverage.describe({ arguments: 'a', coverage: 'covered', steps: ['macos/companion'], note: '' })).toBe('covered by release-extras macos/companion')
    expect(NativeCoverage.describe({ arguments: 'a', coverage: 'close', steps: ['linux/linux-native'], note: '--release' })).toBe('close form in release-extras linux/linux-native (--release)')
    expect(NativeCoverage.describe({ arguments: 'a', coverage: 'none', steps: [], note: '' })).toBe('no gate runs it')
    expect(NativeCoverage.labels).toEqual({ covered: 'native covered', close: 'native close form', none: 'native not covered' })
  })

  test('every listed coverage is covered, close or none, and only covered and close name steps', () => {
    expect(NativeCoverage.entries().every(entry => Object.hasOwn(NativeCoverage.labels, entry.coverage))).toBe(true)
    expect(NativeCoverage.entries().filter(entry => entry.coverage === 'none').flatMap(entry => entry.steps)).toEqual([])
    expect(NativeCoverage.entries().filter(entry => entry.coverage !== 'none').every(entry => entry.steps.length > 0)).toBe(true)
  })
})

describe('the gate warns about a named step that release-extras does not contain', () => {
  test('a script that names every step gives no warning', () => {
    const file = StandInScripts.write('all.zsh', NativeCoverage.steps().map(step => `xstep ${step.split('/')[1]} true`).join('\n'))
    expect(NativeCoverage.warnings(file)).toEqual([])
  })

  test('a missing step gives one warning that names it and the script', () => {
    const [missing, ...named] = NativeCoverage.steps()
    const file = StandInScripts.write('one-missing.zsh', named.map(step => `xstep ${step.split('/')[1]} true`).join('\n'))
    const warnings = NativeCoverage.warnings(file)
    expect(warnings).toHaveLength(1)
    expect(warnings[0]).toStartWith('WARNING')
    expect(warnings[0]).toContain(missing)
    expect(warnings[0]).toContain(file)
  })

  test('a step that the script builds in a loop counts as named', () => {
    const file = StandInScripts.write('loop.zsh', 'for gate in dev-loop page-services; do\n  xstep ios-$gate node x\ndone\n')
    const warned = NativeCoverage.warnings(file).join('\n')
    expect(warned).not.toContain('ios/ios-page-services')
    expect(warned).toContain('macos/companion')
  })

  test('a step name inside a longer name does not count', () => {
    const file = StandInScripts.write('longer.zsh', 'xstep page-services-macos true\n')
    expect(NativeCoverage.warnings(file).join('\n')).toContain('ios/ios-page-services')
  })

  test('without a readable script there is no warning', () => {
    expect(NativeCoverage.warnings(path.join(StandInScripts.folder, 'missing.zsh'))).toEqual([])
  })
})
