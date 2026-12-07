import fs from 'node:fs'
import { connectCdp, sleep } from './lib/cdp.mjs'
const cdp = await connectCdp(9222)
const id = 'yn-b6dac28c3e827fcc2e6e65a0'
await cdp.evaluate(`location.hash = '#/note/${id}'`)
for (let i = 0; i < 50; i++) {
  if (await cdp.evaluate(`!!document.querySelector('.prose table')`)) break
  await sleep(200)
}
await sleep(600)
const m = await cdp.evaluate(`(() => {
  const t = document.querySelector('.prose table')
  const prose = document.querySelector('.prose')
  const r = t.getBoundingClientRect()
  const pr = prose.getBoundingClientRect()
  return { table: { x: r.x, w: r.width, h: r.height, scrollW: t.scrollWidth }, prose: { x: pr.x, w: pr.width }, vw: innerWidth, vh: innerHeight, cols: t.rows[0].cells.length }
})()`)
console.log(JSON.stringify(m))
for (const [name, width, height] of [['p325-table-1440', 1440, 900], ['p325-table-1024', 1024, 768]]) {
  await cdp.send('Emulation.setDeviceMetricsOverride', { width, height, deviceScaleFactor: 1, mobile: false })
  await sleep(400)
  const shot = await cdp.send('Page.captureScreenshot', { format: 'png' })
  fs.writeFileSync(`shots/${name}.png`, Buffer.from(shot.data, 'base64'))
  const mm = await cdp.evaluate(`(() => { const t = document.querySelector('.prose table'); const r = t.getBoundingClientRect(); return { x: Math.round(r.x), w: Math.round(r.width), h: Math.round(r.height), scrollW: t.scrollWidth, proseW: Math.round(document.querySelector('.prose').getBoundingClientRect().width) } })()`)
  console.log(name, JSON.stringify(mm))
}
await cdp.send('Emulation.clearDeviceMetricsOverride')
cdp.close()
