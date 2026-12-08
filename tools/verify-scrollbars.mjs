// Verifies the Codex-style native scrollbars: thin, always visible, 12% neutral
// thumb (the measured chat/sidebar reading, not Codex's 30% global token),
// transparent track, and no leftover custom overlay DOM.
import { connectCdp, sleep } from './lib/cdp.mjs'

const cdp = await connectCdp()
const ev = cdp.evaluate
const assert = (condition, message) => {
  if (!condition) throw new Error(message)
}

function readBar(snapshot, name) {
  const value = snapshot[name]
  assert(value, `${name} scroll container not found`)
  assert(value.width === 'thin', `${name} scrollbar-width is ${value.width}, expected thin`)
  assert(value.color !== 'rgba(0, 0, 0, 0) rgba(0, 0, 0, 0)', `${name} uses a transparent scrollbar`)
  const alpha = Number(value.color.match(/rgba?\([^)]*?,\s*([\d.]+)\)/)?.[1] || 0)
  assert(alpha >= 0.1 && alpha <= 0.14, `${name} scrollbar alpha is ${alpha}, expected the Codex 12% thumb`)
  if (value.scrollable) {
    assert(value.offset - value.client >= 8, `${name} reserves no native scrollbar width (${value.offset}/${value.client})`)
  }
  return value
}

const read = `(selector) => {
  const el = document.querySelector(selector);
  if (!el) return null;
  const style = getComputedStyle(el);
  return {
    cls: el.className,
    width: style.scrollbarWidth,
    color: style.scrollbarColor,
    client: el.clientWidth,
    offset: el.offsetWidth,
    scrollable: el.scrollHeight > el.clientHeight,
  };
}`

try {
  // The script may be invoked while the app sits on /studio, /settings or
  // /plugins. Those routes have no note tree, so open the note route first.
  if (!(await ev(`!!document.querySelector('.tree-scroll')`))) {
    await ev(`location.hash = '#/note'`)
    await sleep(900)
  }

  const light = await ev(`(() => {
    const read = ${read};
    return {
      mode: document.documentElement.dataset.mode,
      customBars: document.querySelectorAll('.yb-scrollbar').length,
      legacyClasses: document.querySelectorAll('.yb-scroll').length,
      tree: read('.tree-scroll'),
      doc: read('.doc-scroll'),
      rail: read('.rail-body'),
      sidebarRight: document.querySelector('.shell-sidebar')?.getBoundingClientRect().right ?? null,
      treeRight: document.querySelector('.tree-scroll')?.getBoundingClientRect().right ?? null,
      tabStripWidth: document.querySelector('.rail-tabs') ? getComputedStyle(document.querySelector('.rail-tabs')).scrollbarWidth : null,
    };
  })()`)

  assert(light.mode === 'light', `expected light mode, got ${light.mode}`)
  assert(light.customBars === 0, 'custom .yb-scrollbar DOM is still present')
  assert(light.legacyClasses === 0, 'legacy .yb-scroll classes are still present')
  const tree = readBar(light, 'tree')
  const doc = readBar(light, 'doc')
  assert(tree.color.startsWith('rgba(13, 13, 13'), `light tree thumb is ${tree.color}`)
  assert(doc.color.startsWith('rgba(13, 13, 13'), `light doc thumb is ${doc.color}`)
  assert(light.sidebarRight !== null && light.treeRight !== null, 'sidebar edge not found')
  const sidebarGap = light.sidebarRight - light.treeRight
  assert(sidebarGap >= -0.5 && sidebarGap <= 1, `tree scrollbar sits ${sidebarGap.toFixed(2)}px inside the sidebar edge`)
  if (light.rail) readBar(light, 'rail')
  if (light.tabStripWidth) assert(light.tabStripWidth === 'none', `rail tab strip should stay hidden, got ${light.tabStripWidth}`)

  const dark = await ev(`(() => {
    const root = document.documentElement;
    const previous = root.dataset.mode;
    root.dataset.mode = 'dark';
    const el = document.querySelector('.doc-scroll');
    const style = getComputedStyle(el);
    const result = { previous, width: style.scrollbarWidth, color: style.scrollbarColor };
    root.dataset.mode = previous;
    return result;
  })()`)
  assert(dark.color.startsWith('rgba(255, 255, 255'), `dark thumb is ${dark.color}`)
  assert(dark.width === 'thin', `dark scrollbar-width is ${dark.width}`)

  // The rule is global: sample the other long-form surfaces rather than only
  // trusting the note route. Each route is restored to the caller's hash.
  const cross = await ev(`(async () => {
    const sleep = (ms) => new Promise((resolve) => setTimeout(resolve, ms));
    const previous = location.hash;
    const out = {};
    for (const [name, hash] of [['facts', '#/facts'], ['tags', '#/tags'], ['sources', '#/sources'], ['plugins', '#/plugins']]) {
      location.hash = hash;
      let bars = [];
      for (let attempt = 0; attempt < 20; attempt += 1) {
        await sleep(200);
        const frame = document.querySelector('.shell-main-frame');
        bars = [...document.querySelectorAll('*')]
          .filter((el) => {
            const style = getComputedStyle(el);
            return (style.overflowY === 'auto' || style.overflowY === 'scroll') && el.scrollHeight > el.clientHeight + 2;
          })
          .slice(0, 6)
          .map((el) => {
            const style = getComputedStyle(el);
            return {
              cls: String(el.className).slice(0, 60),
              width: style.scrollbarWidth,
              color: style.scrollbarColor,
              rightGap: frame ? frame.getBoundingClientRect().right - el.getBoundingClientRect().right : null,
            };
          });
        if (bars.length) break;
      }
      out[name] = bars;
    }
    location.hash = previous;
    await sleep(500);
    return out;
  })()`)
  for (const [name, bars] of Object.entries(cross)) {
    assert(bars.length > 0, `${name} has no scrollable surface to sample`)
    for (const bar of bars) {
      assert(bar.width === 'thin', `${name} ${bar.cls} scrollbar-width is ${bar.width}`)
      assert(bar.color.startsWith('rgba(13, 13, 13'), `${name} ${bar.cls} thumb is ${bar.color}`)
    }
  }
  const pluginPage = cross.plugins.find((bar) => bar.cls.includes('plugins-page'))
  assert(pluginPage, 'plugins page scroll container not found')
  assert(
    Math.abs(pluginPage.rightGap) <= 0.5,
    `plugins scrollbar sits ${pluginPage.rightGap.toFixed(2)}px inside the main frame edge`,
  )

  console.log(JSON.stringify({ ok: true, light: { tree, doc, rail: light.rail, sidebarGap, tabStripWidth: light.tabStripWidth }, dark, cross }, null, 2))
} finally {
  cdp.close()
}
