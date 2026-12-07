import { connectCdp } from './lib/cdp.mjs'
const cdp = await connectCdp(9222)
const page = (code) => cdp.evaluate(`(async () => { ${code} })()`)
const before = await page(`return document.querySelector('.side-total')?.textContent`)
const result = await page(`
  const ev = new KeyboardEvent('keydown', { key: 'n', code: 'KeyN', ctrlKey: true, bubbles: true, cancelable: true })
  const dispatched = window.dispatchEvent(ev)
  await new Promise((resolve) => setTimeout(resolve, 1800))
  return {
    dispatched,
    prevented: ev.defaultPrevented,
    total: document.querySelector('.side-total')?.textContent,
    rename: Boolean(document.querySelector('.rename-input')),
    unnamed: [...document.querySelectorAll('.tree-body [data-key]')].filter((el) => el.textContent.includes('未命名笔记')).length,
    toast: document.querySelector('.toast')?.textContent,
  }
`)
console.log({ before, result })
cdp.close(); process.exit(0)
