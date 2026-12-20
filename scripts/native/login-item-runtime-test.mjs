import assert from 'node:assert/strict'
import { readFileSync } from 'node:fs'
import { runInNewContext } from 'node:vm'

class LoginItemRuntimeCheck {
  static source = readFileSync(new URL('../../crates/kwyckr/src/template/tac-native.js', import.meta.url), 'utf8')

  static async run() {
    await LoginItemRuntimeCheck.answersPages()
    LoginItemRuntimeCheck.answersCompiledServices()
    console.log('PASS login item runtime')
  }

  static context(values) {
    const context = { TacWebApis: { randomUuid: () => globalThis.crypto.randomUUID() }, ...values }
    runInNewContext(`${LoginItemRuntimeCheck.source}\nglobalThis.native = TacNativeCapabilities;`, context)
    return context
  }

  static async answersPages() {
    const calls = []
    const context = LoginItemRuntimeCheck.context({})
    const item = context.native.loginItem()
    assert.equal(await item.register(), 'unsupported')
    context.__nativeLoginItemEnabled = true
    context.__tachyonNativeGrants = ['filePicker']
    assert.equal(await item.register(), 'denied')
    context.__tachyonNativeGrants = ['loginItem']
    context.__tachyonNativeHostCall = async (name) => { calls.push(name); return '{"status":"requiresApproval"}' }
    assert.equal(await item.register(), 'requiresApproval')
    assert.equal(await item.status(), 'requiresApproval')
    assert.equal(await item.unregister(), 'requiresApproval')
    assert.deepEqual(calls, ['loginItem.register', 'loginItem.status', 'loginItem.unregister'])
    context.__tachyonNativeHostCall = async () => '{"status":"surprise"}'
    assert.equal(await item.status(), 'unavailable')
    context.__tachyonNativeHostCall = async () => { throw new Error('private path') }
    assert.equal(await item.status(), 'unavailable')
    const stopped = new AbortController()
    stopped.abort()
    assert.equal(await context.native.loginItem(stopped.signal).register(), 'disposed')
  }

  static answersCompiledServices() {
    const sent = []
    class XMLHttpRequest {
      open(method, url) { sent.push(`${method} ${url}`) }
      setRequestHeader() {}
      send() { Object.assign(this, { status: 200, responseText: '{"status":"enabled"}' }) }
    }
    const context = LoginItemRuntimeCheck.context({ XMLHttpRequest })
    const status = (capability) => JSON.parse(context.native.now('csharp', capability, '{"owner":"one"}')).status
    assert.equal(status('loginItem.register'), 'unsupported')
    context.__nativeLoginItemEnabled = true
    assert.equal(status('loginItem.register'), 'denied')
    context.__tachyonNativeGrants = ['loginItem']
    assert.equal(status('loginItem.register'), 'enabled')
    assert.equal(status('loginItem.launch'), 'invalid')
    assert.deepEqual(sent, ['POST /__tachyon/capability/loginItem.register'])
  }
}

await LoginItemRuntimeCheck.run()
