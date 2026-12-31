import * as api from './api'
import {
  compareVibeFatherNotes,
  isVibeFatherModuleNote,
  vibeFatherConceptCategory,
  vibeFatherConceptStatus,
  vibeFatherNoteKind,
} from './vibefather'
import { measureWorkerBaseline } from './pluginRuntime'
import { library, loadLibrary } from '../stores/library'
import {
  enabledPluginCommands,
  loadPlugins,
  plugins as pluginStore,
  runPlugin,
} from '../stores/plugins'

/**
 * A capability is one host-side API surface a panel may call. The manifest
 * declares capability ids; the host owns the permission set, the method
 * allowlist and the transport. Adding a panel that reuses these ids needs no
 * change in PluginPanelHost.
 */
export interface PanelCallContext {
  /** Stable id shared by the iframe, host and cancellable backend command. */
  runId: string
  signal: AbortSignal
  /** Posts `pane:rpc-progress` to the iframe; percent is 0–100. */
  progress(stage: string, percent: number, message: string): void
}

export interface PanelCapability {
  id: string
  permissions: string[]
  methods: string[]
  /** Long-running capabilities can raise the host watchdog above the default. */
  timeoutMs?: number
  invoke(
    method: string,
    params: Record<string, unknown>,
    context?: PanelCallContext,
  ): Promise<unknown>
  /** Stops backend work when the user cancels or the watchdog fires. */
  cancel?(runId: string): void | Promise<void>
}

const GIT_READ_METHODS = [
  'listRepos',
  'summary',
  'addRepo',
  'removeRepo',
  'status',
  'log',
  'branches',
  'diff',
  'commitFiles',
  'commitDiff',
  'gitOutput',
  'pickRepoFolder',
]

const GIT_WRITE_METHODS = [
  'stage',
  'unstage',
  'stageAll',
  'unstageAll',
  'commit',
  'fetch',
  'pull',
  'gitAction',
]

const WEEK_READ_METHODS = [
  'listRecent',
  'listSelected',
  'saveSelection',
  'getAuthorFilter',
  'saveAuthorFilter',
  'inspect',
  'scan',
  'pickRepo',
  'pickRepos',
  'pickScheduleFiles',
  'listReports',
  'loadReport',
  'saveReportDraft',
  'updateReportMeta',
  'deleteReport',
  'previewScheduleImport',
  'saveScheduleSource',
  'listScheduleSources',
  'getScheduleSource',
  'updateScheduleSource',
  'deleteScheduleSource',
  'createScheduleItem',
  'updateScheduleItem',
  'deleteScheduleItem',
  'listNextWeekPlanCandidates',
]

const WEEK_ARCHIVE_METHODS = ['listFolders', 'saveArchive']

const RESOURCE_READ_METHODS = [
  'snapshot',
  'metricsSummary',
  'metricsRecent',
  'panelSummary',
  'panelRecent',
  'plugins',
]

const RESOURCE_WRITE_METHODS = ['clear', 'baseline', 'benchmark']

const PACK_READ_METHODS = ['projects', 'branches']
const PACK_RUN_METHODS = ['switchBranch', 'build', 'cancel', 'openOutput']
const VIBEFATHER_READ_METHODS = [
  'tutorials',
  'snapshot',
  'imports',
  'importDetail',
  'inspectFolder',
  'logs',
]
const VIBEFATHER_MANAGE_METHODS = [
  'pickFolder',
  'saveProject',
  'deleteProject',
  'saveImport',
  'deleteImport',
]
const VIBEFATHER_RUN_METHODS = ['start', 'stop', 'openPreview', 'openFolder']
const DEPLOY_READ_METHODS = ['targets', 'history', 'productionState']
const DEPLOY_RUN_METHODS = [
  'saveTarget',
  'deleteTarget',
  'probe',
  'deploy',
  'rollback',
  'cancel',
  'productionGatePrepare',
  'productionGateSave',
  'productionGateOpen',
  'productionGateRestore',
  'productionRun',
  'productionResend',
  'productionConfirmUnlock',
  'productionCancel',
]
const WATCH_READ_METHODS = ['state', 'syncStatus', 'previewChromeTabs']
const WATCH_WRITE_METHODS = [
  'importUrls',
  'importChromeTabs',
  'createFolder',
  'renameFolder',
  'deleteFolder',
  'setFolder',
  'reorder',
  'update',
  'delete',
  'autoClassify',
  'open',
  'syncNow',
]

const GROUPFERRY_READ_METHODS = [
  'health',
  'dashboard',
  'systemStatus',
  'clips',
  'assetData',
  'assetsData',
  'avatarsData',
  'drafts',
  'draft',
  'groups',
  'batches',
  'batch',
  'events',
  'batchEvents',
  'agents',
  'harvest',
  'harvestMatches',
]

