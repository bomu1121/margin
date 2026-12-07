import { connectCdp, invoke } from './lib/cdp.mjs'
const cdp = await connectCdp(9222)
const s = await invoke(cdp.evaluate, 'production_auto_settings')
console.log(JSON.stringify({ enabled: s.enabled }))
cdp.close()
