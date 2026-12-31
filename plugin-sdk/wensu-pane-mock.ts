// Offline fixtures for Wensu panel development. Copy this file and the
// fixtures/ folder next to wensu-pane.ts when you want to render without a host.
//
// This module is dev-only: release plugins should call the real host through
// createPaneClient(). createDevPaneClient() picks the real client when embedded
// and the mock everywhere else.

import {
  PaneError,
  createPaneClient,
  type PaneCallOptions,
  type PaneClient,
  type PaneProgress,
  type PaneTheme,
} from './wensu-pane'
import { gitFixtures } from './fixtures/gitpane'
import { resourceFixtures } from './fixtures/resourcepane'
import { weekFixtures } from './fixtures/weekpane'

export const mockFixtures = {
  git: gitFixtures,
  week: weekFixtures,
  resource: resourceFixtures,
} as const

export interface MockPaneOptions {
  /** Theme returned by ready(). Defaults to neutral light. */
  theme?: PaneTheme
  /** Artificial latency for read calls, so loading states are visible. */
  latencyMs?: number
}

export interface DevPaneOptions extends MockPaneOptions {
  callTimeoutMs?: number
  readyTimeoutMs?: number
}

export type MockPaneClient = PaneClient & {
  setTheme(theme: PaneTheme): void
  setActive(active: boolean): void
}

const DEFAULT_THEME: PaneTheme = { theme: 'neutral', mode: 'light', tokens: {} }

function clone<T>(value: T): T {
  return JSON.parse(JSON.stringify(value)) as T
}

function isEmbedded(): boolean {
  try {
    return typeof window !== 'undefined' && window.parent !== window
  } catch {
    return false
  }
}

function delay(ms: number, signal?: AbortSignal): Promise<void> {
  if (!ms) {
    if (signal?.aborted) return Promise.reject(new PaneError('已取消'))
    return Promise.resolve()
  }
  return new Promise((resolve, reject) => {
    if (signal?.aborted) {
      reject(new PaneError('已取消'))
      return
    }
    let done = false
    const timer = setTimeout(() => {
      done = true
      signal?.removeEventListener('abort', abort)
      resolve()
    }, ms)
    const abort = () => {
      if (done) return
      done = true
      clearTimeout(timer)
      reject(new PaneError('已取消'))
    }
    signal?.addEventListener('abort', abort, { once: true })
  })
}

function fixtureFor(capability: string, method: string, params: Record<string, unknown>): unknown {
  if (capability === 'git.read') {
    switch (method) {
      case 'listRepos':
      case 'summary':
        return gitFixtures.repos
      case 'status':
        return { ...gitFixtures.status, id: String(params.id || gitFixtures.status.id) }
      case 'log':
      case 'commitFiles':
        return method === 'log' ? gitFixtures.commits : gitFixtures.commitFiles
      case 'branches':
        return gitFixtures.branches
      case 'diff':
      case 'commitDiff':
        return {
          ...gitFixtures.diff,
          path: typeof params.path === 'string' ? params.path : gitFixtures.diff.path,
          staged: Boolean(params.staged),
        }
      case 'gitOutput':
        return gitFixtures.action
      case 'pickRepoFolder':
        return gitFixtures.status.path
      case 'addRepo':
        return { ...gitFixtures.status, path: typeof params.path === 'string' ? params.path : gitFixtures.status.path }
      case 'removeRepo':
        return true
      default:
        break
    }
  }

  if (capability === 'git.write') {
    return { ...gitFixtures.action, output: `mock: ${method}` }
  }

  if (capability === 'week.read') {
    switch (method) {
      case 'listRecent':
        return weekFixtures.repo.recent
      case 'inspect':
        return weekFixtures.repo
      case 'pickRepo':
        return weekFixtures.repo.path
      case 'scan': {
        const author = typeof params.author === 'string' ? params.author.trim().toLowerCase() : ''
        if (!author) return weekFixtures.scan
        const commits = weekFixtures.commits.filter(
          (commit) =>
            commit.author.toLowerCase().includes(author) || commit.email.toLowerCase().includes(author),
        )
        return { ...weekFixtures.scan, commits, total: commits.length }
      }
      case 'listReports':
        return [weekFixtures.reportSummary]
      case 'loadReport':
        return weekFixtures.reportRecord
      case 'saveReportDraft':
        return { ...weekFixtures.reportSummary, updatedAt: Math.floor(Date.now() / 1000) }
      case 'deleteReport':
        return true
      default:
        break
    }
  }

  if (capability === 'resource.read') {
    switch (method) {
      case 'snapshot':
        return resourceFixtures.snapshot
      case 'metricsSummary':
        return resourceFixtures.metricSummaries
      case 'metricsRecent':
        return resourceFixtures.metricRuns.slice(0, Number(params.limit) || 200)
      case 'panelSummary':
        return resourceFixtures.panelSummaries
      case 'panelRecent':
        return resourceFixtures.panelRuns.slice(0, Number(params.limit) || 100)
      case 'plugins':
        return resourceFixtures.plugins
      default:
        break
    }
  }

  if (capability === 'resource.write') {
    if (method === 'clear') return { ok: true }
    if (method === 'baseline') return { bootMs: 6, runMs: 0, totalMs: 6 }
    if (method === 'benchmark') {
      const rounds = Number(params.rounds) || 3
      return {
        commands: 2,
        rounds,
        done: 2 * rounds,
        noteId: 'yn-fixture',
        baseline: { bootMs: 6, runMs: 0, totalMs: 6 },
      }
    }
  }

  throw new PaneError(`mock 不支持 ${capability}.${method}`)
}

