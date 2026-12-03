// Regression checks for the Codex-style application shell.
// Prereq: app running with --remote-debugging-port=9222.
// usage: node --no-warnings tools/verify-shell.mjs

import { connectCdp, sleep } from './lib/cdp.mjs'

const cdp = await connectCdp()
const results = []
let failed = false
const storedRailWidth = await cdp.evaluate(`localStorage.getItem('yebian.rail.width.v4')`)
const storedSidebarWidth = await cdp.evaluate(`localStorage.getItem('yebian.shell.sidebar.width')`)
const storedRailCollapsed = await cdp.evaluate(`localStorage.getItem('yebian.rail.collapsed.v2')`)

function check(name, ok, detail = '') {
  results.push({ name, ok, detail })
  if (!ok) failed = true
  console.log(`${ok ? 'PASS' : 'FAIL'}  ${name}${detail ? `  ${detail}` : ''}`)
}

async function waitFor(expression, name, timeout = 5000) {
  const started = Date.now()
  while (Date.now() - started < timeout) {
    if (await cdp.evaluate(expression)) return true
    await sleep(80)
  }
  throw new Error(`timeout waiting for ${name}`)
}

const press = (key, options = {}) => cdp.evaluate(`window.dispatchEvent(new KeyboardEvent('keydown', {
  key: ${JSON.stringify(key)},
  code: ${JSON.stringify(options.code || `Key${key.toUpperCase()}`)},
  ctrlKey: ${Boolean(options.ctrlKey)},
  altKey: ${Boolean(options.altKey)},
  shiftKey: ${Boolean(options.shiftKey)},
  bubbles: true,
  cancelable: true,
}))`)

