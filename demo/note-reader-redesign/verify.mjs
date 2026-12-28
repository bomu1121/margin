import { spawn } from 'node:child_process'
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { join } from 'node:path'
import { pathToFileURL } from 'node:url'

const root = process.cwd()
const chrome = 'C:/Program Files/Google/Chrome/Application/chrome.exe'
const profile = mkdtempSync(join(tmpdir(), 'yb-visual-compare-'))
const port = 9342
const url = pathToFileURL(join(root, 'demo/note-reader-redesign/index.html')).href
const shotDir = join(root, 'shots/note-reader-redesign')
mkdirSync(shotDir, { recursive: true })

const child = spawn(
  chrome,
  [
    '--headless=new',
    '--disable-gpu',
    '--no-first-run',
    '--hide-scrollbars',
    '--remote-debugging-port=' + port,
    '--user-data-dir=' + profile,
    '--window-size=1440,900',
    'about:blank',
  ],
  { stdio: 'ignore', windowsHide: true },
)

const sleep = (ms) => new Promise((resolve) => setTimeout(resolve, ms))

async function waitForCdp() {
  for (let i = 0; i < 80; i += 1) {
    try {
      const response = await fetch('http://127.0.0.1:' + port + '/json/version')
      if (response.ok) return response.json()
    } catch {}
    await sleep(100)
  }
  throw new Error('Chrome CDP did not start')
}

async function connect(wsUrl) {
  const ws = new WebSocket(wsUrl)
  await new Promise((resolve, reject) => {
    ws.addEventListener('open', resolve, { once: true })
    ws.addEventListener('error', reject, { once: true })
  })
  let id = 0
  const pending = new Map()
  ws.addEventListener('message', (event) => {
    const message = JSON.parse(String(event.data))
    const entry = pending.get(message.id)
    if (!entry) return
    pending.delete(message.id)
    if (message.error) entry.reject(new Error(JSON.stringify(message.error)))
    else entry.resolve(message.result)
  })
  const send = (method, params = {}, sessionId) =>
    new Promise((resolve, reject) => {
      const next = ++id
      pending.set(next, { resolve, reject })
      ws.send(JSON.stringify(sessionId ? { id: next, method, params, sessionId } : { id: next, method, params }))
    })
  return { ws, send }
}

function expect(condition, label, detail) {
  if (!condition) throw new Error('FAIL ' + label + (detail !== undefined ? ': ' + JSON.stringify(detail) : ''))
  console.log('PASS ' + label)
}

