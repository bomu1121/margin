// Audits scrollbar styling inside plugin iframes through CDP.
// The app and each plugin panel target must already be open.
// usage: node tools/audit-plugin-scrollbars.mjs [--json]
const port = process.env.CDP_PORT || '9222'
const asJson = process.argv.includes('--json')

const list = await (await fetch(`http://127.0.0.1:${port}/json/list`)).json()
const targets = list.filter(
  (item) =>
    (item.type === 'page' || item.type === 'iframe') &&
    /\/[^/]+\.(pane|workbench)\//.test(String(item.url || '')),
)
if (!targets.length) {
  console.error('no plugin panel targets; open the plugin pages first')
  process.exit(2)
}

async function audit(target) {
  const ws = new WebSocket(target.webSocketDebuggerUrl)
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
  function send(method, params = {}) {
    const id = ++nextId
    ws.send(JSON.stringify({ id, method, params }))
    return new Promise((resolve, reject) => {
      pending.set(id, (message) => {
        if (message.error) reject(new Error(JSON.stringify(message.error)))
        else resolve(message.result)
      })
    })
  }
  const expression = `(() => {
    const root = getComputedStyle(document.documentElement)
    const containers = []
    for (const element of document.querySelectorAll('*')) {
      if (element.scrollHeight <= element.clientHeight + 1) continue
      const style = getComputedStyle(element)
      if (!['auto', 'scroll', 'overlay'].includes(style.overflowY)) continue
      containers.push({
        selector:
          element.tagName.toLowerCase() +
          (element.id ? '#' + element.id : '') +
          [...element.classList]
            .slice(0, 3)
            .map((name) => '.' + name)
            .join(''),
        scrollbarWidth: style.scrollbarWidth,
        scrollbarColor: style.scrollbarColor,
        gutter: Math.max(0, element.offsetWidth - element.clientWidth),
        clientHeight: element.clientHeight,
        scrollHeight: element.scrollHeight,
      })
    }
    return {
      url: location.href,
      mode: document.documentElement.dataset.mode || '',
      rootScrollbarWidth: root.scrollbarWidth,
      rootScrollbarColor: root.scrollbarColor,
      containers,
    }
  })()`
  const result = await send('Runtime.evaluate', {
    expression,
    awaitPromise: true,
    returnByValue: true,
  })
  ws.close()
  if (result.exceptionDetails) throw new Error(JSON.stringify(result.exceptionDetails))
  return result.result?.value
}

const reports = []
for (const target of targets) {
  try {
    reports.push(await audit(target))
  } catch (error) {
    reports.push({ url: target.url, error: String(error) })
  }
}

if (asJson) {
  console.log(JSON.stringify(reports, null, 2))
} else {
  for (const report of reports) {
    const name = String(report.url || '').match(/\/([^/]+\.(?:pane|workbench))\//)?.[1] || report.url
    if (report.error) {
      console.log(`${name}: ERROR ${report.error}`)
      continue
    }
    console.log(`${name} [${report.mode || 'light'}] root thin=${report.rootScrollbarWidth} color=${report.rootScrollbarColor}`)
    if (!report.containers.length) console.log('  (no vertical scroll containers)')
    for (const item of report.containers) {
      console.log(
        `  ${item.selector} gutter=${item.gutter}px thin=${item.scrollbarWidth} color=${item.scrollbarColor}`,
      )
    }
  }
}