try {
  // Make the default-width assertion independent of the user's persisted
  // resize state, then restore it before the CDP session closes.
  await cdp.evaluate(`localStorage.setItem('yebian.rail.width.v4', '400'); localStorage.setItem('yebian.shell.sidebar.width', '274'); location.reload()`)
  await waitFor(`!!document.querySelector('.shell-app')`, 'shell after width reset', 8000)
  await cdp.evaluate(`location.hash = '#/note'`)
  await sleep(700)

  const structure = await cdp.evaluate(`(() => {
    const rail = document.querySelector('.shell-rail')
    const nav = [...document.querySelectorAll('.shell-rail-group .shell-rail-item')]
    const settings = [...document.querySelectorAll('.shell-rail .shell-rail-item')]
      .find((button) => button.getAttribute('aria-label') === '设置')
    const rect = rail?.getBoundingClientRect()
    const settingsRect = settings?.getBoundingClientRect()
    return {
      railWidth: rect?.width || 0,
      titlebarHeight: document.querySelector('.shell-titlebar')?.getBoundingClientRect().height || 0,
      sidebarWidth: document.querySelector('.shell-sidebar-inner')?.getBoundingClientRect().width || 0,
      navLabels: nav.map((button) => button.getAttribute('aria-label')),
      hasTitlebar: !!document.querySelector('.shell-titlebar'),
      hasOldTopbar: !!document.querySelector('.topbar'),
      settingsBottom: settingsRect ? Math.round(window.innerHeight - settingsRect.bottom) : null,
      settingsLeft: settingsRect ? Math.round(settingsRect.left) : null,
      railLeft: rect ? Math.round(rect.left) : null,
      windowButtons: document.querySelectorAll('.shell-window-btn').length,
      accountButton: !!document.querySelector('[aria-label="账户与笔记库菜单"]'),
    }
  })()`)
  check('shell-rail-rendered', structure.railWidth >= 40, `${structure.railWidth}px`)
  check('shell-titlebar-height', Math.abs(structure.titlebarHeight - 46) <= 1, `${structure.titlebarHeight}px`)
  check('shell-rail-width', Math.abs(structure.railWidth - 52) <= 1, `${structure.railWidth}px`)
  check('shell-sidebar-width', Math.abs(structure.sidebarWidth - 274) <= 2,
    `${Math.round(structure.sidebarWidth)}px`)
  const duplicateNewButtons = await cdp.evaluate(
    `document.querySelectorAll('.shell-new, .side-new-btn').length`,
  )
  check('new-note-chrome-removed', duplicateNewButtons === 0,
    `${duplicateNewButtons} legacy new-note buttons`)
  check('nav-moved-into-rail',
    JSON.stringify(structure.navLabels) === JSON.stringify(['笔记', '图谱', '标签', '史料', '制作', '插件']),
    structure.navLabels.join(' / '))
  check('old-topbar-gone', structure.hasTitlebar && !structure.hasOldTopbar)
  check('settings-fixed-bottom-left',
    structure.settingsBottom !== null
      && structure.settingsBottom <= 80
      && structure.settingsLeft >= structure.railLeft
      && structure.settingsLeft < structure.railLeft + structure.railWidth,
    `bottom=${structure.settingsBottom}px left=${structure.settingsLeft}`)
  check('custom-window-controls', structure.windowButtons === 3, `${structure.windowButtons} buttons`)
  check('account-menu-entry', structure.accountButton)

  await cdp.evaluate(`document.querySelector('[aria-label="账户与笔记库菜单"]')?.click()`)
  await waitFor(`!!document.querySelector('.shell-account-menu')`, 'account menu open')
  const accountMenu = await cdp.evaluate(`(() => {
    const menu = document.querySelector('.shell-account-menu')
    return {
      items: [...menu.querySelectorAll('button')].map((button) => button.innerText.replace(/\\n/g, ' / ').trim()),
      path: menu.querySelector('.shell-account-copy small')?.getAttribute('title') || '',
    }
  })()`)
  check('account-menu-has-library-actions',
    accountMenu.items.some((item) => item.includes('切换笔记库'))
      && accountMenu.items.some((item) => item.includes('重建索引'))
      && accountMenu.items.some((item) => item.includes('命令面板')),
    accountMenu.items.join(' | '))
  await press('Escape')
  await waitFor(`!document.querySelector('.shell-account-menu')`, 'account menu close')
  check('account-menu-escape', true)

  const noteBeforeGraph = await cdp.evaluate(`location.hash`)
  const crumbBeforeGraph = await cdp.evaluate(
    `[...document.querySelectorAll('.shell-crumb-part')].map((part) => part.textContent.trim()).join(' / ')`,
  )
  await press('2', { ctrlKey: true })
  await waitFor(`location.hash.startsWith('#/graph')`, 'Ctrl+2 graph')
  const graphTheme = await cdp.evaluate(`(() => {
    const view = document.querySelector('.force-view')
    const surface = document.querySelector('.shell-main-frame')
    const hud = document.querySelector('.force-hud')
    return {
      viewBg: view ? getComputedStyle(view).backgroundColor : '',
      surfaceBg: surface ? getComputedStyle(surface).backgroundColor : '',
      hudHeight: hud?.getBoundingClientRect().height || 0,
    }
  })()`)
  check('ctrl-number-navigation', true, 'graph')
  check('graph-uses-shell-surface', graphTheme.viewBg === graphTheme.surfaceBg,
    `${graphTheme.viewBg} / ${graphTheme.surfaceBg}`)
  check('graph-toolbar-height', Math.abs(graphTheme.hudHeight - 52) <= 1,
    `${graphTheme.hudHeight}px`)

  await press('1', { ctrlKey: true })
  await waitFor(`/^#\\/note\\/[^/]+$/.test(location.hash)`, 'Ctrl+1 note with id')
  await sleep(400)
  const noteAfterGraph = await cdp.evaluate(`location.hash`)
  check('ctrl-number-returns-to-note', noteAfterGraph === noteBeforeGraph,
    `${noteBeforeGraph} -> ${noteAfterGraph}`)
  const returnedCrumb = await cdp.evaluate(`[...document.querySelectorAll('.shell-crumb-part')].map((part) => part.textContent.trim()).join(' / ')`)
  check('note-crumb-restored', returnedCrumb === crumbBeforeGraph, `${crumbBeforeGraph} -> ${returnedCrumb}`)

  const beforeCollapse = await cdp.evaluate(`document.querySelector('.shell-app')?.classList.contains('is-sidebar-collapsed')`)
  const collapseSample = await cdp.evaluate(`new Promise((resolve) => {
    const app = document.querySelector('.shell-app')
    window.dispatchEvent(new KeyboardEvent('keydown', {
      key: 'b', code: 'KeyB', ctrlKey: true, bubbles: true, cancelable: true,
    }))
    setTimeout(() => {
      const inner = document.querySelector('.shell-sidebar-inner')
      const style = inner ? getComputedStyle(inner) : null
      resolve({
        collapsed: app.classList.contains('is-sidebar-collapsed'),
        opacity: style ? Number(style.opacity) : -1,
        visibility: style?.visibility || '',
      })
    }, 70)
  })`)
  await waitFor(`document.querySelector('.shell-app')?.classList.contains('is-sidebar-collapsed') !== ${beforeCollapse}`,
    'Ctrl+B sidebar toggle')
  check('sidebar-collapse-fades',
    collapseSample.collapsed === !beforeCollapse
      && collapseSample.opacity > 0
      && collapseSample.opacity < 1
      && collapseSample.visibility === 'visible',
    `opacity=${collapseSample.opacity} visibility=${collapseSample.visibility}`)
  await press('b', { ctrlKey: true })
  await waitFor(`document.querySelector('.shell-app')?.classList.contains('is-sidebar-collapsed') === ${beforeCollapse}`,
    'Ctrl+B sidebar restore')
  check('ctrl-b-sidebar-toggle', true)

  // The rail tooltip sits over the sidebar edge. Its background must be opaque
  // and its viewport rect must not move while the sidebar track animates;
  // otherwise the fading tree text shows through the bubble as a flicker.
  const tipButton = await cdp.evaluate(`(() => {
    const button = [...document.querySelectorAll('.shell-rail-item')]
      .find((item) => item.getAttribute('aria-label') === '插件')
    if (!button) return null
    const rect = button.getBoundingClientRect()
    return { x: rect.x + rect.width / 2, y: rect.y + rect.height / 2 }
  })()`)
  if (tipButton) {
    // Leave the rail first so the hover transition is restarted from zero,
    // then wait past the 320ms tooltip delay plus its 120ms fade.
    await cdp.send('Input.dispatchMouseEvent', {
      type: 'mouseMoved', x: 320, y: 320, buttons: 0,
    })
    await sleep(80)
    await cdp.send('Input.dispatchMouseEvent', {
      type: 'mouseMoved', x: tipButton.x, y: tipButton.y, buttons: 0,
    })
    await sleep(700)
    const readTip = `(() => {
      const button = [...document.querySelectorAll('.shell-rail-item')]
        .find((item) => item.getAttribute('aria-label') === '插件')
      const tip = button?.querySelector('.shell-rail-tip')
      if (!tip) return null
      const rect = tip.getBoundingClientRect()
      const style = getComputedStyle(tip)
      return {
        x: rect.x, y: rect.y, width: rect.width, height: rect.height,
        opacity: Number(style.opacity), background: style.backgroundColor,
        railZ: getComputedStyle(document.querySelector('.shell-rail')).zIndex,
      }
    })()`
    const tipBefore = await cdp.evaluate(readTip)
    const tipCollapsedBefore = await cdp.evaluate(`document.querySelector('.shell-app')?.classList.contains('is-sidebar-collapsed')`)
    await cdp.evaluate(`document.querySelector('.shell-titlebar .shell-icon-btn').click()`)
    await sleep(90)
    const tipMid = await cdp.evaluate(readTip)
    await waitFor(`document.querySelector('.shell-app')?.classList.contains('is-sidebar-collapsed') === ${!tipCollapsedBefore}`,
      'tooltip sidebar toggle')
    await sleep(240)
    const tipAfter = await cdp.evaluate(readTip)
    check('rail-tooltip-opaque',
      tipBefore && /^(rgb|color)\(/.test(tipBefore.background) && !tipBefore.background.includes('/'),
      tipBefore?.background || 'missing')
    check('rail-tooltip-stable-during-sidebar-toggle',
      tipBefore && tipMid && tipAfter
        && Math.abs(tipMid.x - tipBefore.x) <= 0.75
        && Math.abs(tipMid.y - tipBefore.y) <= 0.75
        && Math.abs(tipAfter.x - tipBefore.x) <= 0.75
        && Math.abs(tipAfter.y - tipBefore.y) <= 0.75
        && tipMid.opacity === 1 && tipAfter.opacity === 1,
      JSON.stringify({ before: tipBefore, mid: tipMid, after: tipAfter }))
    await cdp.evaluate(`document.querySelector('.shell-titlebar .shell-icon-btn').click()`)
    await waitFor(`document.querySelector('.shell-app')?.classList.contains('is-sidebar-collapsed') === ${tipCollapsedBefore}`,
      'tooltip sidebar restore')
    await waitFor(`document.querySelector('.shell-sidebar')?.getBoundingClientRect().width > 200`,
      'tooltip sidebar width restore')
    await sleep(260)
    await cdp.send('Input.dispatchMouseEvent', { type: 'mouseMoved', x: 800, y: 500, buttons: 0 })
    await sleep(120)
  } else {
    check('rail-tooltip-opaque', false, 'plugin rail item missing')
    check('rail-tooltip-stable-during-sidebar-toggle', false, 'plugin rail item missing')
  }

  const sidebarResizerWidth = await cdp.evaluate(`Math.round(document.querySelector('.shell-sidebar-resizer')?.getBoundingClientRect().width || 0)`)
  check('sidebar-resizer-hit-area', sidebarResizerWidth === 16, `${sidebarResizerWidth}px`)

  const railWasOpen = await cdp.evaluate(`!document.querySelector('.note-layout')?.classList.contains('rail-collapsed')`)
  if (railWasOpen) {
    await press('r', { ctrlKey: true, altKey: true })
    await waitFor(`document.querySelector('.note-layout')?.classList.contains('rail-collapsed')`, 'close rail first')
  }
  await press('r', { ctrlKey: true, altKey: true })
  await waitFor(`!document.querySelector('.note-layout')?.classList.contains('rail-collapsed')`, 'Ctrl+Alt+R rail open')
  await sleep(320)
  const railActive = await cdp.evaluate(`document.querySelector('.shell-titlebar-right .shell-icon-btn.is-active')?.getAttribute('aria-label') || ''`)
  check('right-rail-shortcut-and-titlebar-state', railActive === '收起页边', railActive)
  const railMotion = await cdp.evaluate(`(() => {
    const rail = document.querySelector('.rail')
    const style = rail ? getComputedStyle(rail) : null
    return {
      width: Math.round(rail?.getBoundingClientRect().width || 0),
      display: style?.display || '',
      transition: style?.transition || '',
      headerHeight: document.querySelector('.rail-top')?.getBoundingClientRect().height || 0,
      activeLabel: document.querySelector('.rail-tabs [aria-selected="true"]')?.textContent.trim() || '',
      tabCount: document.querySelectorAll('.rail-tabs [role="tab"]').length,
    }
  })()`)
  check('right-rail-default-width', Math.abs(railMotion.width - 400) <= 2, `${railMotion.width}px`)
  check('right-rail-collapses-with-motion',
    railMotion.display !== 'none' && railMotion.transition.includes('transform') && railMotion.transition !== 'none',
    railMotion.transition)
  check('right-rail-workspace-header',
    Math.abs(railMotion.headerHeight - 48) <= 1 && railMotion.tabCount >= 4 && railMotion.activeLabel.length > 0,
    `${railMotion.headerHeight}px / ${railMotion.tabCount} tabs / ${railMotion.activeLabel}`)

  const railWidthBeforeKey = railMotion.width
  await cdp.evaluate(`document.querySelector('.rail-resizer')?.dispatchEvent(new KeyboardEvent('keydown', {
    key: 'ArrowRight', code: 'ArrowRight', shiftKey: true, bubbles: true, cancelable: true,
  }))`)
  await sleep(120)
  const railWidthAfterKey = await cdp.evaluate(`Math.round(document.querySelector('.rail')?.getBoundingClientRect().width || 0)`)
  check('right-rail-keyboard-resize', Math.abs((railWidthBeforeKey - railWidthAfterKey) - 32) <= 2,
    `${railWidthBeforeKey}px -> ${railWidthAfterKey}px`)
  const railResizerWidth = await cdp.evaluate(`Math.round(document.querySelector('.rail-resizer')?.getBoundingClientRect().width || 0)`)
  check('right-rail-resizer-hit-area', railResizerWidth === 16, `${railResizerWidth}px`)
  await cdp.evaluate(`document.querySelector('.rail-resizer')?.dispatchEvent(new KeyboardEvent('keydown', {
    key: 'Home', code: 'Home', bubbles: true, cancelable: true,
  }))`)
  await sleep(120)
  const railCloseSample = await cdp.evaluate(`new Promise((resolve) => {
    window.dispatchEvent(new KeyboardEvent('keydown', {
      key: 'Escape', code: 'Escape', bubbles: true, cancelable: true,
    }))
    setTimeout(() => {
      const rail = document.querySelector('.rail')
      const style = rail ? getComputedStyle(rail) : null
      resolve({
        opacity: style ? Number(style.opacity) : -1,
        width: Math.round(rail?.getBoundingClientRect().width || 0),
      })
    }, 80)
  })`)
  await waitFor(`document.querySelector('.note-layout')?.classList.contains('rail-collapsed')`, 'Escape rail close')
  check('escape-closes-right-rail', true)
  check('right-rail-collapse-fades',
    railCloseSample.opacity > 0 && railCloseSample.opacity < 1
      && railCloseSample.width > 0 && railCloseSample.width < 400,
    `opacity=${railCloseSample.opacity} width=${railCloseSample.width}px`)

  await press('k', { ctrlKey: true })
  await waitFor(`!!document.querySelector('.cp-panel')`, 'Ctrl+K command palette')
  const focused = await cdp.evaluate(`document.activeElement?.getAttribute('placeholder') || ''`)
  check('ctrl-k-opens-command-palette', focused === '搜索笔记，或输入命令…', focused)
  await cdp.evaluate(`(() => {
    const input = document.querySelector('.cp-search input')
    const setter = Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, 'value').set
    setter.call(input, '设置')
    input.dispatchEvent(new Event('input', { bubbles: true }))
  })()`)
  await sleep(220)
  const paletteQuery = await cdp.evaluate(`(() => ({
    first: document.querySelector('.cp-row')?.innerText.replace(/\\n/g, ' / ') || '',
    count: document.querySelectorAll('.cp-row').length,
  }))()`)
  check('command-palette-filters', paletteQuery.first.includes('设置') && paletteQuery.count > 0,
    paletteQuery.first || `${paletteQuery.count} rows`)
  // Enter must run the keyboard-highlighted command even when the pointer is
  // resting over a row. Row hover is pointermove-driven for this reason.
  await cdp.evaluate(`document.querySelector('.cp-search input')?.dispatchEvent(new KeyboardEvent('keydown', {
    key: 'Enter', code: 'Enter', bubbles: true, cancelable: true,
  }))`)
  await waitFor(`location.hash.startsWith('#/settings')`, 'command palette executes settings')
  const settingsHash = await cdp.evaluate(`location.hash`)
  check('command-palette-runs-command', true, settingsHash)
  await press('1', { ctrlKey: true })
  await waitFor(`location.hash.startsWith('#/note')`, 'return from palette command')
  await press('k', { ctrlKey: true })
  await waitFor(`!!document.querySelector('.cp-panel')`, 'command palette reopen')
  await press('Escape')
  await waitFor(`!document.querySelector('.cp-panel')`, 'Escape command palette')
  check('command-palette-escape', true)

  const crumb = await cdp.evaluate(`(() => {
    const buttons = [...document.querySelectorAll('.shell-crumbs button')]
    return buttons.length ? { count: buttons.length, label: buttons[buttons.length - 1].textContent.trim() } : null
  })()`)
  if (crumb) {
    await cdp.evaluate(`[...document.querySelectorAll('.shell-crumbs button')].at(-1).click()`)
    await sleep(250)
    const context = await cdp.evaluate(`document.querySelector('.side-context-path')?.textContent.replace(/\\s+/g, ' ').trim() || ''`)
    check('breadcrumb-reveals-folder', context.includes(crumb.label), context)
  } else {
    check('breadcrumb-reveals-folder', false, 'no folder crumb on current note')
  }

  await cdp.evaluate(`document.querySelector('.shell-app')?.classList.contains('is-sidebar-collapsed') && window.dispatchEvent(new KeyboardEvent('keydown', { key: 'b', ctrlKey: true, bubbles: true }))`)
  await sleep(220)
  await cdp.send('Emulation.setDeviceMetricsOverride', { width: 1040, height: 760, deviceScaleFactor: 1, mobile: false })
  await sleep(350)
  await press('r', { ctrlKey: true, altKey: true })
  await waitFor(`!document.querySelector('.note-layout')?.classList.contains('rail-collapsed')`, 'narrow rail open')
  await sleep(350)
  const narrow = await cdp.evaluate(`({
    sidebarCollapsed: document.querySelector('.shell-app')?.classList.contains('is-sidebar-collapsed'),
    overlay: document.querySelector('.note-layout')?.classList.contains('is-rail-overlay'),
    railWidth: Math.round(document.querySelector('.rail')?.getBoundingClientRect().width || 0),
    docWidth: Math.round(document.querySelector('.doc-scroll')?.getBoundingClientRect().width || 0),
    scrim: !!document.querySelector('.rail-scrim'),
  })`)
  check('narrow-rail-becomes-overlay', narrow.overlay && narrow.scrim, JSON.stringify(narrow))
  check('narrow-rail-keeps-file-tree', !narrow.sidebarCollapsed, JSON.stringify(narrow))
  check('narrow-rail-has-readable-width', narrow.railWidth >= 340, `${narrow.railWidth}px`)
  check('narrow-document-remains-readable', narrow.docWidth >= 560, `${narrow.docWidth}px`)

  await press('r', { ctrlKey: true, altKey: true })
  await waitFor(`document.querySelector('.note-layout')?.classList.contains('rail-collapsed')`, 'narrow rail close')
  await sleep(150)
  const kept = await cdp.evaluate(`!document.querySelector('.shell-app')?.classList.contains('is-sidebar-collapsed')`)
  check('narrow-rail-keeps-file-tree-after-close', kept)

  await press('r', { ctrlKey: true, altKey: true })
  await waitFor(`!document.querySelector('.note-layout')?.classList.contains('rail-collapsed')`, 'narrow rail reopen')
  await sleep(320)
  await press('b', { ctrlKey: true })
  await sleep(200)
  await press('r', { ctrlKey: true, altKey: true })
  await waitFor(`document.querySelector('.note-layout')?.classList.contains('rail-collapsed')`, 'narrow rail close after manual sidebar')
  await sleep(150)
  const manual = await cdp.evaluate(`document.querySelector('.shell-app')?.classList.contains('is-sidebar-collapsed')`)
  check('manual-sidebar-toggle-wins', manual)
  await press('b', { ctrlKey: true })
  await sleep(200)
  await cdp.send('Emulation.clearDeviceMetricsOverride')
  await sleep(300)

  await press(',', { ctrlKey: true })
  await waitFor(`location.hash.startsWith('#/settings')`, 'Ctrl+, settings')
  check('ctrl-comma-settings', true)
  await press('1', { ctrlKey: true })
  await waitFor(`location.hash.startsWith('#/note')`, 'return from settings')
  check('settings-keeps-shell', true)
} finally {
  await cdp.send('Emulation.clearDeviceMetricsOverride').catch(() => {})
  await cdp.evaluate(storedRailWidth === null
    ? `localStorage.removeItem('yebian.rail.width.v4')`
    : `localStorage.setItem('yebian.rail.width.v4', ${JSON.stringify(storedRailWidth)})`).catch(() => {})
  await cdp.evaluate(storedSidebarWidth === null
    ? `localStorage.removeItem('yebian.shell.sidebar.width')`
    : `localStorage.setItem('yebian.shell.sidebar.width', ${JSON.stringify(storedSidebarWidth)})`).catch(() => {})
  await cdp.evaluate(storedRailCollapsed === null
    ? `localStorage.removeItem('yebian.rail.collapsed.v2')`
    : `localStorage.setItem('yebian.rail.collapsed.v2', ${JSON.stringify(storedRailCollapsed)})`).catch(() => {})
  // The assertions resize both panels through the UI; restoring localStorage
  // alone leaves the live Vue state at the test width until the next reload.
  const liveWidths = await cdp.evaluate(`({
    sidebar: Math.round(document.querySelector('.shell-sidebar')?.getBoundingClientRect().width || 0),
    rail: Math.round(document.querySelector('.rail')?.getBoundingClientRect().width || 0),
    railCollapsed: document.querySelector('.note-layout')?.classList.contains('rail-collapsed') ?? null,
  })`).catch(() => null)
  const expectedSidebar = Number(storedSidebarWidth || 274)
  const expectedRail = Number(storedRailWidth || 400)
  const expectedCollapsed = storedRailCollapsed === '1'
  if (liveWidths && (
    Math.abs(liveWidths.sidebar - expectedSidebar) > 2
    || (liveWidths.railCollapsed !== null && liveWidths.railCollapsed !== expectedCollapsed)
    || (liveWidths.railCollapsed === false && Math.abs(liveWidths.rail - expectedRail) > 2)
  )) {
    await cdp.evaluate(`location.reload()`).catch(() => {})
    await sleep(700)
  }
  cdp.close()
}

const passed = results.filter((item) => item.ok).length
console.log(`\n${passed}/${results.length} checks passed`)
console.log(JSON.stringify({ results }, null, 2))
process.exit(failed ? 1 : 0)
