// Regression checks for the rebuilt settings surface.
// Prereq: app running with --remote-debugging-port=9222.
// usage: node --no-warnings tools/verify-settings.mjs

import { connectCdp, sleep } from './lib/cdp.mjs'

const cdp = await connectCdp()
const results = []
let failed = false

function check(name, ok, detail = '') {
  results.push({ name, ok, detail })
  if (!ok) failed = true
  console.log(`${ok ? 'PASS' : 'FAIL'}  ${name}${detail ? `  ${detail}` : ''}`)
}

async function go(hash, wait = 420) {
  await cdp.evaluate(`location.hash = ${JSON.stringify(hash)}`)
  await sleep(wait)
}

async function readSettings() {
  return cdp.evaluate(`(() => ({
    hash: location.hash,
    h1: document.querySelector('.settings-section-head h1')?.textContent?.trim() || '',
    title: document.querySelector('.settings-nav-title')?.textContent?.trim() || '',
    nav: [...document.querySelectorAll('.settings-nav-item')].map((item) => item.textContent.trim()),
    groups: [...document.querySelectorAll('.settings-nav-group')].map((item) => item.textContent.trim()),
    tabs: [...document.querySelectorAll('.settings-tab')].map((item) => item.textContent.trim()),
    activeTab: document.querySelector('.settings-tab.is-active')?.textContent?.trim() || '',
    planning: document.querySelector('.settings-page')?.innerText.includes('规划中') ?? false,
    switches: document.querySelectorAll('.settings-switch').length,
    themeRows: document.querySelectorAll('.settings-theme-row').length,
    checkedThemes: document.querySelectorAll('.settings-theme-row[aria-checked="true"]').length,
  }))()`)
}

const originalHash = await cdp.evaluate(`location.hash`)

