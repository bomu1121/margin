import { connectCdp } from './lib/cdp.mjs'
const cdp = await connectCdp(9222)
await cdp.send('Emulation.setDeviceMetricsOverride', { width: 1440, height: 900, deviceScaleFactor: 1.5, mobile: false })
await new Promise(r => setTimeout(r, 400))
const sampler = `(() => {
  delete window.__regenProbe
  const state = { samples: [], muts: [], on: false, t0: 0 }
  const q = (s) => document.querySelector(s)
  const r1 = (n) => Math.round(n * 10) / 10
  const scroll = q('.tree-scroll')
  const firstKey = () => {
    if (!scroll) return ''
    const sr = scroll.getBoundingClientRect()
    const rows = [...document.querySelectorAll('.tree-body [data-key]')]
      .filter((el) => { const r = el.getBoundingClientRect(); return r.bottom > sr.top + 1 && r.top < sr.bottom - 1 })
      .sort((a, b) => a.getBoundingClientRect().top - b.getBoundingClientRect().top)
    return rows[0]?.dataset.key || ''
  }
  state.anchor = firstKey()
  const snap = () => {
    const sr = scroll?.getBoundingClientRect()
    const a = state.anchor ? document.querySelector('.tree-body [data-key="' + CSS.escape(state.anchor) + '"]') : null
    const active = q('.tree-row.is-active')
    return {
      t: r1(performance.now() - state.t0),
      st: scroll ? r1(scroll.scrollTop) : -1,
      sh: scroll ? r1(scroll.scrollHeight) : -1,
      ch: scroll ? r1(scroll.clientHeight) : -1,
      first: firstKey(),
      a: a ? r1(a.getBoundingClientRect().top) : null,
      active: active ? r1(active.getBoundingClientRect().top) : null,
      n: document.querySelectorAll('.tree-body [data-key]').length,
      rail: q('.rail')?.className || '',
      dialog: [...document.querySelectorAll('[role=dialog], .prod-conflict, .confirm')].map(e => e.className).join('|')
    }
  }
  const obs = new MutationObserver((list) => {
    for (const m of list) state.muts.push({ t: r1(performance.now() - state.t0), type: m.type, target: (m.target.className || m.target.nodeName || '').toString().slice(0, 40), added: m.addedNodes.length, removed: m.removedNodes.length })
  })
  const body = q('.tree-body')
  if (body) obs.observe(body, { childList: true, subtree: true, attributes: true, attributeFilter: ['class', 'style'] })
  window.__regenProbe = {
    start(ms) {
      state.samples = []; state.muts = []; state.t0 = performance.now(); state.on = true
      const tick = () => { if (!state.on) return; state.samples.push(snap()); requestAnimationFrame(tick) }
      requestAnimationFrame(tick)
      return new Promise((resolve) => setTimeout(() => {
        state.on = false; obs.disconnect()
        resolve({ samples: state.samples, muts: state.muts })
      }, ms))
    }
  }
  return state.anchor
})()`
const anchor = await cdp.evaluate(sampler)
console.log('anchor', anchor)
const started = cdp.evaluate(`window.__regenProbe.start(6000)`)
await new Promise(r => setTimeout(r, 100))
const clicked = await cdp.evaluate(`(() => {
  const b = [...document.querySelectorAll('button')].find(x => x.classList.contains('rail-action') && x.innerText.includes('重新生成'))
  if (!b) return 'missing'
  b.click()
  return 'clicked'
})()`)
console.log('click', clicked)
const data = await started
const view = data.samples.filter(Boolean)
const uniq = (vals) => [...new Set(vals)]
console.log('frames', view.length)
console.log('scrollTop', uniq(view.map(s => s.st)))
console.log('scrollHeight', uniq(view.map(s => s.sh)))
console.log('clientHeight', uniq(view.map(s => s.ch)))
console.log('first keys', uniq(view.map(s => s.first)).slice(0, 12))
console.log('anchor tops', uniq(view.map(s => s.a)))
console.log('active tops', uniq(view.map(s => s.active)).slice(0, 12))
console.log('row count', uniq(view.map(s => s.n)))
console.log('rail', uniq(view.map(s => s.rail)))
console.log('dialog', uniq(view.map(s => s.dialog)).filter(Boolean))
const byType = {}
for (const m of data.muts) byType[m.type + ':' + m.target.slice(0, 20)] = (byType[m.type + ':' + m.target.slice(0, 20)] || 0) + 1
console.log('mutations', data.muts.length, byType)
const firstMut = data.muts.slice(0, 20).map(m => `${m.t}ms ${m.type} +${m.added}/-${m.removed} ${m.target}`)
console.log(firstMut.join('\n'))
const btnState = await cdp.evaluate(`(() => ({ dialogs: [...document.querySelectorAll('[role=dialog]')].map(e => e.innerText.replace(/\\s+/g,' ').slice(0,160)), buttons: [...document.querySelectorAll('button')].filter(b => /取消|覆盖|保留|开始|继续/.test(b.innerText)).map(b => ({ text: b.innerText.trim(), cls: b.className })) }))()`)
console.log(JSON.stringify(btnState, null, 2))
cdp.close()
