import { connectCdp } from './lib/cdp.mjs'
const cdp = await connectCdp(9222)
console.log(await cdp.evaluate(`(() => ({
  menu: Boolean(document.querySelector('.shell-account-menu')),
  menus: [...document.querySelectorAll('[role=menu], .ctx, .side-sort-pop, .shell-menu')].map((el) => el.className).slice(0, 8),
  active: document.activeElement?.outerHTML?.slice(0, 120),
  hash: location.hash,
}))()`))
cdp.close()
process.exit(0)
