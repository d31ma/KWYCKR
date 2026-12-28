/** @typedef {import('./snippet-start-limit.mjs').SnippetStartLimit} SnippetStartLimit */

export class SocketProbe {
  static normalClosure = 1000

  /**
   * @param {string | URL} url
   * @param {SnippetStartLimit} startLimit
   * @param {typeof WebSocket} [Socket]
   * @returns {Promise<string>}
   */
  static firstMessage(url, startLimit, Socket = WebSocket) {
    return new Promise((resolve, reject) => {
      const socket = new Socket(url)
      const state = { opened: false }
      const timer = setTimeout(() => {
        reject(new Error(SocketProbe.silentProblem(state.opened, startLimit)))
        socket.close()
      }, startLimit.milliseconds())
      socket.onopen = () => { state.opened = true }
      socket.onmessage = ({ data }) => {
        clearTimeout(timer)
        resolve(String(data))
        socket.close(SocketProbe.normalClosure)
      }
      socket.onclose = ({ code, reason }) => {
        clearTimeout(timer)
        reject(new Error(SocketProbe.closedProblem(state.opened, code, reason)))
      }
    })
  }

  /**
   * @param {boolean} opened
   * @param {SnippetStartLimit} startLimit
   * @returns {string}
   */
  static silentProblem(opened, startLimit) {
    if (opened) return `The socket opened but sent no message within ${startLimit.milliseconds()} ms`
    return `The socket did not open within ${startLimit.milliseconds()} ms`
  }

  /**
   * @param {boolean} opened
   * @param {number} code
   * @param {string} reason
   * @returns {string}
   */
  static closedProblem(opened, code, reason) {
    const stage = opened ? 'after it opened' : 'before it opened'
    const because = reason ? `: ${reason}` : ' with no reason'
    return `The socket closed with ${code} ${stage} and before its first message${because}`
  }
}
