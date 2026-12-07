import { connectCdp } from './lib/cdp.mjs'
const cdp = await connectCdp(9222)
await cdp.evaluate(`location.reload()`)
await new Promise((r) => setTimeout(r, 3500))
console.log(await cdp.evaluate(`({ vault: document.querySelector('.side-sync-state')?.title, notes: document.querySelector('.side-total')?.textContent, hash: location.hash })`))
cdp.close(); process.exit(0)