const GROUPFERRY_WRITE_METHODS = [
  'addTextClip',
  'addImageClip',
  'addImageClips',
  'deleteClip',
  'createDraft',
  'draftFromClips',
  'updateDraft',
  'duplicateDraft',
  'deleteDraft',
  'createGroup',
  'updateGroup',
  'deleteGroup',
  'syncGroups',
  'createBatch',
  'send',
  'startBatch',
  'pauseBatch',
  'resumeBatch',
  'cancelBatch',
  'retryBatch',
  'rebuildBatch',
  'pauseAll',
  'addWatchGroup',
  'updateWatchGroup',
  'deleteWatchGroup',
  'setHarvestEnabled',
  'scanHarvest',
  'hideHarvestImage',
  'keepHarvestImage',
  'harvestToDraft',
]

const GROUPFERRY_RUNNER_METHODS = [
  'runnerInfo',
  'setAllowLive',
  'regenerateToken',
  'loginStatus',
  'loginStart',
  'loginCancel',
  'relayInfo',
  'configureRelay',
  'createPairing',
]

function rpcInt(value: unknown, fallback: number, min: number, max: number): number {
  const parsed = typeof value === 'number' ? value : Number(value)
  if (!Number.isFinite(parsed)) return fallback
  return Math.min(max, Math.max(min, Math.trunc(parsed)))
}

function rpcOptionalInt(value: unknown, min: number, max: number): number | undefined {
  if (value === undefined || value === null || value === '') return undefined
  const parsed = typeof value === 'number' ? value : Number(value)
  if (!Number.isFinite(parsed)) return undefined
  return Math.min(max, Math.max(min, Math.trunc(parsed)))
}

async function resourceRead(method: string, params: Record<string, unknown>): Promise<unknown> {
  switch (method) {
    case 'snapshot':
      return api.resourceSnapshot(params.force === true)
    case 'metricsSummary':
      return api.pluginMetricsSummary(
        rpcOptionalInt(params.since, 0, Number.MAX_SAFE_INTEGER),
        rpcOptionalInt(params.limit, 1, 20_000),
      )
    case 'metricsRecent':
      return api.pluginMetricsRecent(rpcInt(params.limit, 200, 1, 500))
    case 'panelSummary':
      return api.pluginPanelMetricsSummary(
        rpcOptionalInt(params.since, 0, Number.MAX_SAFE_INTEGER),
        rpcOptionalInt(params.limit, 1, 20_000),
      )
    case 'panelRecent':
      return api.pluginPanelMetricsRecent(rpcInt(params.limit, 100, 1, 500))
    case 'plugins': {
      await loadPlugins()
      return pluginStore.items.map((item) => ({
        id: item.id,
        name: item.name,
        version: item.version,
        enabled: item.enabled,
        error: item.error,
        needsPermission: item.needsPermission,
        minAppVersion: item.minAppVersion,
        panels: item.panels.map((panel) => ({
          id: panel.id,
          context: panel.context,
          // This result is posted through `window.postMessage`; Vue's
          // reactive arrays cannot be structurally cloned. Copy the strings
          // so the RPC boundary stays plain JSON data.
          capabilities: [...panel.capabilities],
        })),
      }))
    }
    default:
      throw new Error(`不支持的 resource.read 方法：${method}`)
  }
}

async function resourceWrite(method: string, params: Record<string, unknown>): Promise<unknown> {
  switch (method) {
    case 'clear':
      await api.pluginMetricsClear()
      return { ok: true }
    case 'baseline':
      return measureWorkerBaseline(rpcInt(params.runs, 5, 1, 20))
    case 'benchmark': {
      const rounds = rpcInt(params.rounds, 3, 1, 10)
      await loadPlugins()
      const targets = enabledPluginCommands()
      if (!targets.length) throw new Error('没有已启用的插件命令')
      if (!library.notes.length) await loadLibrary()
      const noteId = typeof params.noteId === 'string' ? params.noteId : ''
      const note = library.notes.find((item) => item.id === noteId) ?? library.notes[0]
      if (!note) throw new Error('没有可用笔记，无法运行插件基准')
      const baseline = await measureWorkerBaseline()
      let done = 0
      for (const target of targets) {
        for (let round = 0; round < rounds; round += 1) {
          try {
            await runPlugin(target.plugin, target.command, {
              noteId: note.id,
              noteTitle: note.title,
            })
          } catch {
            // The failure is already recorded with its error text.
          }
          done += 1
        }
      }
      return { commands: targets.length, rounds, done, noteId: note.id, baseline }
    }
    default:
      throw new Error(`不支持的 resource.write 方法：${method}`)
  }
}

