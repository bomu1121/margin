// Regression checks for the Codex-style application shell.
// Prereq: app running with --remote-debugging-port=9222.
// usage: node --no-warnings tools/verify-shell.mjs

import { connectCdp, sleep } from './lib/cdp.mjs'

const cdp = await connectCdp()
const results = []
let failed = false
const storedRailWidth = await cdp.evaluate(`localStorage.getItem('yebian.rail.width.v4')`)
const storedSidebarWidth = await cdp.evaluate(`localStorage.getItem('yebian.shell.sidebar.width')`)
const storedSidebarCollapsed = await cdp.evaluate(`localStorage.getItem('yebian.shell.sidebar.collapsed')`)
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
  await cdp.evaluate(`localStorage.setItem('yebian.rail.width.v4', '400'); localStorage.setItem('yebian.shell.sidebar.width', '274'); localStorage.setItem('yebian.shell.sidebar.collapsed', '0'); location.reload()`)
  await waitFor(`!!document.querySelector('.shell-app')`, 'shell after width reset', 8000)
  await cdp.evaluate(`location.hash = '#/note'`)
  await waitFor(
    `!!document.querySelector('.shell-app:not(.no-sidebar) .shell-brand')`,
    'note sidebar after route switch',
    8000,
  )
  await sleep(700)
  // An HTML note renders without the right rail. The checks below need the
  // standard markdown layout, so walk a few visible tree rows if the last
  // opened note happens to be an HTML page.
  if (await cdp.evaluate(`!!document.querySelector('.html-note-mode')`)) {
    await cdp.evaluate(`(async () => {
      const rows = [...document.querySelectorAll('.tree-scroll .note-row')].slice(0, 12)
      for (const row of rows) {
        row.click()
        await new Promise((resolve) => setTimeout(resolve, 260))
        if (!document.querySelector('.html-note-mode')) return
      }
    })()`)
    await sleep(400)
  }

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
  const expectedCoreNav = ['笔记', '图谱', '标签', '史料', '制作', '插件', 'VibeFather 学习', '资源', '常用']
  const coreNavLabels = structure.navLabels.slice(0, expectedCoreNav.length)
  check('nav-moved-into-rail',
    JSON.stringify(coreNavLabels) === JSON.stringify(expectedCoreNav),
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

  const headerIcon = await cdp.evaluate(`(() => {
    const button = document.querySelector('.shell-brand')
    if (!button) return null
    const svg = button.querySelector('svg.brand-mark')
    return {
      icons: button.querySelectorAll('svg').length,
      text: button.textContent.trim(),
      label: button.getAttribute('aria-label'),
      expanded: button.getAttribute('aria-expanded'),
      size: Number(svg?.getAttribute('width')),
      variant: svg?.classList.contains('is-simple') ? 'simple' : svg?.classList.contains('is-badge') ? 'badge' : '',
      mode: document.documentElement.dataset.mode,
      separateToggle: !!document.querySelector('.shell-titlebar-left > .shell-icon-btn'),
      logoLeft: !!document.querySelector('.shell-rail .shell-logo'),
    }
  })()`)
  check('header-icon-is-sole-sidebar-toggle',
    Boolean(headerIcon)
      && headerIcon.icons === 1
      && headerIcon.text === ''
      && headerIcon.label === '收起侧栏'
      && headerIcon.expanded === 'true'
      && headerIcon.size >= 24
      && !headerIcon.separateToggle
      && headerIcon.logoLeft === false,
    JSON.stringify(headerIcon))
  check('header-icon-matches-theme',
    headerIcon?.variant === (headerIcon?.mode === 'dark' ? 'badge' : 'simple'),
    `${headerIcon?.mode}:${headerIcon?.variant}`)
  await cdp.evaluate(`document.querySelector('.shell-brand').click()`)
  await waitFor(`document.querySelector('.shell-app')?.classList.contains('is-sidebar-collapsed')`, 'header icon collapses sidebar')
  const collapsedHeaderIcon = await cdp.evaluate(`(() => {
    const button = document.querySelector('.shell-brand')
    return { label: button?.getAttribute('aria-label'), expanded: button?.getAttribute('aria-expanded') }
  })()`)
  check('header-icon-collapses-sidebar',
    collapsedHeaderIcon.label === '展开侧栏' && collapsedHeaderIcon.expanded === 'false',
    JSON.stringify(collapsedHeaderIcon))
  await cdp.evaluate(`document.querySelector('.shell-brand').click()`)
  await waitFor(`!document.querySelector('.shell-app')?.classList.contains('is-sidebar-collapsed')`, 'header icon restores sidebar')
  await waitFor(`!document.querySelector('.shell-app')?.classList.contains('is-sidebar-animating')`, 'sidebar restore settles')
  check('header-icon-restores-sidebar', true)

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
  const noSidebarBrand = await cdp.evaluate(`(() => {
    const app = document.querySelector('.shell-app')
    const button = document.querySelector('.shell-brand')
    return {
      noSidebar: app?.classList.contains('no-sidebar'),
      icons: button?.querySelectorAll('svg').length || 0,
      text: button?.textContent.trim() || '',
      label: button?.getAttribute('aria-label'),
      expanded: button?.getAttribute('aria-expanded') ?? null,
      crumbs: [...document.querySelectorAll('.shell-crumb-part')].map((part) => part.textContent.trim()),
    }
  })()`)
  check('brand-icon-stays-without-sidebar',
    noSidebarBrand.noSidebar
      && noSidebarBrand.icons === 1
      && noSidebarBrand.text === ''
      && noSidebarBrand.label === '回到笔记'
      && noSidebarBrand.expanded === null
      && !noSidebarBrand.crumbs.includes('文溯'),
    JSON.stringify(noSidebarBrand))
  await cdp.evaluate(`document.querySelector('.shell-brand').click()`)
  await waitFor(`location.hash.startsWith('#/note')`, 'brand returns to note from sidebarless route')
  check('brand-icon-returns-to-note-without-sidebar', true)

  await press('8', { ctrlKey: true })
  await waitFor(`location.hash.startsWith('#/common')`, 'Ctrl+8 common')
  await waitFor(
    `!!document.querySelector('.plugin-workbench-view .plugin-panel-iframe')`,
    'CommonPages workbench',
  )
  const commonViewReady = await cdp.evaluate(
    `!!document.querySelector('.plugin-workbench-view .plugin-panel-iframe')`,
  )
  check('ctrl-8-common-navigation', commonViewReady, await cdp.evaluate(`location.hash`))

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
    await cdp.evaluate(`document.querySelector('.shell-brand').click()`)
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
    await cdp.evaluate(`document.querySelector('.shell-brand').click()`)
    await waitFor(`document.querySelector('.shell-app')?.classList.contains('is-sidebar-collapsed') === ${tipCollapsedBefore}`,
      'tooltip sidebar restore')
    await waitFor(`document.querySelector('.shell-sidebar')?.getBoundingClientRect().width > 200`,
      'tooltip sidebar width restore')
    await sleep(260)
    await cdp.send('Input.dispatchMouseEvent', { type: 'mouseMoved', x: 800, y: 500, buttons: 0 })
    await sleep(120)

    // Clicking a rail item should dismiss its tooltip even though the pointer
    // is still over the button. Re-entering the button must show it again.
    const activeTipButton = await cdp.evaluate(`(() => {
      const button = document.querySelector('.shell-rail-item[aria-current="page"]')
      if (!button) return null
      const rect = button.getBoundingClientRect()
      return { x: rect.x + rect.width / 2, y: rect.y + rect.height / 2 }
    })()`)
    if (activeTipButton) {
      const readOpacity = `Number(getComputedStyle(
        document.querySelector('.shell-rail-item[aria-current="page"] .shell-rail-tip')
      ).opacity)`
      await cdp.send('Input.dispatchMouseEvent', {
        type: 'mouseMoved', x: activeTipButton.x, y: activeTipButton.y, buttons: 0,
      })
      await sleep(700)
      const hoveredOpacity = await cdp.evaluate(readOpacity)
      await cdp.send('Input.dispatchMouseEvent', {
        type: 'mousePressed', x: activeTipButton.x, y: activeTipButton.y,
        button: 'left', buttons: 1, clickCount: 1,
      })
      await cdp.send('Input.dispatchMouseEvent', {
        type: 'mouseReleased', x: activeTipButton.x, y: activeTipButton.y,
        button: 'left', buttons: 0, clickCount: 1,
      })
      await sleep(200)
      const clickedOpacity = await cdp.evaluate(readOpacity)
      await cdp.send('Input.dispatchMouseEvent', { type: 'mouseMoved', x: 800, y: 500, buttons: 0 })
      await sleep(80)
      await cdp.send('Input.dispatchMouseEvent', {
        type: 'mouseMoved', x: activeTipButton.x, y: activeTipButton.y, buttons: 0,
      })
      await sleep(700)
      const rehoverOpacity = await cdp.evaluate(readOpacity)
      check('rail-tooltip-clears-on-click-and-requires-rehover',
        hoveredOpacity === 1 && clickedOpacity === 0 && rehoverOpacity === 1,
        `hover=${hoveredOpacity} click=${clickedOpacity} rehover=${rehoverOpacity}`)
    } else {
      check('rail-tooltip-clears-on-click-and-requires-rehover', false, 'active rail item missing')
    }
  } else {
    check('rail-tooltip-opaque', false, 'plugin rail item missing')
    check('rail-tooltip-stable-during-sidebar-toggle', false, 'plugin rail item missing')
    check('rail-tooltip-clears-on-click-and-requires-rehover', false, 'plugin rail item missing')
  }

  const sidebarResizerWidth = await cdp.evaluate(`Math.round(document.querySelector('.shell-sidebar-resizer')?.getBoundingClientRect().width || 0)`)
  check('sidebar-resizer-hit-area', sidebarResizerWidth === 16, `${sidebarResizerWidth}px`)

  // The collapse animation must not leak into a live drag: the line is placed
  // immediately, so an animated track leaves the surface edge behind it.
  const resizeTrack = await cdp.evaluate(`(async () => {
    const resizer = document.querySelector('.shell-sidebar-resizer')
    const sidebar = document.querySelector('.shell-sidebar')
    const inner = document.querySelector('.shell-sidebar-inner')
    if (!resizer || !sidebar || !inner) return null
    const start = inner.getBoundingClientRect().width
    const rect = resizer.getBoundingClientRect()
    const x = rect.left + rect.width / 2
    const y = rect.top + 80
    resizer.dispatchEvent(new PointerEvent('pointerdown', {
      bubbles: true, clientX: x, clientY: y, pointerId: 7, button: 0,
    }))
    const samples = []
    for (let step = 1; step <= 4; step += 1) {
      window.dispatchEvent(new PointerEvent('pointermove', {
        bubbles: true, clientX: x + step * 12, clientY: y, pointerId: 7,
      }))
      await new Promise((resolve) => requestAnimationFrame(resolve))
      const sidebarRect = sidebar.getBoundingClientRect()
      const resizerRect = resizer.getBoundingClientRect()
      samples.push({
        track: sidebarRect.width,
        inner: inner.getBoundingClientRect().width,
        gap: (resizerRect.left + resizerRect.width / 2) - sidebarRect.right,
      })
    }
    window.dispatchEvent(new PointerEvent('pointerup', {
      bubbles: true, clientX: x + 48, clientY: y, pointerId: 7,
    }))
    resizer.dispatchEvent(new MouseEvent('dblclick', { bubbles: true }))
    await new Promise((resolve) => setTimeout(resolve, 40))
    return { start, samples }
  })()`)
  check('sidebar-resize-tracks-divider',
    Boolean(resizeTrack) && resizeTrack.samples.every((sample) =>
      Math.abs(sample.track - sample.inner) <= 1 && Math.abs(sample.gap) <= 0.75),
    resizeTrack
      ? resizeTrack.samples.map((sample) => `${Math.round(sample.track)}/${Math.round(sample.inner)}/${sample.gap.toFixed(2)}`).join(' ')
      : 'resizer missing')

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
      topButtonCount: document.querySelectorAll('.rail-top button').length,
      topCollapseCount: document.querySelectorAll('.rail-top .rail-collapse').length,
    }
  })()`)
  check('right-rail-default-width', Math.abs(railMotion.width - 400) <= 2, `${railMotion.width}px`)
  check('right-rail-collapses-with-motion',
    railMotion.display !== 'none' && railMotion.transition.includes('transform') && railMotion.transition !== 'none',
    railMotion.transition)
  check('right-rail-workspace-header',
    Math.abs(railMotion.headerHeight - 48) <= 1 && railMotion.tabCount >= 4 && railMotion.activeLabel.length > 0,
    `${railMotion.headerHeight}px / ${railMotion.tabCount} tabs / ${railMotion.activeLabel}`)
  check('right-rail-single-collapse',
    railMotion.topButtonCount === railMotion.tabCount && railMotion.topCollapseCount === 0,
    `${railMotion.topButtonCount} buttons / ${railMotion.tabCount} tabs / ${railMotion.topCollapseCount} in-rail collapse`)

  const railWidthBeforeKey = railMotion.width
  await cdp.evaluate(`document.querySelector('.rail-resizer')?.dispatchEvent(new KeyboardEvent('keydown', {
    key: 'ArrowRight', code: 'ArrowRight', shiftKey: true, bubbles: true, cancelable: true,
  }))`)
  // .note-layout transitions grid-template-columns over 180ms; sample after
  // the transition instead of catching a half-resized 372px frame.
  await sleep(320)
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
    // P348 removed the duplicate "当前位置" block. A shell breadcrumb now
    // reveals the folder directly in the tree, so assert that the matching
    // row exists and is scrolled into view instead of reading a sidebar copy.
    const reveal = await cdp.evaluate(`(() => {
      const wanted = ${JSON.stringify(crumb.label)}
      const rows = [...document.querySelectorAll('.side-scroll .folder-row[data-folder]')]
      // Prefer the row that received focus. Virtual rows can be swapped while
      // the tree expands, so fall back to the row whose label matches the crumb.
      const row = document.activeElement?.closest?.('.folder-row') ||
        rows.find((r) => r.querySelector('.tree-name')?.textContent.trim() === wanted)
      const sc = document.querySelector('.side-scroll')
      if (!row || !sc) return { found: false }
      const r = row.getBoundingClientRect()
      const s = sc.getBoundingClientRect()
      return {
        found: true,
        focused: document.activeElement === row,
        // focus() can be undone when Vue swaps the virtual row node during the
        // reveal; the durable contract is that this row is the tree tab stop.
        tabstop: row.getAttribute('tabindex') === '0',
        visible: r.top >= s.top - 1 && r.bottom <= s.bottom + 1,
        label: row.querySelector('.tree-name')?.textContent.trim() || '',
      }
    })()`)
    check(
      'breadcrumb-reveals-folder',
      reveal.found && reveal.visible && (reveal.focused || reveal.tabstop) && reveal.label.includes(crumb.label),
      JSON.stringify(reveal),
    )
    const sideContexts = await cdp.evaluate(`document.querySelectorAll('.side-context').length`)
    check('sidebar-context-removed', sideContexts === 0, `${sideContexts} blocks`)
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

  // Clicking a note that is already on screen only changes the selection; it
  // must not scroll/centre the tree (Codex keeps the list still).
  const treeClick = await cdp.evaluate(`(async () => {
    const scroller = document.querySelector('.tree-scroll')
    const rows = [...document.querySelectorAll('.tree-scroll .note-row')]
    if (!scroller || rows.length < 3) return null
    const view = scroller.getBoundingClientRect()
    const candidates = rows.filter((row) => {
      const rect = row.getBoundingClientRect()
      return rect.top >= view.top + 60 && rect.bottom <= view.bottom - 20
    })
    const target = candidates[Math.floor(candidates.length / 2)]
    if (!target) return null
    const hashBefore = location.hash
    const scrollBefore = scroller.scrollTop
    const topBefore = target.getBoundingClientRect().top
    target.click()
    await new Promise((resolve) => setTimeout(resolve, 450))
    const active = document.querySelector('.tree-scroll .note-row.is-active')
    const result = {
      scrollBefore: Math.round(scrollBefore),
      scrollAfter: Math.round(scroller.scrollTop),
      topBefore: Math.round(topBefore),
      topAfter: active ? Math.round(active.getBoundingClientRect().top) : null,
      sameRow: active === target,
    }
    location.hash = hashBefore
    await new Promise((resolve) => setTimeout(resolve, 450))
    return result
  })()`)
  check('sidebar-click-keeps-scroll',
    Boolean(treeClick)
      && treeClick.sameRow
      && Math.abs(treeClick.scrollAfter - treeClick.scrollBefore) <= 1
      && treeClick.topAfter !== null
      && Math.abs(treeClick.topAfter - treeClick.topBefore) <= 1,
    treeClick ? JSON.stringify(treeClick) : 'no visible note rows')

  await press(',', { ctrlKey: true })
  await waitFor(`location.hash.startsWith('#/settings')`, 'Ctrl+, settings')
  check('ctrl-comma-settings', true)
  await press('1', { ctrlKey: true })
  await waitFor(`location.hash.startsWith('#/note')`, 'return from settings')
  check('settings-keeps-shell', true)

  // Rail buttons used to carry both a native title and the custom tooltip, so
  // hovering produced two bubbles. The custom bubble is the only source now.
  const duplicateRailTitles = await cdp.evaluate(`[
    ...document.querySelectorAll('.shell-rail .shell-rail-item')
  ].filter((element) => element.querySelector('.shell-rail-tip') && element.hasAttribute('title'))
    .map((element) => element.getAttribute('aria-label'))`)
  check('rail-tooltip-single-source', duplicateRailTitles.length === 0,
    duplicateRailTitles.join(' / ') || 'no native titles')

  await cdp.evaluate(`document.querySelector('.shell-rail-sync').click()`)
  await waitFor(`!!document.querySelector('.shell-sync-popover')`, 'sync popover open')
  await waitFor(`(() => {
    const text = document.querySelector('.shell-sync-popover')?.innerText || ''
    return text && !text.includes('读取中') && !text.includes('正在读取同步状态')
  })()`, 'sync popover status loaded')
  const syncPopover = await cdp.evaluate(`(() => {
    const popover = document.querySelector('.shell-sync-popover')
    const rect = popover.getBoundingClientRect()
    return {
      text: popover.innerText,
      expanded: document.querySelector('.shell-rail-sync')?.getAttribute('aria-expanded'),
      passwordInputs: popover.querySelectorAll('input[type="password"]').length,
      withinViewport: rect.left >= 0 && rect.top >= 0 && rect.bottom <= window.innerHeight + 1,
      primary: popover.querySelector('.shell-sync-primary')?.innerText || '',
      secondary: [...popover.querySelectorAll('.shell-sync-secondary button')].map((button) => button.innerText),
    }
  })()`)
  check('sync-popover-open', syncPopover.expanded === 'true', syncPopover.expanded || 'missing')
  check('sync-popover-has-status-layers',
    syncPopover.text.includes('已跟踪项')
      && syncPopover.text.includes('自动拉取')
      && syncPopover.text.includes('连接')
      && syncPopover.text.includes('Token'),
    syncPopover.text.replace(/\n+/g, ' | ').slice(0, 220))
  check('sync-popover-has-actions',
    (syncPopover.primary.includes('立即同步')
      || syncPopover.primary.includes('正在同步')
      || syncPopover.primary.includes('去配置'))
      && syncPopover.secondary.some((label) => label.includes('重新体检'))
      && syncPopover.secondary.some((label) => label.includes('同步设置')),
    `${syncPopover.primary} / ${syncPopover.secondary.join(' / ')}`)
  check('sync-popover-never-renders-token', syncPopover.passwordInputs === 0)
  check('sync-popover-fits-viewport', syncPopover.withinViewport)

  await press('Escape')
  await waitFor(`!document.querySelector('.shell-sync-popover')`, 'sync popover escape')
  check('sync-popover-escape', true)

  await cdp.evaluate(`document.querySelector('.shell-rail-sync').click()`)
  await waitFor(`!!document.querySelector('.shell-sync-popover')`, 'sync popover reopen')
  await cdp.evaluate(`document.querySelector('.shell-main').dispatchEvent(new PointerEvent('pointerdown', { bubbles: true }))`)
  await waitFor(`!document.querySelector('.shell-sync-popover')`, 'sync popover outside close')
  check('sync-popover-outside-close', true)
} finally {
  await cdp.send('Emulation.clearDeviceMetricsOverride').catch(() => {})
  await cdp.evaluate(storedRailWidth === null
    ? `localStorage.removeItem('yebian.rail.width.v4')`
    : `localStorage.setItem('yebian.rail.width.v4', ${JSON.stringify(storedRailWidth)})`).catch(() => {})
  await cdp.evaluate(storedSidebarWidth === null
    ? `localStorage.removeItem('yebian.shell.sidebar.width')`
    : `localStorage.setItem('yebian.shell.sidebar.width', ${JSON.stringify(storedSidebarWidth)})`).catch(() => {})
  await cdp.evaluate(storedSidebarCollapsed === null
    ? `localStorage.removeItem('yebian.shell.sidebar.collapsed')`
    : `localStorage.setItem('yebian.shell.sidebar.collapsed', ${JSON.stringify(storedSidebarCollapsed)})`).catch(() => {})
  await cdp.evaluate(storedRailCollapsed === null
    ? `localStorage.removeItem('yebian.rail.collapsed.v2')`
    : `localStorage.setItem('yebian.rail.collapsed.v2', ${JSON.stringify(storedRailCollapsed)})`).catch(() => {})
  // The assertions resize both panels through the UI; restoring localStorage
  // alone leaves the live Vue state at the test width until the next reload.
  const liveWidths = await cdp.evaluate(`({
    sidebar: Math.round(document.querySelector('.shell-sidebar')?.getBoundingClientRect().width || 0),
    sidebarCollapsed: document.querySelector('.shell-app')?.classList.contains('is-sidebar-collapsed') ?? null,
    rail: Math.round(document.querySelector('.rail')?.getBoundingClientRect().width || 0),
    railCollapsed: document.querySelector('.note-layout')?.classList.contains('rail-collapsed') ?? null,
  })`).catch(() => null)
  const expectedSidebar = Number(storedSidebarWidth || 274)
  const expectedSidebarCollapsed = storedSidebarCollapsed === '1'
  const expectedRail = Number(storedRailWidth || 400)
  const expectedCollapsed = storedRailCollapsed === '1'
  if (liveWidths && (
    liveWidths.sidebarCollapsed !== expectedSidebarCollapsed
    || (liveWidths.sidebarCollapsed === false && Math.abs(liveWidths.sidebar - expectedSidebar) > 2)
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