try {
  await go('#/settings', 600)
  const home = await readSettings()
  check('settings-default-route', home.hash === '#/settings/appearance', home.hash)
  check('settings-title', home.title === '设置', home.title)
  check('settings-nine-primary-sections', home.nav.length === 9, `${home.nav.length}: ${home.nav.join(' / ')}`)
  check('settings-four-groups',
    JSON.stringify(home.groups) === JSON.stringify(['通用', '制作', '连接', '应用信息']),
    home.groups.join(' / '))
  check('settings-no-planning-placeholder', !home.planning)
  check('settings-appearance-page', home.h1 === '外观', home.h1)
  check('settings-appearance-themes', home.themeRows === 4 && home.checkedThemes === 1,
    `${home.themeRows} rows / ${home.checkedThemes} checked`)

  const targets = [
    ['阅读', '#/settings/reading', '阅读'],
    ['快捷键', '#/settings/shortcuts', '快捷键'],
    ['存储', '#/settings/storage', '存储'],
    ['默认任务', '#/settings/studio', '默认任务'],
    ['模型与检索', '#/settings/models?tab=ai', '模型与检索'],
    ['自动化', '#/settings/automation?tab=auto', '自动化'],
    ['账号与连接', '#/settings/connections?tab=bili', '账号与连接'],
    ['关于', '#/settings/about', '关于'],
  ]
  for (const [label, hash, title] of targets) {
    await cdp.evaluate(`(() => {
      const item = [...document.querySelectorAll('.settings-nav-item')].find((node) => node.textContent.trim() === ${JSON.stringify(label)})
      item?.click()
    })()`)
    await sleep(320)
    const state = await readSettings()
    check(`settings-nav-${label}`, state.hash === hash && state.h1 === title, `${state.hash} / ${state.h1}`)
  }

  await go('#/settings/models?tab=ai')
  const modelPage = await readSettings()
  check('settings-model-tabs', modelPage.tabs.length === 6 && modelPage.activeTab === 'AI 模型',
    modelPage.tabs.join(' / '))
  await cdp.evaluate(`(() => {
    const tab = [...document.querySelectorAll('.settings-tab')].find((node) => node.textContent.trim() === '术语校正')
    tab?.click()
  })()`)
  await sleep(360)
  const glossaryPage = await readSettings()
  check('settings-tab-switch', glossaryPage.hash === '#/settings/models?tab=glossary' && glossaryPage.activeTab === '术语校正',
    `${glossaryPage.hash} / ${glossaryPage.activeTab}`)
  check('settings-glossary-flat-rows', await cdp.evaluate(`document.querySelectorAll('.glossary-head-row').length === 1 && document.querySelectorAll('.glossary-row').length > 0`))

  const scrolled = await cdp.evaluate(`(() => {
    const scroll = document.querySelector('.settings-scroll')
    if (!scroll) return -1
    // Force overflow so the check does not depend on term count or window height.
    scroll.dataset.testHeight = scroll.style.height
    scroll.dataset.testFlex = scroll.style.flex
    scroll.style.flex = 'none'
    scroll.style.height = '360px'
    scroll.scrollTop = 120
    return scroll.scrollTop
  })()`)
  await cdp.evaluate(`(() => {
    const item = [...document.querySelectorAll('.settings-nav-item')].find((node) => node.textContent.trim() === '自动化')
    item?.click()
  })()`)
  await sleep(420)
  const resetTop = await cdp.evaluate(`document.querySelector('.settings-scroll')?.scrollTop ?? -1`)
  await cdp.evaluate(`(() => {
    const scroll = document.querySelector('.settings-scroll')
    if (!scroll || scroll.dataset.testHeight === undefined) return
    scroll.style.height = scroll.dataset.testHeight
    scroll.style.flex = scroll.dataset.testFlex || ''
    delete scroll.dataset.testHeight
    delete scroll.dataset.testFlex
  })()`)
  check('settings-switch-resets-scroll', scrolled > 0 && resetTop === 0, `${scrolled} -> ${resetTop}`)

  await go('#/settings/appearance')
  await cdp.evaluate(`(() => {
    const input = document.querySelector('.settings-search input')
    input.value = '同步'
    input.dispatchEvent(new Event('input', { bubbles: true }))
  })()`)
  await sleep(260)
  const search = await cdp.evaluate(`(() => ({
    count: document.querySelectorAll('.settings-result').length,
    paths: [...document.querySelectorAll('.settings-result-path')].map((node) => node.textContent.trim()),
    titles: [...document.querySelectorAll('.settings-result-title')].map((node) => node.textContent.trim()),
    navGroups: document.querySelectorAll('.settings-nav-group').length,
  }))()`)
  check('settings-search-sync-results', search.count > 0 && search.paths.every((path) => path.includes('账号与连接')),
    `${search.count} results: ${search.paths.join(' | ')}`)
  check('settings-search-excludes-model-category', !search.paths.some((path) => path.includes('模型与检索')),
    search.paths.join(' | '))
  await cdp.evaluate(`(() => {
    const input = document.querySelector('.settings-search input')
    input.value = ''
    input.dispatchEvent(new Event('input', { bubbles: true }))
  })()`)
  await sleep(220)

  await go('#/settings/connections?tab=bili')
  const bili = await cdp.evaluate(`(() => ({
    accountRow: document.querySelectorAll('.settings-account-row').length,
    scopeItems: document.querySelectorAll('.settings-scope-list > div').length,
    legacyCard: document.querySelectorAll('.prod-account-card').length,
  }))()`)
  check('settings-bili-row-layout', bili.accountRow === 1 && bili.scopeItems === 3 && bili.legacyCard === 0,
    `${bili.accountRow} row / ${bili.scopeItems} scope / ${bili.legacyCard} legacy`)

  await go('#/settings/automation?tab=auto')
  const auto = await readSettings()
  check('settings-automation-switches', auto.switches === 4, `${auto.switches} switches`)
  await go('#/settings/automation?tab=notify')
  const notify = await readSettings()
  check('settings-notify-switches', notify.switches === 2, `${notify.switches} switches`)

  await go('#/settings/models?tab=rag')
  check('settings-rag-switch-row', await cdp.evaluate(`document.querySelectorAll('.settings-toggle-row .settings-switch').length === 1`))
  await go('#/settings/models?tab=visual')
  check('settings-visual-switch-row', await cdp.evaluate(`document.querySelectorAll('.settings-toggle-row .settings-switch').length === 1`))

  await go('#/settings/connections?tab=mcp')
  const mcp = await cdp.evaluate(`(() => ({
    textarea: document.querySelectorAll('textarea.settings-code').length,
    hasServers: (document.querySelector('textarea.settings-code')?.value || '').includes('servers'),
    riskDetails: document.querySelectorAll('.settings-note-disclosure').length,
  }))()`)
  check('settings-mcp-editor', mcp.textarea === 1 && mcp.hasServers && mcp.riskDetails === 1,
    JSON.stringify(mcp))

  const aliases = [
    ['#/settings/ai', '#/settings/models?tab=ai'],
    ['#/settings/sync', '#/settings/connections?tab=sync'],
    ['#/settings/data', '#/settings/storage'],
    ['#/settings/make', '#/settings/studio'],
  ]
  for (const [from, to] of aliases) {
    await go(from, 500)
    const hash = await cdp.evaluate(`location.hash`)
    check(`settings-alias-${from.replace('#/settings/', '')}`, hash === to, `${from} -> ${hash}`)
  }

  await cdp.send('Emulation.setDeviceMetricsOverride', { width: 700, height: 900, deviceScaleFactor: 1, mobile: false })
  await sleep(420)
  const narrow = await cdp.evaluate(`(() => {
    const select = document.querySelector('.settings-mobile-select')
    const nav = document.querySelector('.settings-nav')
    return {
      display: select ? getComputedStyle(select).display : 'missing',
      options: select ? select.options.length : 0,
      navDisplay: nav ? getComputedStyle(nav).display : 'missing',
    }
  })()`)
  check('settings-narrow-mobile-select', narrow.display !== 'none' && narrow.options === 9 && narrow.navDisplay === 'none',
    JSON.stringify(narrow))
  await cdp.send('Emulation.clearDeviceMetricsOverride')

  await go('#/settings/storage')
  const storage = await cdp.evaluate(`(() => ({
    stats: document.querySelectorAll('.settings-stat-grid > div').length,
    clears: [...document.querySelectorAll('.settings-row-copy b')].filter((node) => node.textContent.includes('清理')).length,
    legacyUsage: document.querySelectorAll('.prod-usage-card, .prod-account-card').length,
  }))()`)
  check('settings-storage-complete', storage.stats === 8 && storage.clears === 3 && storage.legacyUsage === 0,
    JSON.stringify(storage))

  if (originalHash) await go(originalHash, 260)
} catch (error) {
  failed = true
  console.error('ERROR', error)
} finally {
  try {
    await cdp.send('Emulation.clearDeviceMetricsOverride')
  } catch {}
  cdp.close()
}

const passed = results.filter((result) => result.ok).length
console.log(`\n${passed}/${results.length} checks passed`)
if (failed) process.exit(1)
