import { connectCdp } from './lib/cdp.mjs'
const cdp = await connectCdp(9222)
console.log(await cdp.evaluate(`(() => ({
  inner: [innerWidth, innerHeight],
  outer: [outerWidth, outerHeight],
  screen: [screen.width, screen.height, screen.availWidth, screen.availHeight],
  vv: visualViewport ? [visualViewport.width, visualViewport.height, visualViewport.scale] : null,
  htmlZoom: getComputedStyle(document.documentElement).zoom,
  bodyZoom: getComputedStyle(document.body).zoom,
  htmlTransform: getComputedStyle(document.documentElement).transform,
  bodyTransform: getComputedStyle(document.body).transform,
  appTransform: getComputedStyle(document.querySelector('#app')).transform,
  appZoom: getComputedStyle(document.querySelector('#app')).zoom,
}))()`))
process.exit(0)
