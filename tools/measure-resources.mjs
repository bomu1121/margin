// Resource / plugin-impact probe for a running dev app.
//
// Start the app with WebView2 remote debugging first:
//   $env:WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS='--remote-debugging-port=9222'
//   npm run dev:app
//
// Usage:
//   node tools/measure-resources.mjs
//   node tools/measure-resources.mjs --bench
//   node tools/measure-resources.mjs --clear --bench --recent
//   node tools/measure-resources.mjs --json
//
// Boundaries:
// - CPU is the whole Tauri/WebView2 process tree, not one plugin.
// - "renderer CPU" is the busiest WebView2 renderer delta; Workers share it.
// - Memory deltas include GC and WebView2 cache pressure; treat them as
//   directional, not as a plugin's private heap.
// - Panel CPU/min is a p50 over sessions of at least two seconds; shorter
//   sessions (dev HMR reloads, quick peeks) stay in totals but not in rates.

import { connectCdp, sleep } from './lib/cdp.mjs'

const args = new Set(process.argv.slice(2))
const asJson = args.has('--json')
const withRecent = args.has('--recent')
const clearFirst = args.has('--clear')
const runBench = args.has('--bench')

function formatBytes(bytes) {
  const value = Math.max(0, Number.isFinite(bytes) ? bytes : 0)
  if (value < 1024) return `${Math.round(value)} B`
  if (value < 1024 * 1024) return `${(value / 1024).toFixed(1)} KiB`
  if (value < 1024 * 1024 * 1024) return `${(value / 1024 / 1024).toFixed(1)} MiB`
  return `${(value / 1024 / 1024 / 1024).toFixed(2)} GiB`
}

function formatSignedBytes(bytes) {
  const sign = bytes > 0 ? '+' : bytes < 0 ? '-' : ''
  return `${sign}${formatBytes(Math.abs(bytes))}`
}

function formatMs(ms) {
  const value = Math.max(0, Number.isFinite(ms) ? ms : 0)
  if (value < 1000) return `${Math.round(value)} ms`
  return `${(value / 1000).toFixed(2)} s`
}

function formatPercent(value) {
  return `${Math.max(0, Number.isFinite(value) ? value : 0).toFixed(1)}%`
}

function formatDuration(seconds) {
  const value = Math.max(0, Math.round(seconds))
  const hours = Math.floor(value / 3600)
  const minutes = Math.floor((value % 3600) / 60)
  if (hours > 0) return `${hours}h ${minutes}m`
  return `${minutes}m ${value % 60}s`
}

async function attachResourcePane(cdp) {
  for (let attempt = 0; attempt < 40; attempt += 1) {
    const targets = await cdp.send('Target.getTargets')
    const iframe = targets.targetInfos.find(
      (target) => target.type === 'iframe' && target.url.includes('resourcepane.workbench'),
    )
    if (iframe) {
      const attached = await cdp.send('Target.attachToTarget', {
        targetId: iframe.targetId,
        flatten: true,
      })
      return attached.sessionId
    }
    await sleep(250)
  }
  throw new Error('ResourcePane 插件 iframe 未加载；确认插件已启用并授予 resources:read/write')
}

async function bench(cdp) {
  await cdp.evaluate("location.hash = '#/metrics'")
  const sessionId = await attachResourcePane(cdp)
  const clicked = await cdp.evaluate(`(() => {
    const button = document.querySelector('[data-testid="benchmark"]')
    if (!button || button.disabled) return false
    button.click()
    return true
  })()`, sessionId)
  if (!clicked) throw new Error('找不到可用的“运行基准”按钮；确认有已启用的插件命令')
  for (let attempt = 0; attempt < 360; attempt += 1) {
    await sleep(500)
    const state = await cdp.evaluate(`(() => ({
      label: document.querySelector('[data-testid="benchmark"]')?.innerText || '',
      disabled: document.querySelector('[data-testid="benchmark"]')?.disabled || false,
      notice: document.querySelector('.rp-notice')?.innerText || '',
      error: document.querySelector('.rp-error')?.innerText || '',
    }))()`, sessionId)
    if (state.error) throw new Error(`基准失败：${state.error}`)
    if (!state.disabled && state.notice.includes('基准完成')) return
  }
  throw new Error('基准运行超时')
}

