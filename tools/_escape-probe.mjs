import { connectCdp } from './lib/cdp.mjs'
const cdp = await connectCdp(9222)
const page = (code) => cdp.evaluate(`(async () => { ${code} })()`)
await page(`document.querySelector('[aria-label="账户与笔记库菜单"]')?.click(); await new Promise((r) => setTimeout(r, 200))`)
console.log('open', await page(`Boolean(document.querySelector('.shell-account-menu'))`))
console.log('dispatch', await page(`
  const ev = new KeyboardEvent('keydown', { key: 'Escape', code: 'Escape', bubbles: true, cancelable: true })
  const result = window.dispatchEvent(ev)
  await new Promise((resolve) => setTimeout(resolve, 250))
  return { result, prevented: ev.defaultPrevented, open: Boolean(document.querySelector('.shell-account-menu')) }
`))
cdp.close()
process.exit(0)