async function vibefatherTutorials(): Promise<unknown> {
  if (!library.notes.length) await loadLibrary()
  const orderCollator = new Intl.Collator('zh-CN', { numeric: true, sensitivity: 'base' })
  return library.notes
    .filter((note) => isVibeFatherModuleNote(note))
    .map((note) => {
      const kind = vibeFatherNoteKind(note.tags)
      return {
        id: note.id,
        title: note.title,
        relPath: note.relPath,
        tags: [...note.tags],
        chars: note.chars,
        mtime: note.mtime,
        date: note.date,
        kind,
        category: kind === 'concept' ? vibeFatherConceptCategory(note.tags) : '',
        status: kind === 'concept' ? vibeFatherConceptStatus(note.tags) : 'ready',
      }
    })
    .sort((left, right) => {
      const rank = (kind: string) =>
        kind === 'map' ? 0 : kind === 'entry' ? 1 : kind === 'guide' ? 2 : 3
      if (rank(left.kind) !== rank(right.kind)) return rank(left.kind) - rank(right.kind)
      if (left.kind === 'concept' && right.kind === 'concept') {
        return compareVibeFatherNotes(left, right)
      }
      return orderCollator.compare(left.title, right.title) || orderCollator.compare(left.relPath, right.relPath)
    })
}

const weekpaneProgressHandlers = new Map<string, (progress: api.WeekpaneProgress) => void>()
let weekpaneProgressReady: Promise<void> | null = null

function ensureWeekpaneProgress(): Promise<void> {
  if (!weekpaneProgressReady) {
    weekpaneProgressReady = api
      .onWeekpaneProgress((progress) => {
        weekpaneProgressHandlers.get(progress.requestId)?.(progress)
      })
      .then(() => undefined)
      .catch(() => {
        // A missing event bridge only disables progress, not the RPC itself.
        weekpaneProgressReady = null
      })
  }
  return weekpaneProgressReady
}

const packrunnerProgressHandlers = new Map<string, (progress: api.PackrunnerProgress) => void>()
let packrunnerProgressReady: Promise<void> | null = null

const deployProgressHandlers = new Map<string, (progress: api.DeployProgress) => void>()
let deployProgressReady: Promise<void> | null = null

function ensurePackrunnerProgress(): Promise<void> {
  if (!packrunnerProgressReady) {
    packrunnerProgressReady = api
      .onPackrunnerProgress((progress) => {
        packrunnerProgressHandlers.get(progress.requestId)?.(progress)
      })
      .then(() => undefined)
      .catch(() => {
        // A missing event bridge only disables live build logs, not the RPC.
        packrunnerProgressReady = null
      })
  }
  return packrunnerProgressReady
}

function ensureDeployProgress(): Promise<void> {
  if (!deployProgressReady) {
    deployProgressReady = api
      .onDeployProgress((progress) => {
        deployProgressHandlers.get(progress.requestId)?.(progress)
      })
      .then(() => undefined)
      .catch(() => {
        deployProgressReady = null
      })
  }
  return deployProgressReady
}

