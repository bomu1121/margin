import { connectCdp } from './lib/cdp.mjs'
const cdp = await connectCdp(9222)
for (const cmd of ['plugin:webview|set_size','plugin:webview|set_webview_size','plugin:window|set_size']) {
  try {
    const r = await cdp.evaluate(`window.__TAURI_INTERNALS__.invoke(${JSON.stringify(cmd)}, { label: 'main', value: { Logical: { width: 1440, height: 900 } } }).then(() => 'ok').catch(e => String(e))`)
    console.log(cmd, '=>', r)
  } catch (e) { console.log(cmd, 'ERR', String(e).slice(0,100)) }
}
await new Promise(r => setTimeout(r, 500))
console.log(await cdp.evaluate(`({ inner: [innerWidth, innerHeight], outer: [outerWidth, outerHeight] })`))
cdp.close()
