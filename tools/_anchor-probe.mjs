import { connectCdp } from './lib/cdp.mjs'
const cdp = await connectCdp(9222)
await cdp.send('Emulation.setDeviceMetricsOverride', { width: 1440, height: 900, deviceScaleFactor: 1.5, mobile: false })
await new Promise(r => setTimeout(r, 300))
const out = await cdp.evaluate(`(() => {
  const scroll = document.querySelector('.tree-scroll')
  const body = document.querySelector('.tree-body')
  if (!scroll || !body) return { error: 'missing' }
  scroll.scrollTop = 400
  const anchor = [...document.querySelectorAll('.tree-body [data-key]')].find(el => el.getBoundingClientRect().top > scroll.getBoundingClientRect().top)
  const key = anchor?.dataset.key
  const beforeTop = anchor?.getBoundingClientRect().top
  const beforeSt = scroll.scrollTop
  const spacer = document.createElement('div')
  spacer.style.height = '37px'
  body.parentElement.insertBefore(spacer, body)
  const afterTop = anchor?.getBoundingClientRect().top
  const afterSt = scroll.scrollTop
  spacer.remove()
  return { key, beforeTop, afterTop, beforeSt, afterSt, anchorStyle: anchor ? getComputedStyle(anchor).overflowAnchor : null, scrollStyle: getComputedStyle(scroll).overflowAnchor }
})()`)
console.log(JSON.stringify(out, null, 2))
cdp.close()
