import { connectCdp } from './lib/cdp.mjs'
const cdp = await connectCdp(9222)
const page = (code) => cdp.evaluate(`(async () => { ${code} })()`)
console.log(await page(`
  const input = document.querySelector('.rename-input')
  if (input) {
    input.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', bubbles: true }))
    await new Promise((resolve) => setTimeout(resolve, 300))
  }
  return {
    rename: Boolean(document.querySelector('.rename-input')),
    hash: location.hash,
    total: document.querySelector('.side-total')?.textContent,
  }
`))
cdp.close(); process.exit(0)