const cdp = await connectCdp()
try {
  if (clearFirst) {
    await cdp.evaluate("window.__TAURI_INTERNALS__.invoke('plugin_metrics_clear')")
  }
  if (runBench) await bench(cdp)

  const data = await cdp.evaluate(`Promise.all([
    window.__TAURI_INTERNALS__.invoke('resource_snapshot', { force: true }),
    window.__TAURI_INTERNALS__.invoke('plugin_metrics_summary'),
    window.__TAURI_INTERNALS__.invoke('plugin_panel_metrics_summary'),
    window.__TAURI_INTERNALS__.invoke('plugin_metrics_recent', { limit: 10 }),
    window.__TAURI_INTERNALS__.invoke('plugin_panel_metrics_recent', { limit: 10 }),
  ]).then(([snapshot, runs, panels, recentRuns, recentPanels]) => ({
    snapshot, runs, panels, recentRuns, recentPanels,
  }))`)
  const capturedAt = new Date().toISOString()

  if (asJson) {
    console.log(JSON.stringify({ capturedAt, ...data }, null, 2))
  } else {
    const { snapshot, runs, panels, recentRuns, recentPanels } = data
    console.log(`文溯资源快照 ${capturedAt}`)
    console.log(
      `CPU 整机 ${formatPercent(snapshot.machineCpuPercent)} / 进程树 ${formatPercent(snapshot.processCpuPercent)} 单核当量 x${snapshot.cpuCount}`,
    )
    console.log(
      `内存 私有 ${formatBytes(snapshot.privateBytes)} / 工作集 ${formatBytes(snapshot.workingSetBytes)}`,
    )
    console.log(
      `磁盘 ${formatBytes(snapshot.readBytesPerSec)}/s 读 + ${formatBytes(snapshot.writtenBytesPerSec)}/s 写`,
    )
    console.log(
      `进程 ${snapshot.processes.length} · 应用 PID ${snapshot.appPid} · 运行 ${formatDuration(snapshot.uptimeSecs)} · 系统 CPU ${formatPercent(snapshot.systemCpuPercent)} · 系统内存 ${formatPercent((snapshot.systemMemoryUsed / Math.max(1, snapshot.systemMemoryTotal)) * 100)}`,
    )
    console.log('\n进程')
    for (const process of snapshot.processes) {
      console.log(
        `${process.role.padEnd(16)} ${String(process.pid).padStart(6)} ${formatPercent(process.cpuPercent).padStart(7)} ${formatMs(process.cpuTimeMs).padStart(9)} ${formatBytes(process.privateBytes).padStart(10)} ${formatBytes(process.workingSetBytes).padStart(10)} ${process.name}`,
      )
    }
    console.log('\n插件命令影响')
    if (!runs.length) console.log('  暂无命令样本')
    for (const run of runs) {
      console.log(
        `  ${run.pluginId}  运行 ${run.runs}  冷启动 p50 ${formatMs(run.bootP50Ms)}  执行 p50/p95 ${formatMs(run.runP50Ms)}/${formatMs(run.runP95Ms)}  树 CPU p50/p95 ${formatMs(run.cpuP50Ms)}/${formatMs(run.cpuP95Ms)}  渲染 CPU p50/p95 ${formatMs(run.rendererCpuP50Ms)}/${formatMs(run.rendererCpuP95Ms)}  内存 p50 ${formatSignedBytes(run.memoryDeltaP50Bytes)}  结果 ${formatBytes(run.resultP50Bytes)}`,
      )
    }
    console.log('\n插件面板会话')
    if (!panels.length) console.log('  暂无面板样本')
    for (const panel of panels) {
      const rate = panel.ratedSessions
        ? `树 CPU ${formatMs(panel.cpuPerMinMs)}/min  渲染 CPU ${formatMs(panel.rendererCpuPerMinMs)}/min`
        : '速率样本不足（无 ≥2s 会话）'
      console.log(
        `  ${panel.pluginId}/${panel.panelId}  会话 ${panel.sessions}（速率 ${panel.ratedSessions}）  加载 p50 ${formatMs(panel.loadP50Ms)}  时长 p50 ${formatMs(panel.durationP50Ms)}  ${rate}  内存 p50 ${formatSignedBytes(panel.memoryDeltaP50Bytes)}`,
      )
    }
    if (withRecent) {
      console.log('\n最近命令运行')
      for (const run of recentRuns) {
        console.log(
          `  ${new Date(run.startedAt).toLocaleTimeString('zh-CN', { hour12: false })} ${run.pluginId}/${run.commandId} ${run.ok ? 'ok' : 'fail'} wall ${formatMs(run.wallMs)} boot ${formatMs(run.workerBootMs)} run ${formatMs(run.runMs)} tree ${formatMs(run.cpuMs)} renderer ${formatMs(run.rendererCpuMs)} mem ${formatSignedBytes(run.memoryDeltaBytes)} result ${formatBytes(run.resultBytes)}`,
        )
      }
      console.log('\n最近面板会话')
      for (const panel of recentPanels) {
        console.log(
          `  ${new Date(panel.openedAt).toLocaleTimeString('zh-CN', { hour12: false })} ${panel.pluginId}/${panel.panelId} ${formatMs(panel.durationMs)} load ${formatMs(panel.loadMs)} tree ${formatMs(panel.cpuMs)} renderer ${formatMs(panel.rendererCpuMs)} mem ${formatSignedBytes(panel.memoryDeltaBytes)}`,
        )
      }
    }
  }
} finally {
  cdp.close()
}
