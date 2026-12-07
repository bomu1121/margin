import { connectCdp } from './lib/cdp.mjs'
const cdp = await connectCdp(9222)
const { windowId } = await cdp.send('Browser.getWindowForTarget')
await cdp.send('Browser.setWindowBounds', { windowId, bounds: { width: 1440, height: 900, windowState: 'normal' } })
for (const cmd of ['plugin:window|set_position', 'plugin:webview|set_position']) {
  try {
    const r = await cdp.evaluate(`window.__TAURI_INTERNALS__.invoke(${JSON.stringify(cmd)}, { label: 'main', value: { Logical: { x: 80, y: 60 } } }).then(() => 'ok').catch((e) => String(e))`)
    console.log(cmd, '=>', r)
  } catch (e) { console.log(cmd, 'ERR', String(e).slice(0, 120)) }
}
await new Promise((r) => setTimeout(r, 500))
console.log(JSON.stringify(await cdp.send('Browser.getWindowForTarget')))
console.log(await cdp.evaluate(`({ inner: [innerWidth, innerHeight], dpr: devicePixelRatio })`))
process.exit(0)
