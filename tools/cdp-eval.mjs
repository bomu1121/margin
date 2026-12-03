// Evaluates an expression in the running dev webview via CDP.
// usage: node tools/cdp-eval.mjs "<expression>"
const expression = process.argv[2]
if (!expression) {
  console.error('usage: node tools/cdp-eval.mjs "<expression>"')
  process.exit(2)
}
const port = process.env.CDP_PORT || '9222'
const list = await (await fetch(`http://127.0.0.1:${port}/json/list`)).json()
const pages = list.filter((item) => item.type === 'page')
const appPages = pages.filter((item) => !item.url.includes('whiteboard.html'))
const page =
  appPages.find((item) => !process.env.CDP_TARGET || item.url.includes(process.env.CDP_TARGET)) ||
  appPages[0] ||
  pages[0]
if (!page) throw new Error('no CDP page target')
const ws = new WebSocket(page.webSocketDebuggerUrl)
await new Promise((resolve, reject) => {
  ws.addEventListener('open', resolve, { once: true })
  ws.addEventListener('error', reject, { once: true })
})
let id = 0
const pending = new Map()
ws.addEventListener('message', (event) => {
  const message = JSON.parse(String(event.data))
  if (!message.id) return
  const entry = pending.get(message.id)
  if (!entry) return
  pending.delete(message.id)
  entry(message)
})
function send(method, params = {}) {
  const callId = ++id
  ws.send(JSON.stringify({ id: callId, method, params }))
  return new Promise((resolve, reject) => {
    pending.set(callId, (message) => {
      if (message.error) reject(new Error(JSON.stringify(message.error)))
      else resolve(message.result)
    })
  })
}
const result = await send('Runtime.evaluate', {
  expression,
  awaitPromise: true,
  returnByValue: true,
})
console.log(JSON.stringify(result.result?.value ?? result, null, 2))
ws.close()
