// Minimal CDP client shared by verification scripts.
// The app must be running with --remote-debugging-port=9222.

export async function connectCdp(port = 9222) {
  const list = await (await fetch(`http://127.0.0.1:${port}/json/list`)).json()
  const pages = list.filter((item) => item.type === 'page')
  const appPages = pages.filter((item) => !item.url.includes('whiteboard.html'))
  const page =
    appPages.find((item) => item.url.includes(process.env.CDP_TARGET || 'localhost:1420')) ||
    appPages[0] ||
    pages[0]
  if (!page) throw new Error(`no CDP page target on ${port}`)
  const ws = new WebSocket(page.webSocketDebuggerUrl)
  await new Promise((resolve, reject) => {
    ws.addEventListener('open', resolve, { once: true })
    ws.addEventListener('error', reject, { once: true })
  })
  let nextId = 0
  const pending = new Map()
  ws.addEventListener('message', (event) => {
    const message = JSON.parse(String(event.data))
    const entry = pending.get(message.id)
    if (!entry) return
    pending.delete(message.id)
    entry(message)
  })
  function send(method, params = {}, sessionId) {
    const id = ++nextId
    const payload = { id, method, params }
    if (sessionId) payload.sessionId = sessionId
    ws.send(JSON.stringify(payload))
    return new Promise((resolve, reject) => {
      pending.set(id, (message) => {
        if (message.error) reject(new Error(JSON.stringify(message.error)))
        else resolve(message.result)
      })
    })
  }
  async function evaluate(expression, sessionId) {
    const result = await send('Runtime.evaluate', {
      expression,
      awaitPromise: true,
      returnByValue: true,
    }, sessionId)
    if (result.exceptionDetails) throw new Error(`page error: ${JSON.stringify(result.exceptionDetails)}`)
    return result.result?.value
  }
  return { send, evaluate, close: () => ws.close() }
}

export const sleep = (ms) => new Promise((resolve) => setTimeout(resolve, ms))

export async function invoke(evaluate, command, args = {}) {
  return evaluate(`window.__TAURI_INTERNALS__.invoke(${JSON.stringify(command)}, ${JSON.stringify(args)})`)
}