const REGISTRY: Record<string, PanelCapability> = {
  'git.read': {
    id: 'git.read',
    permissions: ['git:read'],
    methods: GIT_READ_METHODS,
    invoke: (method, params) =>
      method === 'pickRepoFolder' ? api.gitpanePickFolder() : api.gitpaneRpc(method, params),
  },
  'git.write': {
    id: 'git.write',
    permissions: ['git:write'],
    methods: GIT_WRITE_METHODS,
    invoke: (method, params) => api.gitpaneRpc(method, params),
  },
  'week.read': {
    id: 'week.read',
    permissions: ['git:read'],
    methods: WEEK_READ_METHODS,
    invoke: (method, params) =>
      method === 'pickRepos'
        ? api.weekpanePickRepos()
        : method === 'pickRepo'
          ? api.weekpanePickRepo()
          : method === 'pickScheduleFiles'
            ? api.weekpanePickScheduleFiles()
          : api.weekpaneRpc(method, params),
  },
  'week.ai': {
    id: 'week.ai',
    permissions: ['git:read', 'ai:use'],
    methods: ['generate'],
    timeoutMs: 300_000,
    invoke: async (method, params, context) => {
      if (!context) return api.weekpaneRpc(method, params)
      await ensureWeekpaneProgress()
      weekpaneProgressHandlers.set(context.runId, (progress) => {
        context.progress(progress.stage, progress.percent, progress.message)
      })
      try {
        return await api.weekpaneRpc(method, params, context.runId)
      } finally {
        weekpaneProgressHandlers.delete(context.runId)
      }
    },
    cancel: (runId) => {
      void api.weekpaneCancel(runId)
    },
  },
  'week.archive': {
    id: 'week.archive',
    permissions: ['git:read', 'notes:write:week'],
    methods: WEEK_ARCHIVE_METHODS,
    invoke: (method, params) => api.weekpaneRpc(method, params),
  },
  'resource.read': {
    id: 'resource.read',
    permissions: ['resources:read'],
    methods: RESOURCE_READ_METHODS,
    invoke: resourceRead,
  },
  'resource.write': {
    id: 'resource.write',
    permissions: ['resources:write'],
    methods: RESOURCE_WRITE_METHODS,
    invoke: resourceWrite,
  },
  'groupferry.read': {
    id: 'groupferry.read',
    permissions: ['groupferry:read'],
    methods: GROUPFERRY_READ_METHODS,
    invoke: (method, params) => api.groupferryRpc(method, params),
  },
  'groupferry.write': {
    id: 'groupferry.write',
    permissions: ['groupferry:write'],
    methods: GROUPFERRY_WRITE_METHODS,
    invoke: (method, params) => api.groupferryRpc(method, params),
  },
  'groupferry.runner': {
    id: 'groupferry.runner',
    permissions: ['groupferry:runner'],
    methods: GROUPFERRY_RUNNER_METHODS,
    invoke: (method, params) => api.groupferryRpc(method, params),
  },
  'pack.read': {
    id: 'pack.read',
    permissions: ['pack:read'],
    methods: PACK_READ_METHODS,
    invoke: (method, params) => api.packrunnerRpc(method, params),
  },
  'pack.run': {
    id: 'pack.run',
    permissions: ['pack:run'],
    methods: PACK_RUN_METHODS,
    timeoutMs: 30 * 60_000,
    invoke: async (method, params, context) => {
      if (method !== 'build' || !context) {
        return api.packrunnerRpc(method, params, context?.runId)
      }
      await ensurePackrunnerProgress()
      packrunnerProgressHandlers.set(context.runId, (progress) => {
        context.progress(progress.stage, progress.percent, progress.message)
      })
      try {
        return await api.packrunnerRpc(method, params, context.runId)
      } finally {
        packrunnerProgressHandlers.delete(context.runId)
      }
    },
    cancel: (runId) => {
      void api.packrunnerCancel(runId)
    },
  },
  'vibefather.read': {
    id: 'vibefather.read',
    permissions: ['vibefather:read'],
    methods: VIBEFATHER_READ_METHODS,
    invoke: (method, params) =>
      method === 'tutorials'
        ? vibefatherTutorials()
        : api.vibefatherRpc(method, params),
  },
  'vibefather.manage': {
    id: 'vibefather.manage',
    permissions: ['vibefather:manage'],
    methods: VIBEFATHER_MANAGE_METHODS,
    invoke: (method, params) =>
      method === 'pickFolder'
        ? api.vibefatherPickFolder()
        : api.vibefatherRpc(method, params),
  },
  'vibefather.run': {
    id: 'vibefather.run',
    permissions: ['vibefather:run'],
    methods: VIBEFATHER_RUN_METHODS,
    invoke: (method, params) => api.vibefatherRpc(method, params),
  },
  'deploy.read': {
    id: 'deploy.read',
    permissions: ['deploy:read'],
    methods: DEPLOY_READ_METHODS,
    invoke: (method, params) => api.deployRpc(method, params),
  },
  'deploy.run': {
    id: 'deploy.run',
    permissions: ['deploy:run'],
    methods: DEPLOY_RUN_METHODS,
    timeoutMs: 15 * 60_000,
    invoke: async (method, params, context) => {
      if (!['deploy', 'rollback', 'productionRun', 'productionResend'].includes(method) || !context) {
        return api.deployRpc(method, params, context?.runId)
      }
      await ensureDeployProgress()
      deployProgressHandlers.set(context.runId, (progress) => {
        context.progress(progress.stage, progress.percent, progress.message)
      })
      try {
        return await api.deployRpc(method, params, context.runId)
      } finally {
        deployProgressHandlers.delete(context.runId)
      }
    },
    cancel: (runId) => {
      void api.deployCancel(runId)
    },
  },
  'watch.read': {
    id: 'watch.read',
    permissions: ['watch:read'],
    methods: WATCH_READ_METHODS,
    invoke: (method, params) =>
      method === 'syncStatus' ? api.syncStatus() : api.watchRpc(method, params),
  },
  'watch.write': {
    id: 'watch.write',
    permissions: ['watch:write'],
    methods: WATCH_WRITE_METHODS,
    timeoutMs: 2 * 60_000,
    invoke: (method, params) =>
      method === 'syncNow' ? api.syncNow() : api.watchRpc(method, params),
  },
}

export const CAPABILITY_IDS = Object.keys(REGISTRY)

export function getCapability(id: unknown): PanelCapability | undefined {
  return typeof id === 'string' ? REGISTRY[id] : undefined
}

export function missingCapabilityPermissions(capability: PanelCapability, granted: string[]): string[] {
  return capability.permissions.filter((permission) => !granted.includes(permission))
}
