import { describe, expect, test } from 'bun:test'
import { SnippetStartLimit } from '../scripts/snippet-start-limit.mjs'
import { SocketProbe } from '../scripts/socket-probe.mjs'
import { FakeSocket } from './helpers/fake-socket.js'

const startLimit = SnippetStartLimit.parse('1')

describe('the WebSocket probe reads the first message', () => {
  test('a client that reports the close inside close() still returns the first message', async () => {
    FakeSocket.serverClose = null
    const first = await SocketProbe.firstMessage('ws://127.0.0.1/chat', startLimit, /** @type {any} */ (FakeSocket))
    expect(first).toBe('{"text":"Welcome to the room"}')
  })

  test('a socket that closes before its first message reports the code, the stage and the reason', async () => {
    FakeSocket.serverClose = { code: 1011, reason: 'The socket handler stopped.' }
    const first = SocketProbe.firstMessage('ws://127.0.0.1/chat', startLimit, /** @type {any} */ (FakeSocket))
    await expect(first).rejects.toThrow(
      'The socket closed with 1011 after it opened and before its first message: The socket handler stopped.',
    )
  })

  test('a silent socket fails at the start limit, and the message names the limit', async () => {
    FakeSocket.serverClose = null
    FakeSocket.silent = true
    const first = SocketProbe.firstMessage('ws://127.0.0.1/chat', startLimit, /** @type {any} */ (FakeSocket))
    await expect(first).rejects.toThrow('The socket opened but sent no message within 1000 ms')
    FakeSocket.silent = false
  })
})
