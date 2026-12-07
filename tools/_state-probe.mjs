import { connectCdp } from './lib/cdp.mjs'
const cdp = await connectCdp(9222)
const state = await cdp.evaluate(`(() => {
  const s = document.querySelector('.tree-scroll')
  const nav = document.querySelector('.side-nav')
  const rect = (el) => el ? { t: Math.round(el.getBoundingClientRect().top * 10) / 10, h: Math.round(el.getBoundingClientRect().height * 10) / 10 } : null
  return {
    tree: rect(s),
    scrollTop: Math.round(s?.scrollTop || 0),
    scrollHeight: Math.round(s?.scrollHeight || 0),
    nav: rect(nav),
    clip: Boolean(document.querySelector('.clip-strip')),
    selection: Boolean(document.querySelector('.selection-bar')),
    toast: Boolean(document.querySelector('.toast')),
    sortOpen: Boolean(document.querySelector('.side-sort-pop')),
    confirm: Boolean(document.querySelector('.confirm')),
    search: document.querySelector('.side-filter')?.value || '',
    grouping: [...document.querySelectorAll('.side-view-switch button')].map((b) => ({ text: b.textContent.trim(), active: b.classList.contains('is-active') })),
    viewBar: Boolean(document.querySelector('.side-view-bar')),
    footer: document.querySelector('.side-statusbar')?.innerText.replace(/\\s+/g, ' ').trim(),
    firstRows: [...document.querySelectorAll('.tree-body [data-key]')].slice(0, 6).map((e) => e.textContent.replace(/\\s+/g, ' ').trim()),
  }
})()`)
console.log(JSON.stringify(state, null, 2))
