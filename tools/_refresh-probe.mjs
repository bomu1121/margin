import { connectCdp } from './lib/cdp.mjs'
const cdp = await connectCdp(9222)
await cdp.evaluate(`document.querySelector('button[title="刷新笔记库"]')?.click()`)
await new Promise((r) => setTimeout(r, 1200))
console.log(await cdp.evaluate(`document.querySelector('.side-total')?.textContent`))
process.exit(0)
