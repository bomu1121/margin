import { connectCdp } from './lib/cdp.mjs'

const cdp = await connectCdp(9222)
await cdp.evaluate(`window.__TAURI_INTERNALS__.invoke('dev_park_main')`)
console.log('parked')
cdp.close()