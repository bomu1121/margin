import { connectCdp } from './lib/cdp.mjs'

const cdp = await connectCdp(9222)
await cdp.evaluate(`window.__TAURI_INTERNALS__.invoke('dev_show_main')`)
console.log('shown')
cdp.close()
