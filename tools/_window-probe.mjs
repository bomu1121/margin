import fs from 'node:fs'
import { connectCdp } from './lib/cdp.mjs'
const cdp = await connectCdp(9222)
const info = await cdp.evaluate(`(() => ({
  inner: [innerWidth, innerHeight],
  outer: [outerWidth, outerHeight],
  doc: [document.documentElement.clientWidth, document.documentElement.clientHeight],
  visual: [visualViewport?.width, visualViewport?.height, visualViewport?.scale],
  dpr: devicePixelRatio,
  screen: [screen.width, screen.height, screen.availWidth, screen.availHeight],
  hasFocus: document.hasFocus(),
  visibility: document.visibilityState
}))()`)
console.log(JSON.stringify(info, null, 2))
const shot = await cdp.send('Page.captureScreenshot', { format: 'png' })
fs.writeFileSync('shots/_probe-window.png', Buffer.from(shot.data, 'base64'))
console.log('shot bytes', Buffer.from(shot.data, 'base64').length)
cdp.close()
