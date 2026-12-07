import { connectCdp } from './lib/cdp.mjs'
const cdp = await connectCdp(9222)
console.log(await cdp.evaluate(`({ inner: [innerWidth, innerHeight], tree: document.querySelector('.tree-scroll')?.clientHeight ?? null, rows: document.querySelectorAll('.tree-body [data-key]').length })`))
cdp.close()
