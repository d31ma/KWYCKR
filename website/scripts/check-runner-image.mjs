#!/usr/bin/env bun
import { readFileSync } from 'node:fs'

class CheckRunnerImage {
  static OPTIONS = ['--example', '--host-url', '--website-url']
  static PAAS_HOST = 'api.tachyon.develop.localhost'
  static STRANGER_HOST = 'stranger.example'
  static CLIENT_ADDRESS = '203.0.113.7'
  static PATH_PARAMETER = /\{[^}]+\}/g
  static PARAMETER_VALUE = '1'
  static GET = 'GET'
  static OK_OUTCOME = 'ok'
  static OK_STATUS = 200
  static REFUSED_STATUS = 403
  static JSON_HEADERS = { 'content-type': 'application/json' }

  static async main() {
    const passed = await CheckRunnerImage.run(process.argv)
    process.exit(Number(!passed))
  }

  /**
   * @param {string[]} argumentsList
   * @returns {Promise<boolean>}
   */
  static async run(argumentsList) {
    const options = CheckRunnerImage.options(argumentsList)
    const example = JSON.parse(readFileSync(options.example, 'utf8'))
    const request = CheckRunnerImage.runRequest(CheckRunnerImage.firstRoute(example.routes))
    const results = [
      await CheckRunnerImage.hostHealth(options.hostUrl),
      await CheckRunnerImage.hostRun(options.hostUrl, example.runId, request),
      await CheckRunnerImage.websitePage(options.websiteUrl),
      await CheckRunnerImage.websiteRun(options.websiteUrl, example.runId, request),
      await CheckRunnerImage.strangerRefusal(options.websiteUrl, example.runId, request),
    ]
    return CheckRunnerImage.report(results)
  }

  /**
   * @param {string} hostUrl
   * @returns {Promise<CheckResult>}
   */
  static async hostHealth(hostUrl) {
    const answer = await fetch(`${hostUrl}/health`)
    return { name: 'snippet host health', passed: answer.status === CheckRunnerImage.OK_STATUS, detail: `http ${answer.status} ${await answer.text()}` }
  }

  /**
   * @param {string} hostUrl
   * @param {string} runId
   * @param {RunRequest} request
   * @returns {Promise<CheckResult>}
   */
  static async hostRun(hostUrl, runId, request) {
    const headers = { ...CheckRunnerImage.JSON_HEADERS, 'x-snippet-client': CheckRunnerImage.CLIENT_ADDRESS }
    const answer = await fetch(`${hostUrl}/runs/${runId}`, { method: 'POST', headers, body: JSON.stringify(request) })
    return await CheckRunnerImage.runResult('example run through the snippet host', answer, request)
  }

  /**
   * @param {string} websiteUrl
   * @returns {Promise<CheckResult>}
   */
  static async websitePage(websiteUrl) {
    const answer = await fetch(`${websiteUrl}/`)
    return { name: 'website page', passed: answer.status === CheckRunnerImage.OK_STATUS, detail: `GET / http ${answer.status} ${answer.headers.get('content-type')}` }
  }

  /**
   * @param {string} websiteUrl
   * @param {string} runId
   * @param {RunRequest} request
   * @returns {Promise<CheckResult>}
   */
  static async websiteRun(websiteUrl, runId, request) {
    const answer = await CheckRunnerImage.websitePost(websiteUrl, runId, request, CheckRunnerImage.PAAS_HOST)
    return await CheckRunnerImage.runResult(`example run through the website with Host ${CheckRunnerImage.PAAS_HOST}`, answer, request)
  }

  /**
   * @param {string} websiteUrl
   * @param {string} runId
   * @param {RunRequest} request
   * @returns {Promise<CheckResult>}
   */
  static async strangerRefusal(websiteUrl, runId, request) {
    const answer = await CheckRunnerImage.websitePost(websiteUrl, runId, request, CheckRunnerImage.STRANGER_HOST)
    await answer.arrayBuffer()
    const passed = answer.status === CheckRunnerImage.REFUSED_STATUS
    return { name: 'refusal of an unknown host name', passed, detail: `Host ${CheckRunnerImage.STRANGER_HOST}: http ${answer.status}, expected ${CheckRunnerImage.REFUSED_STATUS}` }
  }

  /**
   * @param {string} websiteUrl
   * @param {string} runId
   * @param {RunRequest} request
   * @param {string} host
   * @returns {Promise<Response>}
   */
  static async websitePost(websiteUrl, runId, request, host) {
    const headers = { ...CheckRunnerImage.JSON_HEADERS, host }
    return await fetch(`${websiteUrl}/api/snippets/${runId}/runs`, { method: 'POST', headers, body: JSON.stringify(request) })
  }

  /**
   * @param {string} name
   * @param {Response} answer
   * @param {RunRequest} request
   * @returns {Promise<CheckResult>}
   */
  static async runResult(name, answer, request) {
    const result = await answer.json().catch(() => ({}))
    const passed = [answer.status === CheckRunnerImage.OK_STATUS, result.outcome === CheckRunnerImage.OK_OUTCOME].every(Boolean)
    return { name, passed, detail: `${request.method} ${request.path}: http ${answer.status}, outcome ${result.outcome}, answer ${result.response?.status}` }
  }

  /**
   * @param {RunRequest[]} routes
   * @returns {RunRequest}
   */
  static firstRoute(routes) {
    return routes.find(route => route.method === CheckRunnerImage.GET) ?? routes[0]
  }

  /**
   * @param {RunRequest} route
   * @returns {RunRequest}
   */
  static runRequest(route) {
    return { method: route.method, path: route.path.replace(CheckRunnerImage.PATH_PARAMETER, CheckRunnerImage.PARAMETER_VALUE) }
  }

  /**
   * @param {CheckResult[]} results
   * @returns {boolean}
   */
  static report(results) {
    for (const result of results) console.log(CheckRunnerImage.line(result))
    const passed = results.every(result => result.passed)
    console.log(CheckRunnerImage.summary(passed))
    return passed
  }

  /**
   * @param {CheckResult} result
   * @returns {string}
   */
  static line(result) {
    const mark = result.passed ? 'pass' : 'FAIL'
    return `${mark} ${result.name}: ${result.detail}`
  }

  /**
   * @param {boolean} passed
   * @returns {string}
   */
  static summary(passed) {
    const word = passed ? 'passed' : 'FAILED'
    return `=== image check ${word}`
  }

  /**
   * @param {string[]} argumentsList
   * @returns {{ example: string, hostUrl: string, websiteUrl: string }}
   */
  static options(argumentsList) {
    const [example, hostUrl, websiteUrl] = CheckRunnerImage.OPTIONS.map(name => CheckRunnerImage.value(argumentsList, name))
    return { example, hostUrl, websiteUrl }
  }

  /**
   * @param {string[]} argumentsList
   * @param {string} name
   * @returns {string}
   */
  static value(argumentsList, name) {
    const index = argumentsList.indexOf(name)
    const value = index === -1 ? undefined : argumentsList[index + 1]
    if (value === undefined) throw new Error(`check-runner-image needs ${CheckRunnerImage.OPTIONS.map(option => `${option} <value>`).join(' ')}`)
    return value
  }
}

/** @typedef {{ method: string, path: string }} RunRequest */
/** @typedef {{ name: string, passed: boolean, detail: string }} CheckResult */

CheckRunnerImage.main()
