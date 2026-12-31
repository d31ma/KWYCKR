#!/usr/bin/env node

import { ProductBinaries } from './product-binaries.mjs'
import assert from 'node:assert/strict'
import { spawn } from 'node:child_process'
import { once } from 'node:events'
import {
  cpSync,
  mkdtempSync,
  readFileSync,
  rmSync,
  writeFileSync,
} from 'node:fs'
import { tmpdir } from 'node:os'
import path from 'node:path'
import { createInterface } from 'node:readline'
import { fileURLToPath } from 'node:url'
import { chromium } from 'playwright'

class HotUpdateTest {
  static slowDiskMilliseconds = 600_000
  static repository = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..')
  static binary = ProductBinaries.kwyckr('debug')
  static fixture = path.join(HotUpdateTest.repository, 'scripts/fixtures/hot-update-browser')
  static brokenTemplate = `<section aria-label="Hot counter">
  <button on:click="hotCounter.increment()">Increase</button>
  <output>{hotCounter.count} {hotCounter.version}</output>
  <logic :else>broken</logic>
</section>
`
}

function projectPaths(project) {
  const component = path.join(project, 'client/components/hot-counter')
  return {
    templatePath: path.join(component, 'view.html'),
    modulePath: path.join(project, 'client/services/HotCounterService.js'),
    stylePath: path.join(component, 'view.css'),
  }
}

async function waitForAddress(server) {
  const lines = createInterface({ input: server.stdout })
  return await Promise.race([
    (async () => {
      for await (const line of lines) {
        const match = line.match(/http:\/\/127\.0\.0\.1:\d+\//)
        if (match) return match[0]
      }
      throw new Error('Development server exited before reporting readiness.')
    })(),
    new Promise((_, reject) => {
      const timer = setTimeout(
        () => reject(new Error('Development server readiness timed out.')),
        HotUpdateTest.slowDiskMilliseconds,
      )
      timer.unref()
    }),
  ])
}

async function checkHotUpdates(page, address, paths, originalTemplate) {
  const { templatePath, modulePath, stylePath } = paths
  const errors = []
  page.on('console', (message) => {
    if (message.type() === 'error') errors.push(message.text())
  })
  page.on('pageerror', (error) => errors.push(String(error)))

  await page.goto(address, { waitUntil: 'load' })
  await page.locator('tachyon-component[data-tachyon-active="true"]').waitFor()
  await page.getByRole('button', { name: 'Increase', exact: true }).click()
  await page.waitForFunction(() => document.querySelector('#count')?.textContent === '2')
  await page.getByText('More', { exact: true }).click()
  await page.locator('#draft').fill('developer draft')

  writeFileSync(stylePath, 'button { color: rgb(29, 78, 216); }\n')
  await page.waitForFunction(() =>
    document.documentElement.dataset.tachyonHot === 'css'
      && getComputedStyle(document.querySelector('#increment')).color === 'rgb(29, 78, 216)',
  )
  assert.equal(await page.textContent('#count'), '2', 'CSS HMR must retain component state')

  const nextModule = readFileSync(modulePath, 'utf8').replace(
    "version = 'one'",
    "version = 'two'",
  )
  writeFileSync(modulePath, nextModule)
  await page.waitForFunction(() => {
    const root = document.querySelector('tachyon-component[data-tachyon-component="hot-counter"]')
    return document.documentElement.dataset.tachyonHot === 'island'
      && root?.dataset.moduleVersion === 'two'
      && document.querySelector('#module-version')?.textContent === 'two'
  })
  assert.equal(await page.textContent('#count'), '2', 'service HMR must restore declared hot state')
  assert.equal(await page.locator('#details').evaluate((node) => node.open), true)
  assert.equal(await page.locator('#draft').inputValue(), 'developer draft')
  assert.equal(await page.evaluate(() => document.activeElement?.id), 'draft')
  assert.equal(await page.evaluate(() => sessionStorage.getItem('tachyon-hot-disposed')), 'true')
  assert.equal(await page.evaluate(() => sessionStorage.getItem('tachyon-hot-aborted')), 'true')

  writeFileSync(templatePath, HotUpdateTest.brokenTemplate)
  await page.locator('#tachyon-hot-diagnostics').waitFor()
  assert.equal(await page.textContent('#count'), '2', 'failed builds must retain last-good DOM')
  assert.match(await page.textContent('#tachyon-hot-diagnostics'), /KW1302/)
  assert.equal(await page.getAttribute('#tachyon-hot-diagnostics', 'aria-modal'), 'true')
  assert.equal(await page.evaluate(() => document.getElementById('tachyon-hot-diagnostics').contains(document.activeElement)), true)

  writeFileSync(templatePath, originalTemplate)
  await page.waitForFunction(() =>
    !document.querySelector('#tachyon-hot-diagnostics')
      && document.querySelector('#count')?.textContent === '1',
  )
  assert.deepEqual(errors, [], `browser errors: ${errors.join(' | ')}`)
}

async function checkPlaceWithoutTheList(page, paths, originalTemplate) {
  await page.route('**/.tachyon/diagnostics', (route) => route.fulfill({ body: 'not a list' }))
  writeFileSync(paths.templatePath, HotUpdateTest.brokenTemplate)
  await page.locator('#tachyon-hot-diagnostics').waitFor()
  assert.match(
    await page.textContent('#tachyon-hot-diagnostics'),
    /at client\/components\/hot-counter\/view\.html:4:\d+/,
    'the box must name the line and the column when the page cannot read the list',
  )
  writeFileSync(paths.templatePath, originalTemplate)
  await page.locator('#tachyon-hot-diagnostics').waitFor({ state: 'detached' })
  await page.unroute('**/.tachyon/diagnostics')
}

async function stopServer(server) {
  if (server.exitCode !== null) return
  const exited = once(server, 'exit')
  server.kill('SIGTERM')
  await exited
}

async function main() {
  const project = mkdtempSync(path.join(tmpdir(), 'tachyon-hot-update-'))
  cpSync(HotUpdateTest.fixture, project, { recursive: true })

  const paths = projectPaths(project)
  const originalTemplate = readFileSync(paths.templatePath, 'utf8')

  const server = spawn(HotUpdateTest.binary, ['dev', project, '--port', '0'], {
    cwd: HotUpdateTest.repository,
    env: process.env,
    stdio: ['ignore', 'pipe', 'pipe'],
  })
  let browser

  try {
    const address = await waitForAddress(server)

    browser = await chromium.launch({ headless: true, timeout: HotUpdateTest.slowDiskMilliseconds })
    const page = await browser.newPage()
    page.setDefaultTimeout(HotUpdateTest.slowDiskMilliseconds)
    await checkHotUpdates(page, address, paths, originalTemplate)
    await checkPlaceWithoutTheList(page, paths, originalTemplate)
    console.log('PASS: semantic hot-update browser gate')
  } finally {
    if (browser) await browser.close()
    await stopServer(server)
    rmSync(project, { recursive: true, force: true })
  }
}

await main()
