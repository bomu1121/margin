import { connectCdp } from './lib/cdp.mjs'
const cdp = await connectCdp(9222)
console.log(await cdp.evaluate(`({ vault: document.querySelector('.side-sync-state')?.title, hash: location.hash, theme: document.documentElement.dataset.theme || document.body.dataset.theme || localStorage.getItem('yebian.theme') })`))
cdp.close(); process.exit(0)