try {
  const version = await waitForCdp()
  const { ws, send } = await connect(version.webSocketDebuggerUrl)
  const { targetId } = await send('Target.createTarget', { url: 'about:blank' })
  const { sessionId } = await send('Target.attachToTarget', { targetId, flatten: true })
  const sendSession = (method, params = {}) => send(method, params, sessionId)
  const evaluate = async (expression) => {
    const result = await sendSession('Runtime.evaluate', {
      expression,
      awaitPromise: true,
      returnByValue: true,
    })
    if (result.exceptionDetails) throw new Error(JSON.stringify(result.exceptionDetails))
    return result.result.value
  }
  const settle = async () => {
    await sleep(100)
    await evaluate('new Promise(function (resolve) { requestAnimationFrame(function () { requestAnimationFrame(resolve) }) })')
  }
  const click = async (selector) => {
    await evaluate(
      '(function () { const el = document.querySelector(' +
        JSON.stringify(selector) +
        '); if (!el) throw new Error("missing " + ' +
        JSON.stringify(selector) +
        '); el.click(); return true })()',
    )
    await settle()
  }
  const scrollToLastLayers = async (paneSelector) => {
    const result = await evaluate(
      '(function () { const pane = document.querySelector(' +
        JSON.stringify(paneSelector) +
        '); if (!pane) return -1; const canvas = pane.querySelector(".pane-canvas"); const doc = pane.querySelector(".pane-doc:not([hidden])"); if (!canvas || !doc) return -1; const layers = doc.querySelectorAll(".ybv-layers"); const target = layers[layers.length - 1]; if (!target) return -1; const top = target.getBoundingClientRect().top - canvas.getBoundingClientRect().top + canvas.scrollTop; canvas.scrollTop = Math.max(0, top - 18); return canvas.scrollTop })()',
    )
    await settle()
    return result
  }
  const scrollToCompare = async (paneSelector) => {
    const result = await evaluate(
      '(function () { const pane = document.querySelector(' +
        JSON.stringify(paneSelector) +
        '); if (!pane) return -1; const canvas = pane.querySelector(".pane-canvas"); const doc = pane.querySelector(".pane-doc:not([hidden])"); if (!canvas || !doc) return -1; const target = doc.querySelector(".ybv-cmp-head"); if (!target) return -1; const top = target.getBoundingClientRect().top - canvas.getBoundingClientRect().top + canvas.scrollTop; canvas.scrollTop = Math.max(0, top - 18); return canvas.scrollTop })()',
    )
    await settle()
    return result
  }
  const shot = async (name) => {
    const result = await sendSession('Page.captureScreenshot', { format: 'png', captureBeyondViewport: false })
    const path = join(shotDir, name)
    writeFileSync(path, Buffer.from(result.data, 'base64'))
    console.log('SHOT ' + path)
  }

  await sendSession('Page.enable')
  await sendSession('Runtime.enable')
  await sendSession('Page.addScriptToEvaluateOnNewDocument', {
    source:
      'window.__errs = []; window.addEventListener("error", function (e) { window.__errs.push(String(e.message || e.error)) }); window.addEventListener("unhandledrejection", function (e) { window.__errs.push(String(e.reason)) });',
  })
  await sendSession('Emulation.setDeviceMetricsOverride', {
    width: 1440,
    height: 900,
    deviceScaleFactor: 1,
    mobile: false,
  })
  await sendSession('Page.navigate', { url })
  await sleep(900)
  await evaluate('document.fonts.ready.then(function () { return true })')
  await settle()

  const initial = await evaluate(`(function () {
    const current = document.querySelector('.pane--current .pane-doc:not([hidden])');
    const proposal = document.querySelector('.pane--proposal .pane-doc:not([hidden])');
    function pageInfo(root) {
      const doc = root.querySelector('.doc');
      const style = getComputedStyle(doc);
      const h2 = root.querySelector('.sec h2');
      const h1 = root.querySelector('h1.note-title');
      return {
        outer: doc.offsetWidth,
        content: Math.round(doc.clientWidth - parseFloat(style.paddingLeft) - parseFloat(style.paddingRight)),
        titleSize: getComputedStyle(h1).fontSize,
        titleWeight: getComputedStyle(h1).fontWeight,
        h2Size: h2 ? getComputedStyle(h2).fontSize : '',
        h2Weight: h2 ? getComputedStyle(h2).fontWeight : '',
        metaActions: root.querySelectorAll('.note-meta-foot .note-action-btn').length,
        titleActions: root.querySelectorAll('.note-title-row .note-action-btn').length,
        footer: Boolean(root.querySelector('.note-footer'))
      };
    }
    const currentVisuals = Array.from(current.querySelectorAll('.yb-visual-frame'));
    const proposalVisuals = Array.from(proposal.querySelectorAll('.yb-visual-frame'));
    const currentFirst = currentVisuals[0];
    const proposalFirst = proposalVisuals[0];
    const currentTitle = currentFirst ? currentFirst.querySelector('.ybv-title') : null;
    const proposalTitle = proposalFirst ? proposalFirst.querySelector('.ybv-title') : null;
    const currentKicker = currentFirst ? currentFirst.querySelector('.ybv-kicker') : null;
    const proposalKicker = proposalFirst ? proposalFirst.querySelector('.ybv-kicker') : null;
    const currentFig = currentFirst ? currentFirst.querySelector('.ybv-fig') : null;
    const proposalFig = proposalFirst ? proposalFirst.querySelector('.ybv-fig') : null;
    const proposalColumn = proposalFirst ? proposalFirst.querySelector('.ybv-cmp-col') : null;
    const proposalLayers = Array.from(proposal.querySelectorAll('.ybv-layer'));
    const proposalFirstLayer = proposalLayers[0] || null;
    const proposalLayersGrid = proposal.querySelector('.ybv-layers');
    const proposalLayerTitle = proposalFirstLayer ? proposalFirstLayer.querySelector('.ybv-layer-title') : null;
    const proposalCompareHead = proposalFirst ? proposalFirst.querySelector('.ybv-cmp-head') : null;
    const proposalCompareCols = proposalFirst ? Array.from(proposalFirst.querySelectorAll('.ybv-cmp-col')) : [];
    const proposalCompareRows = proposalFirst ? Array.from(proposalFirst.querySelectorAll('.ybv-cmp-row')) : [];
    const proposalCompareTitle = proposalFirst ? proposalFirst.querySelector('.ybv-cmp-title') : null;
    const dropNote = proposal.querySelector('.visual-rule-note.is-drop');
    const visiblePins = Array.from(proposal.querySelectorAll('.diff-pin')).filter(function (node) { return node.getClientRects().length > 0 });
    function coloredParts(text) {
      const out = [];
      const rgb = text.matchAll(/rgba?\\(\\s*(\\d+)[,\\s]+(\\d+)[,\\s]+(\\d+)(?:[,\\s/]+([\\d.]+))?/g);
      for (const match of rgb) {
        if (match[4] !== undefined && Number(match[4]) === 0) continue;
        const channels = [Number(match[1]), Number(match[2]), Number(match[3])];
        if (Math.max.apply(null, channels) - Math.min.apply(null, channels) > 8) out.push(match[0]);
      }
      const srgb = text.matchAll(/color\\(srgb\\s+([\\d.]+)\\s+([\\d.]+)\\s+([\\d.]+)(?:\\s*\\/\\s*([\\d.]+))?/g);
      for (const match of srgb) {
        if (match[4] !== undefined && Number(match[4]) === 0) continue;
        const channels = [Number(match[1]), Number(match[2]), Number(match[3])];
        if (Math.max.apply(null, channels) - Math.min.apply(null, channels) > 0.03) out.push(match[0]);
      }
      return out;
    }
    const proposalYbv = proposalFirst ? proposalFirst.querySelector('.ybv') : null;
    const ybvVars = proposalYbv ? (function () {
      const style = getComputedStyle(proposalYbv);
      return ['--ybv-blue', '--ybv-gold', '--ybv-green', '--ybv-red', '--ybv-accent'].map(function (name) { return style.getPropertyValue(name).trim() });
    })() : [];
    const coloredStyles = [];
    if (proposalFirst) {
      proposalFirst.querySelectorAll('.ybv, .ybv *').forEach(function (node) {
        if (node.closest('.diff-pin')) return;
        const style = getComputedStyle(node);
        ['color', 'backgroundColor', 'borderTopColor', 'borderRightColor', 'borderBottomColor', 'borderLeftColor', 'outlineColor', 'textDecorationColor', 'backgroundImage'].forEach(function (prop) {
          const found = coloredParts(String(style[prop] || ''));
          if (found.length) coloredStyles.push({ cls: String(node.className), prop: prop, value: found[0] });
        });
      });
    }
    const panes = Array.from(document.querySelectorAll('.pane'));
    const fits = panes.map(function (pane) {
      const canvas = pane.querySelector('.pane-canvas');
      const fit = pane.querySelector('.pane-fit');
      return { canvas: canvas.clientWidth, fit: fit.offsetWidth, height: fit.offsetHeight, scrollHeight: canvas.scrollHeight };
    });
    return {
      mode: document.body.dataset.mode,
      note: document.body.dataset.note,
      theme: document.body.dataset.theme,
      layersLayout: document.body.dataset.layers,
      compareLayout: document.body.dataset.compare,
      pageOverflow: document.documentElement.scrollWidth - document.documentElement.clientWidth,
      current: pageInfo(current),
      proposal: pageInfo(proposal),
      currentVisualCount: currentVisuals.length,
      proposalVisualCount: proposalVisuals.length,
      currentVisualWidth: currentFirst ? currentFirst.offsetWidth : null,
      proposalVisualWidth: proposalFirst ? proposalFirst.offsetWidth : null,
      currentVisualHeight: currentFirst ? currentFirst.offsetHeight : null,
      proposalVisualHeight: proposalFirst ? proposalFirst.offsetHeight : null,
      currentFigText: currentFig ? currentFig.textContent.trim() : '',
      proposalFigText: proposalFig ? proposalFig.textContent.trim() : '',
      currentKickerText: currentKicker ? currentKicker.textContent.trim() : '',
      proposalKickerText: proposalKicker ? proposalKicker.textContent.trim() : '',
      currentTitleSize: currentTitle ? parseFloat(getComputedStyle(currentTitle).fontSize) : null,
      proposalTitleSize: proposalTitle ? parseFloat(getComputedStyle(proposalTitle).fontSize) : null,
      currentKickerSize: currentKicker ? parseFloat(getComputedStyle(currentKicker).fontSize) : null,
      proposalKickerSize: proposalKicker ? parseFloat(getComputedStyle(proposalKicker).fontSize) : null,
      proposalRuleDisplay: proposalFirst ? getComputedStyle(proposalFirst.querySelector('.ybv-mast-rule')).display : '',
      proposalColumnBg: proposalColumn ? getComputedStyle(proposalColumn).backgroundImage : '',
      compareColumns: proposalCompareHead ? getComputedStyle(proposalCompareHead).gridTemplateColumns : '',
      compareColTop: proposalCompareCols[0] ? getComputedStyle(proposalCompareCols[0]).borderTopWidth : '',
      compareDivider: proposalCompareCols[1] ? getComputedStyle(proposalCompareCols[1]).borderLeftWidth : '',
      compareRowBg: proposalCompareRows[1] ? getComputedStyle(proposalCompareRows[1]).backgroundColor : '',
      compareRowDivider: proposalCompareRows[0] ? getComputedStyle(proposalCompareRows[0].children[2]).borderLeftWidth : '',
      compareTitleSize: proposalCompareTitle ? parseFloat(getComputedStyle(proposalCompareTitle).fontSize) : null,
      layerMargins: proposalLayers.map(function (node) { return getComputedStyle(node).marginLeft }),
      layerColumns: proposalLayersGrid ? getComputedStyle(proposalLayersGrid).gridTemplateColumns : '',
      layerBg: proposalFirstLayer ? getComputedStyle(proposalFirstLayer).backgroundImage : '',
      layerBeforeDisplay: proposalFirstLayer ? getComputedStyle(proposalFirstLayer, '::before').display : '',
      layerBeforeContent: proposalFirstLayer ? getComputedStyle(proposalFirstLayer, '::before').content : '',
      layerBorderTop: proposalFirstLayer ? getComputedStyle(proposalFirstLayer).borderTopWidth : '',
      layerBorderLeft: proposalFirstLayer ? getComputedStyle(proposalFirstLayer).borderLeftWidth : '',
      layerTitleSize: proposalLayerTitle ? parseFloat(getComputedStyle(proposalLayerTitle).fontSize) : null,
      dropNoteDisplay: dropNote ? getComputedStyle(dropNote).display : '',
      dropNoteText: dropNote ? dropNote.textContent.trim() : '',
      visiblePins: visiblePins.length,
      summary: document.querySelector('.js-occurrence-summary') ? document.querySelector('.js-occurrence-summary').textContent : '',
      layerSummary: document.querySelector('.js-layer-summary') ? document.querySelector('.js-layer-summary').textContent : '',
      compareSummary: document.querySelector('.js-compare-summary') ? document.querySelector('.js-compare-summary').textContent : '',
      ybvVars: ybvVars,
      coloredCount: coloredStyles.length,
      coloredSamples: coloredStyles.slice(0, 5),
      currentMetric: document.querySelector('.js-current-count') ? document.querySelector('.js-current-count').textContent : '',
      proposalMetric: document.querySelector('.js-proposal-count') ? document.querySelector('.js-proposal-count').textContent : '',
      fits: fits,
      errors: window.__errs
    };
  })()`)

  expect(initial.mode === 'compare' && initial.note === 'orca', 'initial mode and note are correct', initial)
  expect(initial.layersLayout === 'tri', 'default layer layout is tri-pillar', initial.layersLayout)
  expect(initial.compareLayout === 'matrix', 'default compare layout is two-lane matrix', initial.compareLayout)
  expect(initial.current.outer === 1160 && initial.proposal.outer === 1160, 'both sides keep the 1160px article shell', initial)
  expect(initial.current.content === 1048 && initial.proposal.content === 1048, 'both sides keep the same 1048px content column', initial)
  expect(initial.current.titleSize === initial.proposal.titleSize, 'the article title style is unchanged', initial)
  expect(initial.current.h2Size === '26px' && initial.proposal.h2Size === '26px', 'both sides keep the same 26px section heading', initial)
  expect(initial.current.h2Weight === initial.proposal.h2Weight, 'section heading weight is unchanged', initial)
  expect(initial.current.metaActions === 2 && initial.proposal.metaActions === 2, 'metadata actions stay in the same place', initial)
  expect(initial.current.titleActions === 0 && initial.proposal.titleActions === 0, 'no page-level header actions were added', initial)
  expect(!initial.current.footer && !initial.proposal.footer, 'no page-level footer was added', initial)
  expect(initial.currentVisualCount === 3, 'current Orca article has all three visual blocks', initial.currentVisualCount)
  expect(initial.proposalVisualCount === 2, 'proposal keeps two visual blocks', initial.proposalVisualCount)
  expect(initial.currentVisualWidth === 1048 && initial.proposalVisualWidth === 1048, 'visual blocks stay in the original 1048px column width', initial)
  expect(initial.currentVisualHeight > 120 && initial.proposalVisualHeight > 120, 'visual blocks have real rendered height', initial)
  expect(initial.currentFigText.startsWith('FIG.') && initial.proposalFigText.startsWith('图 '), 'figure labels are localized in the proposal', [initial.currentFigText, initial.proposalFigText])
  expect(initial.currentKickerText.includes('·') && !initial.proposalKickerText.includes('·'), 'proposal drops the bilingual eyebrow suffix', [initial.currentKickerText, initial.proposalKickerText])
  expect(initial.currentTitleSize > 30 && initial.proposalTitleSize < 26 && initial.proposalTitleSize > 20, 'visual title is reduced below the article H2', [initial.currentTitleSize, initial.proposalTitleSize])
  expect(initial.currentKickerSize === 10.5 && initial.proposalKickerSize === 12, 'small labels are raised to 12px', [initial.currentKickerSize, initial.proposalKickerSize])
  expect(initial.proposalRuleDisplay !== 'none' && initial.proposalColumnBg === 'none', 'matrix compare removes the column-card fill while keeping the mast language', [initial.proposalRuleDisplay, initial.proposalColumnBg])
  expect(initial.compareColumns.split(' ').length === 3, 'compare matrix uses a 96px rail plus two lanes', initial.compareColumns)
  expect(initial.compareColTop === '0px' && initial.compareDivider === '1px', 'compare columns use a shared rule and centre divider, not card tops', [initial.compareColTop, initial.compareDivider])
  expect(initial.compareRowBg === 'rgba(0, 0, 0, 0)' && initial.compareRowDivider === '1px', 'compare rows remove zebra fill and keep lane alignment', [initial.compareRowBg, initial.compareRowDivider])
  expect(initial.compareTitleSize === 24, 'compare route claims are 24px serif', initial.compareTitleSize)
  expect(initial.compareSummary.includes('双栏对照'), 'legend explains the two-lane compare design', initial.compareSummary)
  expect(initial.layerColumns.split(' ').length === 3, 'tri layout creates three equal pillar columns', initial.layerColumns)
  expect(initial.layerMargins.length === 3 && initial.layerMargins.every((value) => value === '0px'), 'tri removes all staircase indentation', initial.layerMargins)
  expect(initial.layerBg === 'none' && initial.layerBorderLeft === '0px' && initial.layerBorderTop === '2px', 'tri uses top rules and a clean surface instead of row gradients', [initial.layerBg, initial.layerBorderLeft, initial.layerBorderTop])
  expect(initial.layerBeforeDisplay === 'block' && initial.layerBeforeContent.includes('counter'), 'tri puts the layer number in normal reading flow', [initial.layerBeforeDisplay, initial.layerBeforeContent])
  expect(initial.layerTitleSize === 21, 'tri uses 21px serif pillar claims', initial.layerTitleSize)
  expect(initial.layerSummary.includes('三栏承重'), 'legend explains the tri-pillar design', initial.layerSummary)
  expect(initial.ybvVars.every((value) => value === '#1a1a1a'), 'proposal visual tokens are mapped to black', initial.ybvVars)
  expect(initial.coloredCount === 0, 'proposal visual blocks contain only grey colours', initial.coloredSamples)
  expect(initial.dropNoteDisplay === 'none' && initial.dropNoteText.includes('第 3 节') && initial.dropNoteText.includes('layers'), 'occurrence rule note is present for the dropped block', initial.dropNoteText)
  expect(initial.visiblePins === 0, 'style pins stay hidden outside annotated mode', initial.visiblePins)
  expect(initial.summary.includes('3 张 → 2 张'), 'annotation summary explains the dropped figure', initial.summary)
  expect(initial.currentMetric === '3 张视觉块' && initial.proposalMetric === '2 张视觉块', 'pane metrics reflect the occurrence change', [initial.currentMetric, initial.proposalMetric])
  expect(initial.pageOverflow <= 0, 'no page horizontal overflow at 1440', initial.pageOverflow)
  expect(initial.fits.every((fit) => fit.fit <= fit.canvas + 1 && fit.height > 500 && fit.scrollHeight >= fit.height), 'both panes fit and scroll correctly', initial.fits)
  expect(initial.errors.length === 0, 'no runtime errors on load', initial.errors)
  await shot('compare-1440.png')

  await click('#jumpVisual')
  await settle()
  const jumped = await evaluate(`(function () {
    return Array.from(document.querySelectorAll('.pane-canvas')).map(function (node) { return node.scrollTop });
  })()`)
  expect(jumped.every((top) => top > 100), 'jump-to-visual scrolls both panes', jumped)
  await shot('compare-visuals-1440.png')

  const currentLayersTop = await scrollToLastLayers('.pane--current')
  const proposalLayersTop = await scrollToLastLayers('.pane--proposal')
  expect(currentLayersTop > 100 && proposalLayersTop > 100, 'both panes scroll to the last layer block', [currentLayersTop, proposalLayersTop])
  await shot('compare-layers-1440.png')

  await click('.seg[data-control="note"] button[data-value="caocao"]')
  const second = await evaluate(`(function () {
    const current = document.querySelector('.pane--current .pane-doc:not([hidden])');
    const proposal = document.querySelector('.pane--proposal .pane-doc:not([hidden])');
    return {
      note: document.body.dataset.note,
      currentCount: current.querySelectorAll('.yb-visual-frame').length,
      proposalCount: proposal.querySelectorAll('.yb-visual-frame').length,
      currentWidth: current.querySelector('.doc').offsetWidth,
      proposalWidth: proposal.querySelector('.doc').offsetWidth,
      hasDrop: Boolean(proposal.querySelector('.visual-rule-note.is-drop')),
      hasKeep: Boolean(proposal.querySelector('.visual-rule-note.is-keep')),
      keepDisplay: proposal.querySelector('.visual-rule-note.is-keep') ? getComputedStyle(proposal.querySelector('.visual-rule-note.is-keep')).display : '',
      summary: document.querySelector('.js-occurrence-summary').textContent,
      currentMetric: document.querySelector('.js-current-count').textContent,
      proposalMetric: document.querySelector('.js-proposal-count').textContent
    };
  })()`)
  expect(second.note === 'caocao' && second.currentCount === 2 && second.proposalCount === 2, 'well-spaced Caocao figures stay intact', second)
  expect(second.currentWidth === 1160 && second.proposalWidth === 1160, 'page shell still matches on the second note', second)
  expect(!second.hasDrop && second.hasKeep && second.keepDisplay === 'none', 'keep-rule note exists only for annotated review', second)
  expect(second.summary.includes('2 张保持'), 'annotation summary reflects the keep decision', second.summary)
  expect(second.currentMetric === '2 张视觉块' && second.proposalMetric === '2 张视觉块', 'metrics stay equal for the keep case', second)

  await click('.seg[data-control="note"] button[data-value="orca"]')
  await click('.seg[data-control="mode"] button[data-value="current"]')
  const currentOnly = await evaluate(`(function () {
    const panes = document.querySelectorAll('.pane');
    const canvas = document.querySelector('.pane--current .pane-canvas');
    const fit = document.querySelector('.pane--current .pane-fit');
    return {
      currentDisplay: getComputedStyle(panes[0]).display,
      proposalDisplay: getComputedStyle(panes[1]).display,
      canvas: canvas.clientWidth,
      fit: fit.offsetWidth
    };
  })()`)
  expect(currentOnly.currentDisplay === 'flex' && currentOnly.proposalDisplay === 'none', 'current-only mode isolates the current pane', currentOnly)
  expect(currentOnly.fit <= currentOnly.canvas + 1 && currentOnly.fit > 1000, 'current-only pane scales to desktop width', currentOnly)

  await click('.seg[data-control="mode"] button[data-value="proposal"]')
  await click('#jumpVisual')
  await settle()
  const proposalOnly = await evaluate(`(function () {
    const canvas = document.querySelector('.pane--proposal .pane-canvas');
    const fit = document.querySelector('.pane--proposal .pane-fit');
    return {
      canvas: canvas.clientWidth,
      fit: fit.offsetWidth,
      scrollTop: canvas.scrollTop,
      titleSize: parseFloat(getComputedStyle(document.querySelector('.visual-proposal:not([hidden]) .ybv-title')).fontSize)
    };
  })()`)
  expect(proposalOnly.fit <= proposalOnly.canvas + 1 && proposalOnly.fit >= 1200, 'proposal-only pane renders near 1:1', proposalOnly)
  expect(proposalOnly.scrollTop > 100, 'proposal-only pane scrolls to the visual block', proposalOnly.scrollTop)
  const proposalLayers = await scrollToLastLayers('.pane--proposal')
  expect(proposalLayers > 100, 'proposal-only pane scrolls to the layers block', proposalLayers)
  await shot('proposal-1440.png')

  const readLayers = async () =>
    evaluate(`(function () {
      const root = document.querySelector('.pane--proposal .pane-doc:not([hidden])');
      const grid = root.querySelector('.ybv-layers');
      const layers = Array.from(root.querySelectorAll('.ybv-layer'));
      const first = layers[0] || null;
      const title = root.querySelector('.ybv-layer-title');
      return {
        layout: document.body.dataset.layers,
        columns: grid ? getComputedStyle(grid).gridTemplateColumns : '',
        margins: layers.map(function (node) { return getComputedStyle(node).marginLeft }),
        bg: first ? getComputedStyle(first).backgroundImage : '',
        borderTop: first ? getComputedStyle(first).borderTopWidth : '',
        borderLeft: first ? getComputedStyle(first).borderLeftWidth : '',
        beforeDisplay: first ? getComputedStyle(first, '::before').display : '',
        beforeContent: first ? getComputedStyle(first, '::before').content : '',
        titleSize: title ? parseFloat(getComputedStyle(title).fontSize) : null,
        summary: document.querySelector('.js-layer-summary').textContent
      };
    })()`)

  const triLayers = await readLayers()
  expect(triLayers.layout === 'tri' && triLayers.columns.split(' ').length === 3, 'tri layout keeps three equal pillars', triLayers)
  expect(triLayers.margins.every((value) => value === '0px') && triLayers.bg === 'none', 'tri layout has no staircase or row gradient', triLayers)
  expect(triLayers.borderTop === '2px' && triLayers.borderLeft === '0px' && triLayers.titleSize === 21, 'tri pillars use top rules and 21px serif claims', triLayers)
  expect(triLayers.beforeDisplay === 'block' && triLayers.beforeContent.includes('counter'), 'tri layer numbers become readable inline indexes', triLayers)
  expect(triLayers.summary.includes('三栏承重'), 'legend explains tri-pillar layout', triLayers.summary)

  await click('.seg[data-control="layers"] button[data-value="rows"]')
  await scrollToLastLayers('.pane--proposal')
  const rowsLayers = await readLayers()
  expect(rowsLayers.layout === 'rows', 'rows layer layout activates', rowsLayers.layout)
  expect(rowsLayers.columns.split(' ').length === 1, 'rows layout returns to one-column bands', rowsLayers.columns)
  expect(rowsLayers.margins.every((value) => value === '0px'), 'rows layout removes staircase indentation', rowsLayers.margins)
  expect(rowsLayers.bg.includes('gradient') && rowsLayers.borderLeft === '3px', 'rows layout keeps greyscale gradients and left rules', rowsLayers)
  expect(rowsLayers.summary.includes('横排'), 'legend switches to rows description', rowsLayers.summary)
  await shot('proposal-rows-1440.png')

  await click('.seg[data-control="layers"] button[data-value="stack"]')
  await scrollToLastLayers('.pane--proposal')
  const stackLayers = await readLayers()
  expect(stackLayers.layout === 'stack', 'stack layer layout activates', stackLayers.layout)
  expect(stackLayers.margins.join(',') === '0px,14px,28px', 'stack layout keeps the original staircase', stackLayers.margins)
  expect(stackLayers.bg.includes('gradient') && stackLayers.borderLeft === '3px', 'stack layout keeps greyscale gradients and left rules', stackLayers)
  expect(stackLayers.summary.includes('原版阶梯'), 'legend switches to stack description', stackLayers.summary)
  await shot('proposal-stack-1440.png')

  await click('.seg[data-control="layers"] button[data-value="tri"]')
  await scrollToLastLayers('.pane--proposal')
  const triAgain = await readLayers()
  expect(triAgain.layout === 'tri' && triAgain.columns.split(' ').length === 3 && triAgain.bg === 'none', 'tri layout is restored before annotated review', triAgain)

  const readCompare = async () =>
    evaluate(`(function () {
      const root = document.querySelector('.pane--proposal .pane-doc:not([hidden])');
      const head = root.querySelector('.ybv-cmp-head');
      const cols = Array.from(root.querySelectorAll('.ybv-cmp-col'));
      const rows = Array.from(root.querySelectorAll('.ybv-cmp-row'));
      const title = root.querySelector('.ybv-cmp-title');
      return {
        layout: document.body.dataset.compare,
        columns: head ? getComputedStyle(head).gridTemplateColumns : '',
        colBg: cols[0] ? getComputedStyle(cols[0]).backgroundImage : '',
        colTop: cols[0] ? getComputedStyle(cols[0]).borderTopWidth : '',
        divider: cols[1] ? getComputedStyle(cols[1]).borderLeftWidth : '',
        rowBg: rows[1] ? getComputedStyle(rows[1]).backgroundColor : '',
        rowDivider: rows[0] ? getComputedStyle(rows[0].children[2]).borderLeftWidth : '',
        titleSize: title ? parseFloat(getComputedStyle(title).fontSize) : null,
        summary: document.querySelector('.js-compare-summary').textContent
      };
    })()`)

  await scrollToCompare('.pane--proposal')
  const matrixCompare = await readCompare()
  expect(matrixCompare.layout === 'matrix', 'matrix compare layout is active by default', matrixCompare.layout)
  expect(matrixCompare.columns.split(' ').length === 3, 'compare matrix keeps the rail plus two aligned lanes', matrixCompare.columns)
  expect(matrixCompare.colBg === 'none' && matrixCompare.colTop === '0px', 'compare matrix removes card fills and column top bars', matrixCompare)
  expect(matrixCompare.divider === '1px' && matrixCompare.rowDivider === '1px', 'compare matrix draws a continuous centre divider', matrixCompare)
  expect(matrixCompare.rowBg === 'rgba(0, 0, 0, 0)', 'compare matrix removes zebra striping', matrixCompare.rowBg)
  expect(matrixCompare.titleSize === 24, 'compare matrix uses 24px serif route claims', matrixCompare.titleSize)
  expect(matrixCompare.summary.includes('双栏对照'), 'legend explains matrix compare layout', matrixCompare.summary)
  await shot('proposal-compare-1440.png')

  await click('.seg[data-control="compare"] button[data-value="original"]')
  await scrollToCompare('.pane--proposal')
  const originalCompare = await readCompare()
  expect(originalCompare.layout === 'original', 'original compare layout activates', originalCompare.layout)
  expect(originalCompare.colBg.includes('gradient') && originalCompare.colTop === '2px', 'original compare restores card-like headers', originalCompare)
  expect(originalCompare.divider === '0px' && originalCompare.rowDivider === '0px', 'original compare has no centre divider', originalCompare)
  expect(originalCompare.rowBg !== 'rgba(0, 0, 0, 0)', 'original compare restores zebra striping', originalCompare.rowBg)
  expect(originalCompare.titleSize === 22 && originalCompare.summary.includes('原版'), 'original compare keeps its 22px title and copy', originalCompare)
  await shot('proposal-compare-original-1440.png')

  await click('.seg[data-control="compare"] button[data-value="matrix"]')
  await scrollToCompare('.pane--proposal')
  const matrixAgain = await readCompare()
  expect(matrixAgain.layout === 'matrix' && matrixAgain.colBg === 'none' && matrixAgain.divider === '1px', 'matrix compare layout is restored before annotated review', matrixAgain)

  await click('.seg[data-control="mode"] button[data-value="annotated"]')
  await click('#jumpVisual')
  await settle()
  const annotated = await evaluate(`(function () {
    const proposal = document.querySelector('.visual-proposal:not([hidden])');
    const pins = Array.from(proposal.querySelectorAll('.diff-pin')).filter(function (node) { return node.getClientRects().length > 0 });
    const rule = proposal.querySelector('.visual-rule-note.is-drop');
    const panel = document.querySelector('.annotation-panel');
    return {
      mode: document.body.dataset.mode,
      currentDisplay: getComputedStyle(document.querySelector('.pane--current')).display,
      proposalDisplay: getComputedStyle(document.querySelector('.pane--proposal')).display,
      panelDisplay: getComputedStyle(panel).display,
      panelWidth: Math.round(panel.getBoundingClientRect().width),
      ruleDisplay: rule ? getComputedStyle(rule).display : '',
      visiblePins: pins.length,
      annItems: document.querySelectorAll('.ann-item').length,
      pins: pins.map(function (node) { return node.textContent.trim() }).sort()
    };
  })()`)
  expect(annotated.mode === 'annotated', 'annotated mode activates', annotated.mode)
  expect(annotated.currentDisplay === 'none' && annotated.proposalDisplay === 'flex' && annotated.panelDisplay === 'flex', 'annotated mode shows proposal plus legend', annotated)
  expect(annotated.panelWidth >= 260 && annotated.panelWidth <= 300, 'annotation panel has stable width', annotated.panelWidth)
  expect(annotated.ruleDisplay === 'flex', 'occurrence rule note becomes visible in annotated mode', annotated.ruleDisplay)
  expect(annotated.visiblePins === 5, 'annotated visual block shows pins 1 through 5', annotated.pins)
  expect(annotated.annItems === 6, 'legend contains six focused visual annotations', annotated.annItems)
  await shot('annotated-1440.png')

  await click('.seg[data-control="theme"] button[data-value="dark"]')
  await click('.seg[data-control="mode"] button[data-value="compare"]')
  await click('#jumpVisual')
  await settle()
  const dark = await evaluate(`(function () {
    const proposal = document.querySelector('.pane--proposal .pane-doc:not([hidden])');
    function colored(text) {
      const values = [];
      for (const match of String(text || '').matchAll(/rgba?\\(\\s*(\\d+)[,\\s]+(\\d+)[,\\s]+(\\d+)(?:[,\\s/]+([\\d.]+))?/g)) {
        if (match[4] !== undefined && Number(match[4]) === 0) continue;
        const c = [Number(match[1]), Number(match[2]), Number(match[3])];
        if (Math.max.apply(null, c) - Math.min.apply(null, c) > 8) values.push(match[0]);
      }
      for (const match of String(text || '').matchAll(/color\\(srgb\\s+([\\d.]+)\\s+([\\d.]+)\\s+([\\d.]+)(?:\\s*\\/\\s*([\\d.]+))?/g)) {
        if (match[4] !== undefined && Number(match[4]) === 0) continue;
        const c = [Number(match[1]), Number(match[2]), Number(match[3])];
        if (Math.max.apply(null, c) - Math.min.apply(null, c) > 0.03) values.push(match[0]);
      }
      return values;
    }
    const ybv = proposal.querySelector('.ybv');
    const ybvStyle = ybv ? getComputedStyle(ybv) : null;
    const vars = ybvStyle ? ['--ybv-blue', '--ybv-gold', '--ybv-green', '--ybv-red', '--ybv-accent'].map(function (name) { return ybvStyle.getPropertyValue(name).trim() }) : [];
    let coloredCount = 0;
    proposal.querySelectorAll('.ybv, .ybv *').forEach(function (node) {
      if (node.closest('.diff-pin')) return;
      const style = getComputedStyle(node);
      ['color', 'backgroundColor', 'borderTopColor', 'borderRightColor', 'borderBottomColor', 'borderLeftColor', 'backgroundImage'].forEach(function (prop) {
        if (colored(style[prop]).length) coloredCount += 1;
      });
    });
    return {
      theme: document.body.dataset.theme,
      surface: getComputedStyle(proposal).backgroundColor,
      overflow: document.documentElement.scrollWidth - document.documentElement.clientWidth,
      vars: vars,
      coloredCount: coloredCount,
      errors: window.__errs
    };
  })()`)
  expect(dark.theme === 'dark', 'dark theme activates', dark.theme)
  expect(dark.surface !== 'rgb(255, 255, 255)', 'dark theme changes the sheet surface', dark.surface)
  expect(dark.vars.every((value) => value === '#ededed'), 'dark proposal visual tokens are mapped to light grey', dark.vars)
  expect(dark.coloredCount === 0, 'dark proposal visual blocks contain only grey colours', dark.coloredCount)
  expect(dark.overflow <= 0, 'no page overflow in dark mode', dark.overflow)
  expect(dark.errors.length === 0, 'no runtime errors after all interactions', dark.errors)
  await shot('compare-dark-1440.png')
  await click('.seg[data-control="theme"] button[data-value="light"]')

  await sendSession('Emulation.setDeviceMetricsOverride', {
    width: 390,
    height: 844,
    deviceScaleFactor: 1,
    mobile: true,
  })
  await settle()
  const mobile = await evaluate(`(function () {
    return {
      overflow: document.documentElement.scrollWidth - document.documentElement.clientWidth,
      panes: Array.from(document.querySelectorAll('.pane')).map(function (pane) { return Math.round(pane.getBoundingClientRect().width) }),
      bar: Math.round(document.querySelector('.proto-bar').getBoundingClientRect().width)
    };
  })()`)
  expect(mobile.overflow <= 0, 'no page horizontal overflow at 390', mobile.overflow)
  expect(mobile.panes.every((width) => width <= 390), 'panes fit the 390 viewport', mobile.panes)
  expect(mobile.bar <= 390, 'toolbar fits the 390 viewport', mobile.bar)
  await shot('compare-390.png')

  ws.close()
} finally {
  child.kill()
  await sleep(200)
  try {
    rmSync(profile, { recursive: true, force: true })
  } catch {}
}