async function generateWeek(
  options: PaneCallOptions | number,
  latencyMs: number,
): Promise<unknown> {
  const config: PaneCallOptions = typeof options === 'number' ? {} : options
  const signal = config.signal
  const stages: PaneProgress[] = [
    { stage: 'scan', percent: 5, message: '扫描 Git 历史' },
    { stage: 'scan', percent: 30, message: '整理提交证据' },
    { stage: 'prompt', percent: 35, message: '准备提示词' },
    { stage: 'validate', percent: 85, message: '校验周报结构' },
    { stage: 'done', percent: 100, message: '完成' },
  ]
  for (const stage of stages) {
    await delay(Math.max(40, latencyMs), signal)
    config.onProgress?.(stage)
  }
  return clone(weekFixtures.generated)
}

/** Simulates the host pane protocol with stable fixtures. */
export function createMockPaneClient(options: MockPaneOptions = {}): MockPaneClient {
  const latencyMs = options.latencyMs ?? 80
  let theme = options.theme ?? DEFAULT_THEME
  let active = true
  const themeHandlers = new Set<(theme: PaneTheme) => void>()
  const activeHandlers = new Set<(active: boolean) => void>()

  function onTheme(handler: (theme: PaneTheme) => void): () => boolean {
    themeHandlers.add(handler)
    handler(theme)
    return () => themeHandlers.delete(handler)
  }

  function onActive(handler: (active: boolean) => void): () => boolean {
    activeHandlers.add(handler)
    handler(active)
    return () => activeHandlers.delete(handler)
  }

  async function call<T = unknown>(
    capability: string,
    method: string,
    params: Record<string, unknown> = {},
    callOptions: number | PaneCallOptions = {},
  ): Promise<T> {
    const config = typeof callOptions === 'number' ? {} : callOptions
    if (config.signal?.aborted) throw new PaneError('已取消')
    if (capability === 'week.ai' && method === 'generate') {
      return (await generateWeek(callOptions, latencyMs)) as T
    }
    await delay(latencyMs, config.signal)
    return clone(fixtureFor(capability, method, params)) as T
  }

  const local = new Map<string, string>()

  async function storageGet(key: string): Promise<string | null> {
    if (typeof localStorage !== 'undefined') {
      try {
        const stored = localStorage.getItem(`wensu.mock.${key}`)
        if (stored !== null) return stored
      } catch {
        // Fall through to the in-memory map.
      }
    }
    return local.get(key) ?? null
  }

  async function storageSet(key: string, value: string): Promise<void> {
    local.set(key, value)
    if (typeof localStorage !== 'undefined') {
      try {
        localStorage.setItem(`wensu.mock.${key}`, value)
      } catch {
        // In-memory storage still works.
      }
    }
  }

  async function openBrowser(url: string): Promise<void> {
    if (typeof window !== 'undefined') window.open(url, '_blank', 'noopener,noreferrer')
  }

  return {
    ready: () => Promise.resolve(theme),
    markPainted: () => undefined,
    markHydrated: () => undefined,
    close: () => undefined,
    call,
    onTheme,
    onActive,
    setTheme(next: PaneTheme) {
      theme = next
      for (const handler of themeHandlers) handler(next)
    },
    setActive(next: boolean) {
      active = next
      for (const handler of activeHandlers) handler(next)
    },
    storage: { get: storageGet, set: storageSet },
    browser: { open: openBrowser },
  }
}

/** Real host when embedded, mock fixtures when running standalone. */
export function createDevPaneClient(options: DevPaneOptions = {}): PaneClient {
  if (isEmbedded()) {
    return createPaneClient({
      timeoutMs: options.callTimeoutMs,
      readyTimeoutMs: options.readyTimeoutMs,
    })
  }
  return createMockPaneClient(options)
}
