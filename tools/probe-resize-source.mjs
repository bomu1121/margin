// Identifies which ResizeObserver keeps re-triggering layout in the shell.
// Development-only diagnostic. Reloads the page once to install the wrapper
// before app code creates observers.
//
// usage: node tools/probe-resize-source.mjs [route] [waitMs]
const port = process.env.CDP_PORT || '9222'
const route = process.argv[2] || '/common'
const waitMs = Number(process.argv[3] || 2500)

const version = await (await fetch(`http://127.0.0.1:${port}/json/version`)).json()
const browser = connect(version.webSocketDebuggerUrl)
const targets = await browser.send('Target.getTargets')
const page = targets.targetInfos.find((item) => item.type === 'page' && item.url.includes('localhost:1420'))
if (!page) throw new Error('main page target not found')
const session = await browser.attach(page.targetId)
await session.send('Page.enable')
await session.send('Runtime.enable')

const install = `
(() => {
  if (window.__roWrapped) return;
  window.__roWrapped = true;
  window.__roStats = [];
  const Native = window.ResizeObserver;
  window.ResizeObserver = class extends Native {
    constructor(callback) {
      const stack = (new Error().stack || '').split('\\n').slice(1, 6).join(' | ');
      const record = { stack, count: 0, targets: {} };
      super((entries, observer) => {
        record.count++;
        for (const entry of entries) {
          const el = entry.target;
          const key = (el.tagName || '?') + (el.id ? '#' + el.id : '') + (el.className && typeof el.className === 'string' ? '.' + el.className.split(/\\s+/).slice(0, 3).join('.') : '');
          record.targets[key] = (record.targets[key] || 0) + 1;
        }
        callback(entries, observer);
      });
      window.__roStats.push(record);
    }
  };
})();
`
await session.send('Page.addScriptToEvaluateOnNewDocument', { source: install })
await session.send('Page.reload', { ignoreCache: false })
await new Promise((resolve) => setTimeout(resolve, 3500))

await session.send('Runtime.evaluate', {
  expression: `location.hash = '#${route}'`,
})
await new Promise((resolve) => setTimeout(resolve, waitMs))

const result = await session.send('Runtime.evaluate', {
  expression: `JSON.stringify(window.__roStats.map((r) => ({ count: r.count, targets: r.targets, stack: r.stack })).sort((a, b) => b.count - a.count))`,
  returnByValue: true,
})
console.log(result.result.value)
browser.close()

function connect(url) {
  const ws = new WebSocket(url)
  let nextId = 0
  const pending = new Map()
  ws.addEventListener('message', (event) => {
    const message = JSON.parse(String(event.data))
    if (!message.id || !pending.has(message.id)) return
    const entry = pending.get(message.id)
    pending.delete(message.id)
    if (message.error) entry.reject(new Error(JSON.stringify(message.error)))
    else entry.resolve(message.result)
  })
  const open = new Promise((resolve, reject) => {
    ws.addEventListener('open', resolve, { once: true })
    ws.addEventListener('error', reject, { once: true })
  })
  const send = async (method, params = {}, sessionId) => {
    await open
    return new Promise((resolve, reject) => {
      const id = ++nextId
      pending.set(id, { resolve, reject })
      ws.send(JSON.stringify({ id, method, params, sessionId }))
    })
  }
  return {
    send,
    async attach(targetId) {
      const { sessionId } = await send('Target.attachToTarget', { targetId, flatten: true })
      return { send: (method, params) => send(method, params, sessionId) }
    },
    close: () => ws.close(),
  }
}
