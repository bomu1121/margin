import { connectCdp } from './lib/cdp.mjs'
const cdp = await connectCdp(9222)
console.log(await cdp.evaluate(`(() => ({
  rename: Boolean(document.querySelector('.rename-input')),
  hash: location.hash,
  unnamed: [...document.querySelectorAll('.tree-body [data-key]')].filter((el) => el.textContent.includes('未命名笔记')).map((el) => ({ text: el.textContent.trim(), key: el.dataset.key })),
  toast: document.querySelector('.toast')?.textContent,
  active: document.activeElement?.tagName,
}))()`))
cdp.close(); process.exit(0)
