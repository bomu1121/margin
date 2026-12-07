import { connectCdp } from './lib/cdp.mjs'
const cdp = await connectCdp(9222)
await cdp.send('Emulation.setDeviceMetricsOverride', { width: 1440, height: 900, deviceScaleFactor: 1.5, mobile: false })
await new Promise(r => setTimeout(r, 400))
console.log(await cdp.evaluate(`({ inner: [innerWidth, innerHeight], outer: [outerWidth, outerHeight], doc: [document.documentElement.clientWidth, document.documentElement.clientHeight] })`))
cdp.close()
