import { connectCdp } from './lib/cdp.mjs'
const cdp = await connectCdp(9222)
try { console.log('windowForTarget', JSON.stringify(await cdp.send('Browser.getWindowForTarget'))) } catch (e) { console.log('windowForTarget failed', String(e)) }
try { console.log('layout', JSON.stringify(await cdp.send('Page.getLayoutMetrics'))) } catch (e) { console.log('layout failed', String(e)) }
process.exit(0)
