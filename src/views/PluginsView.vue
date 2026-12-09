// 插件管理器：列表负责识别与状态，详情负责介绍、入口、权限与维护。
// 默认选中上次选择或第一个可见插件，不再偏向任何内置插件。
<script setup lang="ts">
import { computed, nextTick, onBeforeUnmount, onMounted, reactive, ref, watch } from 'vue'
import { useRouter } from 'vue-router'
import {
  Check,
  ChevronLeft,
  ChevronRight,
  CircleAlert,
  Download,
  FolderOpen,
  Github,
  Globe,
  LoaderCircle,
  MoreHorizontal,
  PackagePlus,
  PanelTop,
  Puzzle,
  RefreshCw,
  RotateCcw,
  Scale,
  Search,
  ShieldCheck,
  Store,
  Trash2,
  Upload,
  X,
  Zap,
} from 'lucide-vue-next'

import * as api from '../lib/api'
import { formatBytes } from '../lib/production'
import { formatCatalogDate } from '../lib/pluginCatalog'
import PluginPanelHost from '../components/PluginPanelHost.vue'
import {
  installExamplePlugins,
  loadPlugins,
  plugins,
  savePluginSettings,
  setPluginEnabled,
  uninstallPlugin,
} from '../stores/plugins'
import type {
  PluginAuditEvent,
  PluginCatalog,
  PluginCatalogEntry,
  PluginInfo,
  PluginInstallResult,
  PluginPanel,
  PluginSetting,
  PluginUpdateStatus,
} from '../types'

type FilterKey = 'all' | 'enabled' | 'attention' | 'updates' | 'panels'
type Surface = 'installed' | 'market'
type Tone = 'on' | 'warn' | 'bad' | 'off'
type PermissionChange = {
  pluginId: string
  name: string
  from: string
  to: string
  added: string[]
  removed: string[]
  needsGrant: boolean
}
type PanelPreview = { plugin: PluginInfo; panel: PluginPanel }
type WorkbenchEntry = { path: string; navLabel: string; actionLabel: string }

const SELECTED_KEY = 'wensu.plugins.selected'
const LEGACY_EXAMPLE_IDS = new Set([
  'example.word-count',
  'example.heading-audit',
  'example.link-audit',
])
const router = useRouter()
const OPENABLE_PANEL_CONTEXTS = new Set([
  'workbench',
  'git-workbench',
  'weekly-workbench',
  'resource-workbench',
  'commonpages-workbench',
])

const notice = ref('')
const actionError = ref('')
const busy = ref('')
const drafts = reactive<Record<string, Record<string, unknown>>>({})
const uninstallArmed = ref('')
const removeStorageOnUninstall = ref(false)
const pendingDowngrade = ref<{ path: string; message: string } | null>(null)
const pendingPermissionChange = ref<PermissionChange | null>(null)
const query = ref('')
const filter = ref<FilterKey>('all')
const surface = ref<Surface>('installed')
const catalog = ref<PluginCatalog | null>(null)
const catalogStatus = ref<'idle' | 'loading' | 'ready' | 'error'>('idle')
const catalogError = ref('')
const catalogQuery = ref('')
const catalogCategory = ref('all')
const catalogSelectedId = ref('')
const selectedId = ref(window.localStorage.getItem(SELECTED_KEY) || '')
const assets = reactive<Record<string, { icon: string; screenshots: string[] }>>({})
const shotIndexes = reactive<Record<string, number>>({})
const updateStatuses = reactive<Record<string, PluginUpdateStatus>>({})
const panelPreview = ref<PanelPreview | null>(null)
const moreMenu = ref<HTMLDetailsElement | null>(null)
const auditEvents = ref<PluginAuditEvent[]>([])
const auditStatus = ref<'idle' | 'loading' | 'ready' | 'error'>('idle')
const auditError = ref('')
const auditClearing = ref(false)
let noticeTimer = 0
let auditRequest = 0

const permissionLabels: Record<string, string> = {
  'notes:read': '读取笔记正文（旧权限）',
  'notes:read:current': '读取当前笔记正文',
  'notes:read:all': '读取其他笔记（逐次确认）',
  'git:read': '读取本机 Git 仓库',
  'git:write': '暂存、提交与同步代码',
  'ai:use': '使用当前 AI 模型（计入用量）',
  'browser:open': '在页边浏览器打开 http/https 链接',
  'storage:readwrite': '保存插件的本机私有数据',
  'favicon:read': '读取常用页站点的图标',
  'resources:read': '读取本机进程树与插件性能样本',
  'resources:write': '运行性能基准并清空性能样本',
  'pack:read': '读取固定项目的分支与 dist 状态',
  'pack:run': '切换分支、按固定 Node 版本打包并生成 dist.zip',
  'deploy:read': '读取 SSH 部署目标与部署历史',
  'deploy:run': '保存部署目标、读取主机指纹并向服务器发布 dist.zip',
}

const permissionDetails: Record<string, string> = {
  'notes:read': '旧版权限，等同 notes:read:all：可读取其他笔记，但每次读取当前笔记以外的内容都会先弹一次一次性确认。',
  'notes:read:current': '只能读取当前打开的这篇笔记；请求其他笔记会被宿主拒绝，不会弹确认。',
  'notes:read:all': '可读取任意笔记，但每次读取当前笔记以外的内容都会先弹一次一次性确认；确认只对那一次调用有效。',
  'git:read': '读取本机 Git 仓库的分支、提交与差异。',
  'git:write': '暂存、提交、拉取与推送代码。',
  'ai:use': '调用当前模型完成插件任务，会消耗你的模型用量。',
  'browser:open': '请求宿主在页边浏览器打开 http/https 链接。',
  'storage:readwrite': '读写该插件按插件隔离的本机存储，最多 1 MiB，不参与同步。',
  'favicon:read': '访问收藏网址并读取站点图标；只返回小尺寸图片，不抓正文，也不把网页内容交给插件。',
  'resources:read': '读取本机进程树与插件性能样本。',
  'resources:write': '运行性能基准并清空已有性能样本。',
  'pack:read': '读取打包台固定项目的当前分支、未提交改动和 dist 内容。',
  'pack:run': '在固定项目里切换本地分支，按固定 Node 版本执行预设的 npm 打包脚本（可构建前清理），整理 dist 并生成 dist.zip；不开放任意命令或任意目录。',
  'deploy:read': '读取打包台保存的 SSH 部署目标和发布历史；不返回已保存的密码或私钥口令。',
  'deploy:run': '保存/删除部署目标、握手读取 SSH 主机指纹、通过 SFTP 上传固定项目的 dist.zip，并支持取消、回滚和可选发布后脚本；不接受任意本地路径、任意 ZIP 或任意 shell。',
}

function permissionLabel(permission: string): string {
  if (permission.startsWith('network:')) {
    const host = permission.slice('network:'.length)
    return host === '*' ? '联网到任意域名' : `联网到 ${host}`
  }
  return permissionLabels[permission] ?? permission
}

function permissionDetail(permission: string): string {
  if (permission.startsWith('network:')) {
    const host = permission.slice('network:'.length)
    return host === '*'
      ? '允许插件面板访问任意 HTTPS/WSS 地址（连接、图片与媒体）；仍然不能加载远程脚本。'
      : `允许插件面板访问 ${host} 的 HTTPS/WSS 连接、图片与媒体；其他域名被拦截，远程脚本仍不允许加载。`
  }
  return permissionDetails[permission] ?? '按插件声明使用这项能力；只在授权后生效。'
}

function permissionMissing(plugin: PluginInfo, permission: string): boolean {
  return plugin.enabled && !plugin.grantedPermissions.includes(permission)
}

function permissionState(plugin: PluginInfo, permission: string): string {
  if (plugin.grantedPermissions.includes(permission)) {
    return plugin.enabled ? '已授权' : '已授权（停用中）'
  }
  return plugin.enabled ? '缺少授权' : '启用时授权'
}

function panelOpenable(panel: PluginPanel): boolean {
  return OPENABLE_PANEL_CONTEXTS.has(panel.context || '')
}

function workbenchEntry(plugin: PluginInfo): WorkbenchEntry | null {
  if (plugin.id === 'gitpane.workbench') {
    return { path: '/gitpane', navLabel: 'GitPane', actionLabel: '打开 GitPane' }
  }
  if (plugin.id === 'weekpane.workbench') {
    return { path: '/weekpane', navLabel: 'WeekPane', actionLabel: '打开 WeekPane' }
  }
  if (plugin.id === 'groupferry.pane') {
    return { path: '/groupferry', navLabel: '群渡', actionLabel: '打开群渡' }
  }
  if (plugin.id === 'resourcepane.workbench') {
    return { path: '/metrics', navLabel: '资源', actionLabel: '打开资源监控' }
  }
  if (plugin.id === 'commonpages.workbench') {
    return { path: '/common', navLabel: '常用', actionLabel: '打开常用页' }
  }
  if (plugin.id === 'packrunner.workbench') {
    return { path: '/pack', navLabel: '打包', actionLabel: '打开打包台' }
  }
  return null
}

function workspacePanel(panel: PluginPanel): boolean {
  return (panel.context || '').includes('workbench')
}

function panelActionLabel(plugin: PluginInfo, panel: PluginPanel): string {
  if (!workspacePanel(panel)) return '打开面板'
  return workbenchEntry(plugin)?.actionLabel || '打开工作区'
}

function panelKindLabel(panel: PluginPanel): string {
  return workspacePanel(panel) ? '工作区' : '面板'
}

function openActionLabel(plugin: PluginInfo): string {
  const panel = plugin.panels.find(panelOpenable)
  return panel ? panelActionLabel(plugin, panel) : '打开面板'
}

function panelEntryText(plugin: PluginInfo, panel: PluginPanel): string {
  const entry = workbenchEntry(plugin)
  const ready = plugin.enabled && !plugin.needsPermission
  if (entry) {
    return ready
      ? `从左侧轨道的「${entry.navLabel}」入口或这里进入独立工作区。`
      : `启用后可从左侧轨道的「${entry.navLabel}」入口或这里进入独立工作区。`
  }
  if (panel.context === 'historical-map') {
    return ready
      ? '在能识别年代的历史笔记里，标题下方会直接出现「打开地图」主操作。'
      : '启用后，在能识别年代的历史笔记里，标题下方会出现「打开地图」主操作。'
  }
  if (panelOpenable(panel)) {
    if (workspacePanel(panel)) return '在插件页直接打开工作区；关闭用标题栏按钮或 Esc。'
    return panel.fields.length
      ? '在插件页直接打开，填写参数后加载。'
      : '在插件页直接打开；关闭用标题栏按钮或 Esc。'
  }
  return '由插件命令打开。'
}

function commandEntryText(command: PluginInfo['commands'][number]): string {
  if (command.primary && command.when === 'history') {
    return '只在能识别年代的历史笔记里显示，位于标题下方的主操作区。'
  }
  if (command.primary) return '在笔记标题下方的主操作区直接显示。'
  if (command.when === 'history') {
    return '只在历史笔记里出现；打开标题下方的「更多」菜单运行。'
  }
  return '打开笔记标题下方的「更多」菜单运行。'
}

function settingsDraft(plugin: PluginInfo): Record<string, unknown> {
  if (!drafts[plugin.id]) drafts[plugin.id] = { ...(plugin.settingsValues || {}) }
  return drafts[plugin.id]
}

function resetDraft(plugin: PluginInfo): void {
  drafts[plugin.id] = { ...(plugin.settingsValues || {}) }
}

function isDirty(plugin: PluginInfo): boolean {
  return JSON.stringify(settingsDraft(plugin)) !== JSON.stringify(plugin.settingsValues || {})
}

function flash(message: string): void {
  notice.value = message
  window.clearTimeout(noticeTimer)
  noticeTimer = window.setTimeout(() => {
    if (notice.value === message) notice.value = ''
  }, 2800)
}

function pluginStatus(plugin: PluginInfo): { label: string; tone: Tone } {
  if (plugin.error) return { label: '加载失败', tone: 'bad' }
  if (plugin.needsPermission) return { label: '待授权', tone: 'warn' }
  if (plugin.enabled) return { label: '已启用', tone: 'on' }
  return { label: '已停用', tone: 'off' }
}

function needsAttention(plugin: PluginInfo): boolean {
  const update = updateFor(plugin)
  return (
    Boolean(plugin.error) ||
    plugin.needsPermission ||
    Boolean(update?.updateAvailable && !update.compatible)
  )
}

function toggleLabel(plugin: PluginInfo): string {
  if (plugin.error) return '加载失败'
  if (plugin.enabled && !plugin.needsPermission) return '停用'
  return plugin.needsPermission ? '授权并启用' : '启用'
}

function compareVersion(left: string, right: string): number {
  const parse = (value: string) => value.split('.').map((part) => Number.parseInt(part, 10) || 0)
  const a = parse(left)
  const b = parse(right)
  for (let index = 0; index < 3; index += 1) {
    const x = a[index] ?? 0
    const y = b[index] ?? 0
    if (x !== y) return x > y ? 1 : -1
  }
  return 0
}

function rollbackLabel(plugin: PluginInfo): string {
  const verb = compareVersion(plugin.previousVersion, plugin.version) > 0 ? '切回' : '回滚到'
  return `${verb} v${plugin.previousVersion}`
}

function updateFor(plugin: PluginInfo): PluginUpdateStatus | undefined {
  return updateStatuses[plugin.id]
}

function updateTone(plugin: PluginInfo): string {
  const status = updateFor(plugin)
  if (!status) return ''
  if (status.error || (status.updateAvailable && !status.compatible)) return 'is-warn'
  if (status.updateAvailable) return 'is-new'
  return 'is-current'
}

function updateShortLabel(plugin: PluginInfo): string {
  const status = updateFor(plugin)
  if (!status) return ''
  if (status.error) return '更新源不可用'
  if (status.updateAvailable && !status.compatible) return `需文溯 ${status.minAppVersion}`
  if (status.updateAvailable) return '可更新'
  return ''
}

function updateDetailLabel(plugin: PluginInfo): string {
  const status = updateFor(plugin)
  if (!status) return ''
  if (status.error) return '更新源不可用'
  if (status.updateAvailable && !status.compatible) {
    return `v${status.latestVersion} 需要文溯 ${status.minAppVersion}`
  }
  if (status.updateAvailable) return `可更新至 v${status.latestVersion}`
  return `已是最新 v${status.currentVersion}`
}

function updateSourceHost(source: string): string {
  try {
    return new URL(source).host
  } catch {
    return source
  }
}

function pruneUpdateStatuses(): void {
  for (const status of Object.values(updateStatuses)) {
    const plugin = plugins.items.find((item) => item.id === status.id)
    if (!plugin || plugin.version !== status.currentVersion || plugin.registry !== status.source) {
      delete updateStatuses[status.id]
    }
  }
}

function isLegacyExample(plugin: PluginInfo): boolean {
  return LEGACY_EXAMPLE_IDS.has(plugin.id)
}

function avatarTone(plugin: PluginInfo): string {
  let hash = 0
  for (const char of plugin.id) hash = (hash * 31 + (char.codePointAt(0) || 0)) >>> 0
  return `is-tone-${hash % 5}`
}

function pluginInitial(plugin: PluginInfo): string {
  return Array.from(plugin.name.trim())[0] || '?'
}

function pluginKind(plugin: PluginInfo): string {
  const workspace = Boolean(workbenchEntry(plugin)) && plugin.panels.some(workspacePanel)
  if (plugin.commands.length && workspace) return '命令 + 工作区'
  if (plugin.commands.length && plugin.panels.length) return '命令 + 面板'
  if (plugin.commands.length) return '命令'
  if (workspace) return '工作区'
  if (plugin.panels.length) return '面板'
  return '插件'
}

async function resolveAsset(plugin: PluginInfo, value: string): Promise<string> {
  try {
    return (await api.pluginSiteUrl(plugin.id, value)) || ''
  } catch {
    return ''
  }
}

async function resolveAssets(): Promise<void> {
  for (const plugin of plugins.items) {
    const icon = plugin.icon ? await resolveAsset(plugin, plugin.icon) : ''
    const screenshots: string[] = []
    for (const shot of plugin.screenshots) {
      const url = await resolveAsset(plugin, shot)
      if (url) screenshots.push(url)
    }
    assets[plugin.id] = { icon, screenshots }
    const current = shotIndexes[plugin.id] || 0
    shotIndexes[plugin.id] = Math.max(0, Math.min(current, screenshots.length - 1))
  }
}

function iconFailed(id: string): void {
  if (assets[id]) assets[id].icon = ''
}

function shotFailed(id: string, index: number): void {
  const entry = assets[id]
  if (!entry || !entry.screenshots[index]) return
  entry.screenshots.splice(index, 1)
  shotIndexes[id] = Math.max(0, Math.min(shotIndexes[id] || 0, entry.screenshots.length - 1))
}

const selected = computed(() => plugins.items.find((plugin) => plugin.id === selectedId.value) || null)
const selectedShots = computed(() => {
  const plugin = selected.value
  return plugin ? assets[plugin.id]?.screenshots || [] : []
})
const activeShotIndex = computed(() => {
  const plugin = selected.value
  if (!plugin) return 0
  const index = shotIndexes[plugin.id] || 0
  return Math.min(index, Math.max(0, selectedShots.value.length - 1))
})
const selectedUpdate = computed(() => (selected.value ? updateFor(selected.value) : undefined))

function stepShot(delta: number): void {
  const plugin = selected.value
  if (!plugin || selectedShots.value.length < 2) return
  shotIndexes[plugin.id] = (activeShotIndex.value + delta + selectedShots.value.length) % selectedShots.value.length
}

function setShot(index: number): void {
  const plugin = selected.value
  if (!plugin) return
  shotIndexes[plugin.id] = index
}

const catalogPlugins = computed(() => plugins.items.filter((plugin) => !isLegacyExample(plugin)))
const activePlugins = computed(() =>
  catalogPlugins.value.filter((plugin) => plugin.enabled && !plugin.error && !plugin.needsPermission),
)
const enabledCount = computed(() => activePlugins.value.length)
const commandCount = computed(() =>
  catalogPlugins.value.reduce((sum, plugin) => sum + plugin.commands.length, 0),
)
const panelCount = computed(() =>
  catalogPlugins.value.reduce((sum, plugin) => sum + plugin.panels.length, 0),
)
const workspacePanelCount = computed(() =>
  catalogPlugins.value
    .filter((plugin) => workbenchEntry(plugin))
    .reduce((sum, plugin) => sum + plugin.panels.filter(workspacePanel).length, 0),
)
const regularPanelCount = computed(() => Math.max(0, panelCount.value - workspacePanelCount.value))
const updateAvailableCount = computed(
  () =>
    Object.values(updateStatuses).filter(
      (status) =>
        catalogPlugins.value.some((plugin) => plugin.id === status.id) &&
        status.updateAvailable &&
        status.compatible,
    ).length,
)

function canOpenPanel(plugin: PluginInfo | null): boolean {
  return Boolean(
    plugin &&
      plugin.enabled &&
      !plugin.error &&
      !plugin.needsPermission &&
      plugin.panels.some(panelOpenable),
  )
}

async function openPanel(plugin: PluginInfo, panel: PluginPanel): Promise<void> {
  if (!canOpenPanel(plugin) || !panelOpenable(panel)) return
  const entry = workspacePanel(panel) ? workbenchEntry(plugin) : null
  if (entry) {
    panelPreview.value = null
    await router.push(entry.path)
    return
  }
  panelPreview.value = { plugin, panel }
}

function openFirstPanel(plugin: PluginInfo): void {
  const panel = plugin.panels.find(panelOpenable)
  if (panel) void openPanel(plugin, panel)
}

const filterOptions = computed<Array<{ key: FilterKey; label: string; count: number }>>(() => {
  const options: Array<{ key: FilterKey; label: string; count: number }> = [
    { key: 'all', label: '全部', count: catalogPlugins.value.length },
    { key: 'enabled', label: '已启用', count: enabledCount.value },
    { key: 'attention', label: '需处理', count: catalogPlugins.value.filter(needsAttention).length },
    { key: 'updates', label: '可更新', count: updateAvailableCount.value },
    {
      key: 'panels',
      label: '有面板',
      count: catalogPlugins.value.filter((plugin) => plugin.panels.length > 0).length,
    },
  ]
  return options.filter((option) => option.key === 'all' || option.count > 0)
})

const filteredPlugins = computed(() => {
  const keyword = query.value.trim().toLowerCase()
  return catalogPlugins.value.filter((plugin) => {
    if (filter.value === 'enabled' && !(plugin.enabled && !plugin.error && !plugin.needsPermission)) return false
    if (filter.value === 'attention' && !needsAttention(plugin)) return false
    if (filter.value === 'updates' && !(updateFor(plugin)?.updateAvailable && updateFor(plugin)?.compatible)) return false
    if (filter.value === 'panels' && !plugin.panels.length) return false
    if (!keyword) return true
    const permissionText = plugin.permissions.map(permissionLabel).join(' ')
    const entryText = [
      ...plugin.commands.flatMap((command) => [command.title, command.description]),
      ...plugin.panels.map((panel) => panel.title),
    ].join(' ')
    return [
      plugin.name,
      plugin.id,
      plugin.author,
      plugin.description,
      pluginKind(plugin),
      ...plugin.features,
      permissionText,
      entryText,
    ]
      .join(' ')
      .toLowerCase()
      .includes(keyword)
  })
})

function installedCatalogInfo(entry: PluginCatalogEntry): PluginInfo | null {
  return plugins.items.find((plugin) => plugin.id === entry.id && !plugin.error) || null
}

function catalogCompatible(entry: PluginCatalogEntry): boolean {
  const required = entry.latest.minAppVersion
  if (!required) return true
  const host = catalog.value?.hostVersion || ''
  return Boolean(host) && compareVersion(host, required) >= 0
}

function catalogState(entry: PluginCatalogEntry): {
  key: 'install' | 'update' | 'installed' | 'incompatible'
  label: string
  tone: Tone
} {
  if (!catalogCompatible(entry)) {
    return { key: 'incompatible', label: `需文溯 ${entry.latest.minAppVersion}`, tone: 'bad' }
  }
  const installed = installedCatalogInfo(entry)
  if (!installed) return { key: 'install', label: '未安装', tone: 'off' }
  if (compareVersion(entry.latest.version, installed.version) > 0) {
    return { key: 'update', label: `可更新 v${entry.latest.version}`, tone: 'warn' }
  }
  return { key: 'installed', label: `已安装 v${installed.version}`, tone: 'on' }
}

function catalogPrimaryLabel(entry: PluginCatalogEntry): string {
  const state = catalogState(entry)
  if (state.key === 'install') return '安装'
  if (state.key === 'update') return `更新到 v${entry.latest.version}`
  if (state.key === 'installed') return '已安装'
  return `需要文溯 ${entry.latest.minAppVersion}`
}

function catalogBusy(entry: PluginCatalogEntry): boolean {
  return busy.value === `catalog:${entry.id}`
}

const catalogCategories = computed(() => {
  const values = new Set<string>()
  for (const plugin of catalog.value?.plugins || []) {
    for (const category of plugin.categories) values.add(category)
  }
  return ['all', ...Array.from(values).sort((left, right) => left.localeCompare(right))]
})

const filteredCatalog = computed(() => {
  const keyword = catalogQuery.value.trim().toLowerCase()
  return (catalog.value?.plugins || []).filter((plugin) => {
    if (catalogCategory.value !== 'all' && !plugin.categories.includes(catalogCategory.value)) {
      return false
    }
    if (!keyword) return true
    return [
      plugin.name,
      plugin.id,
      plugin.summary,
      plugin.description,
      plugin.author,
      plugin.repository,
      ...plugin.categories,
      ...plugin.keywords,
    ]
      .join(' ')
      .toLowerCase()
      .includes(keyword)
  })
})

const catalogSelected = computed(() => {
  const list = filteredCatalog.value
  return list.find((plugin) => plugin.id === catalogSelectedId.value) || list[0] || null
})

function selectCatalog(id: string): void {
  catalogSelectedId.value = id
}

function clearCatalogFilters(): void {
  catalogQuery.value = ''
  catalogCategory.value = 'all'
}

async function loadCatalog(force = false): Promise<void> {
  if (!force && catalogStatus.value === 'loading') return
  catalogStatus.value = 'loading'
  catalogError.value = ''
  try {
    catalog.value = await api.pluginCatalog()
    catalogStatus.value = 'ready'
    if (!catalog.value.plugins.some((plugin) => plugin.id === catalogSelectedId.value)) {
      catalogSelectedId.value = catalog.value.plugins[0]?.id || ''
    }
  } catch (cause) {
    catalogError.value = api.errorText(cause)
    catalogStatus.value = 'error'
  }
}

function switchSurface(next: Surface): void {
  surface.value = next
  if (next === 'market' && catalogStatus.value === 'idle') void loadCatalog()
}

async function installCatalogPlugin(entry: PluginCatalogEntry): Promise<void> {
  if (busy.value) return
  const state = catalogState(entry)
  if (state.key === 'installed' || state.key === 'incompatible') return
  busy.value = `catalog:${entry.id}`
  actionError.value = ''
  try {
    const result = await api.pluginInstallCatalog(entry.id)
    await settleInstallResult(result)
  } catch (cause) {
    actionError.value = api.errorText(cause)
  } finally {
    busy.value = ''
  }
}

function catalogSourceHost(url: string): string {
  try {
    return new URL(url).host
  } catch {
    return url
  }
}

function catalogSignatureLabel(entry: PluginCatalogEntry): string {
  const signature = entry.latest.signature
  if (entry.latest.signatureVerified && signature) return `${signature.keyId}（已验证）`
  if (signature) return `${signature.keyId}（验证失败）`
  return '未签名（市场安装将拒绝）'
}

function installSourceLabel(plugin: PluginInfo): string {
  switch (plugin.installSource) {
    case 'builtin':
      return '内置安装'
    case 'manual-zip':
      return '手动 ZIP'
    case 'registry':
      return '插件更新源'
    case 'catalog':
      return '插件市场'
    case 'rollback':
      return '回滚'
    default:
      return '未记录'
  }
}

function installedSignatureLabel(plugin: PluginInfo): string {
  if (plugin.signatureVerified) {
    return plugin.signatureKeyId ? `${plugin.signatureKeyId}（已验证）` : '已验证'
  }
  if (plugin.installSource === 'manual-zip') return '未签名（手动安装）'
  if (plugin.installSource === 'registry') return '未签名（更新源未验签）'
  if (plugin.installSource === 'rollback') return '未验证（回滚副本）'
  if (plugin.installSource === 'builtin') return '内置插件（不验签）'
  if (plugin.installSource === 'catalog') return '未记录（旧市场安装）'
  return '未记录'
}

function ensureSelection(): void {
  const visible = filteredPlugins.value
  if (!visible.some((plugin) => plugin.id === selectedId.value)) {
    selectedId.value = visible[0]?.id || ''
  }
  void nextTick(revealSelectedRow)
}

async function refreshAudit(pluginId = selectedId.value): Promise<void> {
  const request = ++auditRequest
  if (!pluginId) {
    auditEvents.value = []
    auditError.value = ''
    auditStatus.value = 'idle'
    return
  }
  auditStatus.value = 'loading'
  auditError.value = ''
  try {
    const events = await api.pluginAuditRecent(pluginId, 50)
    if (request !== auditRequest) return
    auditEvents.value = events
    auditStatus.value = 'ready'
  } catch (cause) {
    if (request !== auditRequest) return
    auditEvents.value = []
    auditError.value = api.errorText(cause)
    auditStatus.value = 'error'
  }
}

async function clearAudit(): Promise<void> {
  const pluginId = selected.value?.id
  if (!pluginId || auditClearing.value) return
  auditClearing.value = true
  try {
    await api.pluginAuditClear(pluginId)
    if (selected.value?.id === pluginId) {
      auditEvents.value = []
      auditError.value = ''
      auditStatus.value = 'ready'
    }
  } catch (cause) {
    auditError.value = api.errorText(cause)
    auditStatus.value = 'error'
  } finally {
    auditClearing.value = false
  }
}

function auditTime(timestamp: number): string {
  return new Date(timestamp).toLocaleTimeString('zh-CN', {
    hour12: false,
    hour: '2-digit',
    minute: '2-digit',
    second: '2-digit',
  })
}

function auditDuration(durationMs: number): string {
  return durationMs >= 1000 ? `${(durationMs / 1000).toFixed(1)} s` : `${durationMs} ms`
}

function revealSelectedRow(): void {
  const list = document.querySelector<HTMLElement>('.plugin-rail-list')
  const row = list?.querySelector<HTMLElement>('.plugin-row.is-active')
  if (!list || !row) return
  const listRect = list.getBoundingClientRect()
  const rowRect = row.getBoundingClientRect()
  if (rowRect.top < listRect.top) {
    list.scrollTop -= listRect.top - rowRect.top + 4
  } else if (rowRect.bottom > listRect.bottom) {
    list.scrollTop += rowRect.bottom - listRect.bottom + 4
  }
}

function select(id: string): void {
  selectedId.value = id
  uninstallArmed.value = ''
  removeStorageOnUninstall.value = false
}

function clearFilters(): void {
  query.value = ''
  filter.value = 'all'
}

watch(
  () => filteredPlugins.value.map((plugin) => plugin.id).join('|'),
  () => ensureSelection(),
)

watch(
  filterOptions,
  (options) => {
    if (!options.some((option) => option.key === filter.value)) filter.value = 'all'
  },
  { flush: 'post' },
)

watch(selectedId, (id) => {
  panelPreview.value = null
  uninstallArmed.value = ''
  removeStorageOnUninstall.value = false
  auditEvents.value = []
  auditError.value = ''
  if (id) window.localStorage.setItem(SELECTED_KEY, id)
  void refreshAudit(id)
  void nextTick(revealSelectedRow)
})

watch(
  () => plugins.items.map((plugin) => plugin.id).join('|'),
  () => {
    pruneUpdateStatuses()
    ensureSelection()
  },
)

async function refresh(): Promise<void> {
  busy.value = 'refresh'
  actionError.value = ''
  try {
    await loadPlugins(true)
    for (const plugin of plugins.items) resetDraft(plugin)
    await resolveAssets()
    pruneUpdateStatuses()
    ensureSelection()
    void refreshAudit()
  } catch (cause) {
    actionError.value = api.errorText(cause)
  } finally {
    busy.value = ''
  }
}

async function checkUpdates(): Promise<void> {
  busy.value = 'updates'
  actionError.value = ''
  try {
    const results = await api.pluginCheckUpdates()
    for (const id of Object.keys(updateStatuses)) delete updateStatuses[id]
    for (const status of results) updateStatuses[status.id] = status
    if (!results.length) {
      flash('没有插件声明更新源；插件需在 plugin.json 里配置 registry。')
      return
    }
    const failed = results.filter((status) => status.error).length
    const available = results.filter((status) => status.updateAvailable && status.compatible).length
    const blocked = results.filter((status) => status.updateAvailable && !status.compatible).length
    if (failed) {
      flash(`检查完成：${available} 个可更新，${failed} 个更新源不可用。`)
    } else if (available) {
      flash(`检查完成：${available} 个插件有新版。`)
    } else if (blocked) {
      flash(`检查完成：${blocked} 个新版需要更高版本的文溯。`)
    } else {
      flash(`检查完成：${results.length} 个插件已是最新。`)
    }
  } catch (cause) {
    actionError.value = api.errorText(cause)
  } finally {
    busy.value = ''
  }
}

async function openFolder(): Promise<void> {
  try {
    const path = await api.pluginOpenDir()
    flash(`插件目录：${path}`)
  } catch (cause) {
    actionError.value = api.errorText(cause)
  }
}

async function installExamples(): Promise<void> {
  busy.value = 'install'
  actionError.value = ''
  try {
    await installExamplePlugins()
    for (const plugin of plugins.items) resetDraft(plugin)
    await resolveAssets()
    ensureSelection()
    flash('内置插件已写入；重装会保留启用状态和已有设置。')
  } catch (cause) {
    actionError.value = api.errorText(cause)
  } finally {
    busy.value = ''
  }
}

async function installFromZip(allowDowngrade = false, retryPath = ''): Promise<void> {
  busy.value = 'install-zip'
  actionError.value = ''
  let path = retryPath
  try {
    if (!path) {
      pendingDowngrade.value = null
      pendingPermissionChange.value = null
      path = (await api.pickPluginZip()) || ''
    }
    if (!path) return
    const result = await api.pluginInstallZip(path, allowDowngrade)
    await settleInstallResult(result)
  } catch (cause) {
    const message = api.errorText(cause)
    if (!allowDowngrade && path && message.includes('检测到降级')) {
      pendingDowngrade.value = { path, message }
    } else {
      actionError.value = message
    }
  } finally {
    busy.value = ''
  }
}

async function settleInstallResult(result: PluginInstallResult): Promise<void> {
  delete updateStatuses[result.plugin.id]
  pendingDowngrade.value = null
  await loadPlugins(true)
  for (const plugin of plugins.items) resetDraft(plugin)
  await resolveAssets()
  filter.value = 'all'
  query.value = ''
  selectedId.value = result.plugin.id
  const permissionChanged =
    result.replaced &&
    (result.addedPermissions.length > 0 || result.removedPermissions.length > 0)
  if (permissionChanged) {
    pendingPermissionChange.value = {
      pluginId: result.plugin.id,
      name: result.plugin.name,
      from: result.previousVersion,
      to: result.plugin.version,
      added: result.addedPermissions,
      removed: result.removedPermissions,
      needsGrant: result.plugin.enabled && result.plugin.needsPermission,
    }
    flash(`已更新「${result.plugin.name}」${result.previousVersion} → ${result.plugin.version}；权限声明有变化，请确认。`)
  } else {
    pendingPermissionChange.value = null
    flash(
      result.replaced
        ? `已更新「${result.plugin.name}」${result.previousVersion} → ${result.plugin.version}；启用状态、权限和设置已保留，可回滚。`
        : `已安装「${result.plugin.name}」${result.plugin.version}。启用后授予声明的权限。`,
    )
  }
}

async function installUpdate(plugin: PluginInfo): Promise<void> {
  if (busy.value) return
  const status = updateFor(plugin)
  if (!status?.updateAvailable || !status.compatible || !status.zip) return
  busy.value = `update:${plugin.id}`
  actionError.value = ''
  try {
    const result = await api.pluginInstallRegistryUpdate(plugin.id)
    await settleInstallResult(result)
  } catch (cause) {
    actionError.value = api.errorText(cause)
  } finally {
    busy.value = ''
  }
}

async function confirmDowngrade(): Promise<void> {
  const pending = pendingDowngrade.value
  if (!pending) return
  pendingDowngrade.value = null
  await installFromZip(true, pending.path)
}

async function grantPermissionChange(): Promise<void> {
  const pending = pendingPermissionChange.value
  if (!pending) return
  const plugin = plugins.items.find((item) => item.id === pending.pluginId)
  if (!plugin) return
  busy.value = `permission:${plugin.id}`
  actionError.value = ''
  try {
    const next = await setPluginEnabled(plugin, true)
    pendingPermissionChange.value = null
    flash(`已授权「${next.name}」的新权限，插件已恢复运行。`)
  } catch (cause) {
    actionError.value = api.errorText(cause)
  } finally {
    busy.value = ''
  }
}

async function toggle(plugin: PluginInfo): Promise<void> {
  busy.value = plugin.id
  actionError.value = ''
  try {
    const next = await setPluginEnabled(plugin, !plugin.enabled || plugin.needsPermission)
    flash(next.enabled ? `已启用「${next.name}」` : `已停用「${next.name}」`)
  } catch (cause) {
    actionError.value = api.errorText(cause)
  } finally {
    busy.value = ''
  }
}

async function saveSettings(plugin: PluginInfo): Promise<void> {
  busy.value = `settings:${plugin.id}`
  actionError.value = ''
  try {
    const next = await savePluginSettings(plugin, { ...settingsDraft(plugin) })
    resetDraft(next)
    flash(`已保存「${next.name}」的设置`)
  } catch (cause) {
    actionError.value = api.errorText(cause)
  } finally {
    busy.value = ''
  }
}

async function remove(plugin: PluginInfo): Promise<void> {
  busy.value = `remove:${plugin.id}`
  actionError.value = ''
  try {
    const cleared = removeStorageOnUninstall.value
    await uninstallPlugin(plugin.id, cleared)
    delete updateStatuses[plugin.id]
    uninstallArmed.value = ''
    removeStorageOnUninstall.value = false
    panelPreview.value = null
    flash(`已卸载「${plugin.name}」${cleared ? '，私有存储已删除' : '，私有存储保留'}`)
    ensureSelection()
  } catch (cause) {
    actionError.value = api.errorText(cause)
  } finally {
    busy.value = ''
  }
}

async function rollback(plugin: PluginInfo): Promise<void> {
  const from = plugin.version
  busy.value = `rollback:${plugin.id}`
  actionError.value = ''
  try {
    const next = await api.pluginRollback(plugin.id)
    delete updateStatuses[next.id]
    await loadPlugins(true)
    for (const item of plugins.items) resetDraft(item)
    await resolveAssets()
    selectedId.value = next.id
    ensureSelection()
    const chain = next.previousVersion
      ? ` 上一版现在是 v${next.previousVersion}，可再次切回。`
      : ''
    flash(`已回滚「${next.name}」v${from} → v${next.version}；启用状态、权限和设置已保留。${chain}`)
  } catch (cause) {
    actionError.value = api.errorText(cause)
  } finally {
    busy.value = ''
  }
}

async function openLink(url: string): Promise<void> {
  if (!url) return
  try {
    await api.openExternalUrl(url)
  } catch (cause) {
    actionError.value = api.errorText(cause)
  }
}

function setValue(plugin: PluginInfo, setting: PluginSetting, value: unknown): void {
  settingsDraft(plugin)[setting.key] = value
}

function closeMore(event: MouseEvent): void {
  ;(event.currentTarget as HTMLElement | null)?.closest('details')?.removeAttribute('open')
}

function onDocumentPointerDown(event: PointerEvent): void {
  if (!moreMenu.value?.open) return
  if (event.target instanceof Node && moreMenu.value.contains(event.target)) return
  moreMenu.value.open = false
}

function onDocumentKeydown(event: KeyboardEvent): void {
  if (event.key === 'Escape' && moreMenu.value?.open) moreMenu.value.open = false
}

function onViewportResize(): void {
  window.requestAnimationFrame(revealSelectedRow)
}

onMounted(() => {
  window.addEventListener('resize', onViewportResize)
  document.addEventListener('pointerdown', onDocumentPointerDown, true)
  document.addEventListener('keydown', onDocumentKeydown)
  void refresh()
})

onBeforeUnmount(() => {
  window.removeEventListener('resize', onViewportResize)
  document.removeEventListener('pointerdown', onDocumentPointerDown, true)
  document.removeEventListener('keydown', onDocumentKeydown)
  window.clearTimeout(noticeTimer)
})
</script>
<template>
  <div class="plugins-page">
    <header class="plugins-head">
      <div class="plugins-heading">
        <h1>插件</h1>
        <p>
          {{ catalogPlugins.length }} 个插件 · {{ enabledCount }} 个已启用 · {{ commandCount }} 个命令<template
            v-if="workspacePanelCount"
          >、{{ workspacePanelCount }} 个工作区</template><template v-if="regularPanelCount"
          >、{{ regularPanelCount }} 个面板</template>
          <template v-if="updateAvailableCount"> · {{ updateAvailableCount }} 个可更新</template>
        </p>
      </div>
      <div class="plugins-actions">
        <div class="plugins-surface" role="tablist" aria-label="插件视图">
          <button
            type="button"
            role="tab"
            :aria-selected="surface === 'installed'"
            :class="{ 'is-active': surface === 'installed' }"
            @click="switchSurface('installed')"
          >
            已安装 <b>{{ catalogPlugins.length }}</b>
          </button>
          <button
            type="button"
            role="tab"
            :aria-selected="surface === 'market'"
            :class="{ 'is-active': surface === 'market' }"
            @click="switchSurface('market')"
          >
            <Store :size="12" /> 市场 <b v-if="catalog">{{ catalog.plugins.length }}</b>
          </button>
        </div>
        <template v-if="surface === 'installed'">
        <button
          type="button"
          class="prod-btn is-primary"
          :disabled="busy === 'install-zip'"
          title="选择 ZIP 安装或更新；同目录有 .sha256 时先校验"
          @click="installFromZip()"
        >
          <LoaderCircle v-if="busy === 'install-zip'" :size="13" class="plugin-spin" />
          <Upload v-else :size="13" /> 从 ZIP 安装
        </button>
        <button
          type="button"
          class="prod-btn"
          :disabled="busy === 'updates' || busy === 'refresh'"
          title="读取各插件声明的 registry.json，只检查版本，不会自动下载或安装"
          @click="checkUpdates"
        >
          <LoaderCircle v-if="busy === 'updates'" :size="13" class="plugin-spin" />
          <RefreshCw v-else :size="13" /> 检查更新
          <span v-if="updateAvailableCount" class="plugins-action-badge">{{ updateAvailableCount }}</span>
        </button>
        <button
          type="button"
          class="prod-btn is-icon"
          title="重新扫描插件目录"
          :disabled="busy === 'refresh'"
          @click="refresh"
        >
          <LoaderCircle v-if="busy === 'refresh'" :size="14" class="plugin-spin" />
          <RefreshCw v-else :size="14" />
        </button>
        <details ref="moreMenu" class="plugins-more">
          <summary title="更多操作" aria-label="更多操作"><MoreHorizontal :size="16" /></summary>
          <div class="plugins-more-menu">
            <button
              type="button"
              :disabled="busy === 'install'"
              @click="installExamples(); closeMore($event)"
            >
              <PackagePlus :size="13" /> 恢复内置插件
            </button>
            <button type="button" @click="openFolder(); closeMore($event)">
              <FolderOpen :size="13" /> 打开插件目录
            </button>
          </div>
        </details>
        </template>
        <button
          v-else
          type="button"
          class="prod-btn"
          :disabled="catalogStatus === 'loading'"
          title="重新拉取插件索引；不会自动下载或安装"
          @click="loadCatalog(true)"
        >
          <LoaderCircle v-if="catalogStatus === 'loading'" :size="13" class="plugin-spin" />
          <RefreshCw v-else :size="13" /> 刷新市场
        </button>
      </div>
    </header>

    <p v-if="notice" class="plugins-notice" role="status">{{ notice }}</p>
    <p v-if="actionError" class="plugins-error" role="alert">{{ actionError }}</p>
    <p v-else-if="plugins.error && plugins.items.length" class="plugins-error" role="alert">{{ plugins.error }}</p>

    <div v-if="pendingDowngrade" class="plugins-downgrade">
      <p>{{ pendingDowngrade.message }}</p>
      <div>
        <button
          type="button"
          class="prod-btn is-small is-danger"
          :disabled="busy === 'install-zip'"
          @click="confirmDowngrade"
        >
          确认降级安装
        </button>
        <button
          type="button"
          class="prod-btn is-small"
          :disabled="busy === 'install-zip'"
          @click="pendingDowngrade = null"
        >
          取消
        </button>
      </div>
    </div>

    <div v-if="pendingPermissionChange" class="plugins-permission-change">
      <p>
        <b>「{{ pendingPermissionChange.name }}」{{ pendingPermissionChange.from }} → {{ pendingPermissionChange.to }}</b>
        的权限声明有变化。
      </p>
      <ul>
        <li v-for="permission in pendingPermissionChange.added" :key="`added-${permission}`">
          <span class="is-added">本次新增</span>
          <b>{{ permissionLabel(permission) }}</b>
          <code>{{ permission }}</code>
        </li>
        <li v-for="permission in pendingPermissionChange.removed" :key="`removed-${permission}`">
          <span class="is-removed">本次移除</span>
          <b>{{ permissionLabel(permission) }}</b>
          <code>{{ permission }}</code>
        </li>
      </ul>
      <p v-if="pendingPermissionChange.needsGrant" class="plugins-permission-pause">
        新增权限尚未授权，插件已暂停运行；授权后继续使用，已保存的设置不变。
      </p>
      <p v-else-if="pendingPermissionChange.added.length" class="plugins-permission-pause">
        插件当前未启用；下次启用时需要授予上述新增权限。
      </p>
      <p v-else-if="pendingPermissionChange.removed.length" class="plugins-permission-pause">
        新版本不再声明已移除的权限；插件状态和已有设置保持不变。
      </p>
      <div>
        <button
          v-if="pendingPermissionChange.needsGrant"
          type="button"
          class="prod-btn is-small is-primary"
          :disabled="busy === `permission:${pendingPermissionChange.pluginId}`"
          @click="grantPermissionChange"
        >
          <LoaderCircle
            v-if="busy === `permission:${pendingPermissionChange.pluginId}`"
            :size="12"
            class="plugin-spin"
          />
          授权并启用
        </button>
        <button type="button" class="prod-btn is-small" @click="pendingPermissionChange = null">
          稍后处理
        </button>
      </div>
    </div>

    <template v-if="surface === 'installed'">
    <div v-if="plugins.loading && !plugins.items.length" class="plugins-loading">
      <LoaderCircle :size="17" class="plugin-spin" /> 正在读取插件…
    </div>
    <div v-else-if="plugins.error && !plugins.items.length" class="plugins-empty" role="alert">
      <CircleAlert :size="24" />
      <b>读取插件失败</b>
      <p>{{ plugins.error }}</p>
      <div class="plugins-empty-actions">
        <button type="button" class="prod-btn is-primary" :disabled="busy === 'refresh'" @click="refresh">
          <LoaderCircle v-if="busy === 'refresh'" :size="13" class="plugin-spin" />
          <RefreshCw v-else :size="13" /> 重新扫描
        </button>
      </div>
    </div>
    <div v-else-if="!catalogPlugins.length" class="plugins-empty">
      <Puzzle :size="24" />
      <b>还没有插件</b>
      <p>从 ZIP 安装第三方插件，或恢复随文溯提供的江山时序。</p>
      <div class="plugins-empty-actions">
        <button type="button" class="prod-btn is-primary" :disabled="busy === 'install'" @click="installExamples">
          <PackagePlus :size="13" /> 恢复内置插件
        </button>
        <button type="button" class="prod-btn" :disabled="busy === 'install-zip'" @click="installFromZip()">
          <Upload :size="13" /> 从 ZIP 安装
        </button>
      </div>
    </div>

    <div v-else class="plugins-workbench">
      <aside class="plugin-rail" aria-label="已安装插件">
        <div class="plugin-rail-search">
          <Search :size="13" />
          <input v-model="query" type="search" placeholder="搜索插件、作者或能力" aria-label="搜索插件" />
          <button v-if="query" type="button" class="plugin-rail-clear" title="清空搜索" @click="query = ''">
            <X :size="12" />
          </button>
        </div>
        <div class="plugin-rail-filters" role="group" aria-label="筛选插件">
          <button
            v-for="option in filterOptions"
            :key="option.key"
            type="button"
            :class="{ 'is-active': filter === option.key }"
            :aria-pressed="filter === option.key"
            @click="filter = option.key"
          >
            {{ option.label }} <b>{{ option.count }}</b>
          </button>
        </div>
        <div class="plugin-rail-list">
          <button
            v-for="plugin in filteredPlugins"
            :key="plugin.id"
            type="button"
            class="plugin-row"
            :class="{ 'is-active': plugin.id === selectedId }"
            :aria-current="plugin.id === selectedId ? 'true' : undefined"
            @click="select(plugin.id)"
          >
            <span class="plugin-avatar is-small" :class="avatarTone(plugin)">
              <img
                v-if="assets[plugin.id]?.icon"
                :src="assets[plugin.id].icon"
                alt=""
                @error="iconFailed(plugin.id)"
              />
              <span v-else class="plugin-avatar-letter">{{ pluginInitial(plugin) }}</span>
            </span>
            <span class="plugin-row-body">
              <span class="plugin-row-title">
                <span class="plugin-row-name">{{ plugin.name }}</span>
                <em>v{{ plugin.version || '?' }}</em>
              </span>
              <span class="plugin-row-desc">
                {{ plugin.error ? '插件清单无法读取，点开查看原因。' : plugin.description || '没有写描述' }}
              </span>
              <span class="plugin-row-tags">
                <span class="plugin-status" :class="`is-${pluginStatus(plugin).tone}`">
                  {{ pluginStatus(plugin).label }}
                </span>
                <span v-if="!plugin.error" class="plugin-chip is-muted">{{ pluginKind(plugin) }}</span>
                <span
                  v-if="updateShortLabel(plugin)"
                  class="plugin-chip"
                  :class="updateTone(plugin) === 'is-warn' ? 'is-warn' : 'is-new'"
                >
                  {{ updateShortLabel(plugin) }}
                </span>
              </span>
            </span>
          </button>
          <p v-if="!filteredPlugins.length" class="plugin-rail-empty">
            没有匹配的插件。
            <button type="button" @click="clearFilters">清除筛选</button>
          </p>
        </div>
        <p class="plugin-rail-hint">笔记里的主操作在标题下方，其余插件命令收在「更多」菜单；有工作区的插件可直接打开。</p>
      </aside>

      <section v-if="selected" class="plugin-detail">
        <header class="plugin-detail-head">
          <span class="plugin-avatar is-large" :class="avatarTone(selected)">
            <img
              v-if="assets[selected.id]?.icon"
              :src="assets[selected.id].icon"
              alt=""
              @error="iconFailed(selected.id)"
            />
            <span v-else class="plugin-avatar-letter">{{ pluginInitial(selected) }}</span>
          </span>
          <div class="plugin-detail-title">
            <div class="plugin-title-line">
              <h2>{{ selected.name }}</h2>
              <span class="plugin-version">v{{ selected.version || '?' }}</span>
            </div>
            <div class="plugin-meta">
              <span v-if="selected.author">{{ selected.author }}</span>
              <span class="plugin-status" :class="`is-${pluginStatus(selected).tone}`">
                {{ pluginStatus(selected).label }}
              </span>
            </div>
          </div>
          <div class="plugin-detail-actions">
            <button
              v-if="canOpenPanel(selected)"
              type="button"
              class="prod-btn is-small is-primary"
              @click="openFirstPanel(selected)"
            >
              <PanelTop :size="13" /> {{ openActionLabel(selected) }}
            </button>
            <button
              v-if="!selected.error"
              type="button"
              class="prod-btn is-small"
              :class="{ 'is-primary': !canOpenPanel(selected) && (!selected.enabled || selected.needsPermission) }"
              :disabled="busy === selected.id"
              @click="toggle(selected)"
            >
              <LoaderCircle v-if="busy === selected.id" :size="12" class="plugin-spin" />
              {{ toggleLabel(selected) }}
            </button>
          </div>
        </header>

        <p v-if="!selected.error" class="plugin-detail-desc">{{ selected.description || '这个插件没有写描述。' }}</p>
        <div
          v-if="!selected.error && (selected.homepage || selected.repository || selected.license)"
          class="plugin-links"
        >
          <button v-if="selected.homepage" type="button" @click="openLink(selected.homepage)">
            <Globe :size="13" /> 官网
          </button>
          <button v-if="selected.repository" type="button" @click="openLink(selected.repository)">
            <Github :size="13" /> 开源仓库
          </button>
          <span v-if="selected.license" class="plugin-license" :title="'许可证以仓库 LICENSE 为准'">
            <Scale :size="12" /> {{ selected.license }}
          </span>
        </div>

        <div
          v-if="!selected.error && selectedUpdate && (selectedUpdate.updateAvailable || selectedUpdate.error)"
          class="plugin-update"
          :class="updateTone(selected)"
        >
          <div class="plugin-update-head">
            <div>
              <b>{{ updateDetailLabel(selected) }}</b>
              <small>{{ updateSourceHost(selectedUpdate.source) }}</small>
            </div>
            <button
              v-if="selectedUpdate.updateAvailable && selectedUpdate.compatible && selectedUpdate.zip"
              type="button"
              class="prod-btn is-small is-primary"
              :disabled="Boolean(busy)"
              :title="`下载并校验 SHA256 后安装 v${selectedUpdate.latestVersion}`"
              @click="installUpdate(selected)"
            >
              <LoaderCircle
                v-if="busy === `update:${selected.id}`"
                :size="12"
                class="plugin-spin"
              />
              <Download v-else :size="12" />
              <template v-if="busy === `update:${selected.id}`">正在下载并校验…</template>
              <template v-else>更新到 v{{ selectedUpdate.latestVersion }}</template>
            </button>
          </div>
          <p v-if="selectedUpdate.error" class="plugin-update-error">{{ selectedUpdate.error }}</p>
          <p v-else-if="!selectedUpdate.compatible">
            新版要求文溯 {{ selectedUpdate.minAppVersion }} 或更高；当前宿主暂不能安装。
          </p>
          <p v-else>
            直接下载并校验 SHA256，校验通过后替换；失败时当前版本不变，更新后仍可回滚。手动 ZIP 安装保留在顶部。
          </p>
        </div>
        <p v-else-if="!selected.error && selectedUpdate" class="plugin-update-current">
          更新源 {{ updateSourceHost(selectedUpdate.source) }} · {{ updateDetailLabel(selected) }}
        </p>

        <div v-if="selected.error" class="plugin-error-state" role="alert">
          <CircleAlert :size="18" />
          <div class="plugin-error-body">
            <b>插件加载失败</b>
            <p>{{ selected.error }}</p>
            <small>文件仍保留在插件目录。修复 plugin.json 或目录结构后重新扫描；也可以直接卸载。</small>
            <code>{{ selected.path }}</code>
          </div>
          <div class="plugin-error-actions">
            <button type="button" class="prod-btn is-small is-primary" :disabled="busy === 'refresh'" @click="refresh">
              <LoaderCircle v-if="busy === 'refresh'" :size="12" class="plugin-spin" />
              <RefreshCw v-else :size="12" /> 重新扫描
            </button>
            <button type="button" class="prod-btn is-small" @click="openFolder">
              <FolderOpen :size="12" /> 打开目录
            </button>
            <template v-if="uninstallArmed === selected.id">
              <label v-if="selected.storageBytes > 0" class="plugin-uninstall-option">
                <input v-model="removeStorageOnUninstall" type="checkbox" />
                同时删除私有存储（{{ formatBytes(selected.storageBytes) }}）
              </label>
              <button
                type="button"
                class="prod-btn is-small is-danger"
                :disabled="busy === `remove:${selected.id}`"
                @click="remove(selected)"
              >
                <LoaderCircle v-if="busy === `remove:${selected.id}`" :size="12" class="plugin-spin" />
                {{ removeStorageOnUninstall ? '确认卸载并清空数据' : '确认卸载' }}
              </button>
              <button type="button" class="prod-btn is-small" @click="uninstallArmed = ''">取消</button>
            </template>
            <button v-else type="button" class="prod-btn is-small" @click="uninstallArmed = selected.id">
              <Trash2 :size="12" /> 卸载
            </button>
          </div>
        </div>

        <template v-else>
          <section v-if="selected.features.length" class="plugin-section">
            <h3>能做什么</h3>
            <ul class="plugin-features">
              <li v-for="feature in selected.features" :key="feature">
                <Check :size="13" />
                <span>{{ feature }}</span>
              </li>
            </ul>
          </section>

          <figure v-if="selectedShots.length" class="plugin-gallery">
            <div class="plugin-gallery-stage">
              <img
                :src="selectedShots[activeShotIndex]"
                :alt="`${selected.name} 截图 ${activeShotIndex + 1}`"
                loading="lazy"
                @error="shotFailed(selected.id, activeShotIndex)"
              />
              <button
                v-if="selectedShots.length > 1"
                type="button"
                class="plugin-gallery-nav is-prev"
                aria-label="上一张截图"
                @click="stepShot(-1)"
              >
                <ChevronLeft :size="16" />
              </button>
              <button
                v-if="selectedShots.length > 1"
                type="button"
                class="plugin-gallery-nav is-next"
                aria-label="下一张截图"
                @click="stepShot(1)"
              >
                <ChevronRight :size="16" />
              </button>
              <span v-if="selectedShots.length > 1" class="plugin-gallery-count">
                {{ activeShotIndex + 1 }} / {{ selectedShots.length }}
              </span>
            </div>
            <div v-if="selectedShots.length > 1" class="plugin-gallery-thumbs">
              <button
                v-for="(shot, index) in selectedShots"
                :key="shot"
                type="button"
                :class="{ 'is-active': index === activeShotIndex }"
                :aria-label="`查看第 ${index + 1} 张截图`"
                @click="setShot(index)"
              >
                <img :src="shot" alt="" />
              </button>
            </div>
          </figure>

          <section v-if="selected.commands.length || selected.panels.length" class="plugin-section">
            <h3>使用方式</h3>
            <div class="plugin-entry-list">
              <div v-for="command in selected.commands" :key="command.id" class="plugin-entry">
                <span class="plugin-entry-icon"><Zap :size="14" /></span>
                <div class="plugin-entry-body">
                  <div class="plugin-entry-title">
                    <b>{{ command.title }}</b>
                    <em v-if="command.primary" class="plugin-chip is-on">主操作</em>
                    <em v-if="command.when === 'history'" class="plugin-chip is-muted">仅历史笔记</em>
                  </div>
                  <p v-if="command.description">{{ command.description }}</p>
                  <small class="plugin-entry-note">{{ commandEntryText(command) }}</small>
                </div>
              </div>
              <div v-for="panel in selected.panels" :key="panel.id" class="plugin-entry">
                <span class="plugin-entry-icon"><PanelTop :size="14" /></span>
                <div class="plugin-entry-body">
                  <div class="plugin-entry-title">
                    <b>{{ panel.title }}</b>
                    <em class="plugin-chip">{{ panelKindLabel(panel) }}</em>
                  </div>
                  <small class="plugin-entry-note">{{ panelEntryText(selected, panel) }}</small>
                </div>
                <button
                  v-if="panelOpenable(panel)"
                  type="button"
                  class="prod-btn is-small"
                  :disabled="!canOpenPanel(selected)"
                  @click="openPanel(selected, panel)"
                >
                  打开
                </button>
              </div>
              <p v-if="!selected.commands.length && !selected.panels.length" class="plugin-muted">
                这个插件没有声明命令或面板。
              </p>
            </div>
          </section>

          <section v-if="selected.settings.length" class="plugin-section">
            <h3>
              设置
              <span v-if="isDirty(selected)" class="plugin-dirty">未保存</span>
            </h3>
            <div class="plugin-setting-list">
              <label v-for="setting in selected.settings" :key="setting.key" class="plugin-setting">
                <span class="plugin-setting-label">{{ setting.label }}</span>
                <input
                  v-if="setting.type === 'boolean'"
                  type="checkbox"
                  :checked="Boolean(settingsDraft(selected)[setting.key])"
                  @change="setValue(selected, setting, ($event.target as HTMLInputElement).checked)"
                />
                <select
                  v-else-if="setting.type === 'select'"
                  class="prod-select"
                  :value="String(settingsDraft(selected)[setting.key] ?? '')"
                  @change="setValue(selected, setting, ($event.target as HTMLSelectElement).value)"
                >
                  <option v-for="option in setting.options" :key="option" :value="option">
                    {{ setting.optionLabels?.[option] ?? option }}
                  </option>
                </select>
                <input
                  v-else-if="setting.type === 'number'"
                  type="number"
                  class="plugin-input"
                  :value="Number(settingsDraft(selected)[setting.key] ?? 0)"
                  @input="setValue(selected, setting, Number(($event.target as HTMLInputElement).value))"
                />
                <input
                  v-else
                  type="text"
                  class="plugin-input"
                  :placeholder="setting.placeholder || ''"
                  :value="String(settingsDraft(selected)[setting.key] ?? '')"
                  @input="setValue(selected, setting, ($event.target as HTMLInputElement).value)"
                />
              </label>
            </div>
            <div class="plugin-setting-foot">
              <button
                type="button"
                class="prod-btn is-small is-primary"
                :disabled="!isDirty(selected) || busy === `settings:${selected.id}`"
                @click="saveSettings(selected)"
              >
                <LoaderCircle v-if="busy === `settings:${selected.id}`" :size="12" class="plugin-spin" />
                保存设置
              </button>
              <button
                type="button"
                class="prod-btn is-small"
                :disabled="!isDirty(selected) || busy === `settings:${selected.id}`"
                @click="resetDraft(selected)"
              >
                还原
              </button>
            </div>
          </section>

          <section class="plugin-section">
            <h3>权限</h3>
            <div v-if="selected.permissions.length" class="plugin-permission-list">
              <div
                v-for="permission in selected.permissions"
                :key="permission"
                class="plugin-permission"
                :class="{ 'is-missing': permissionMissing(selected, permission) }"
              >
                <ShieldCheck :size="15" />
                <div class="plugin-permission-body">
                  <b>{{ permissionLabel(permission) }}</b>
                  <small>{{ permissionDetail(permission) }}</small>
                </div>
                <span class="plugin-permission-state">{{ permissionState(selected, permission) }}</span>
              </div>
            </div>
            <p v-else class="plugin-muted">不需要额外权限。</p>
          </section>
        </template>

        <details v-if="!selected.error" class="plugin-advanced">
          <summary>维护与详细信息</summary>
          <dl class="plugin-tech-grid">
            <div><dt>插件 ID</dt><dd>{{ selected.id }}</dd></div>
            <div><dt>API 版本</dt><dd>{{ selected.apiVersion }}</dd></div>
            <div v-if="selected.minAppVersion">
              <dt>最低宿主</dt><dd>文溯 {{ selected.minAppVersion }}</dd>
            </div>
            <div v-if="selected.main"><dt>入口文件</dt><dd>{{ selected.main }}</dd></div>
            <div v-if="selected.registry"><dt>更新源</dt><dd class="is-path">{{ selected.registry }}</dd></div>
            <div v-if="selected.previousVersion"><dt>上一版</dt><dd>v{{ selected.previousVersion }}</dd></div>
            <div v-if="selected.panels.some((panel) => panel.devPaneUrl)">
              <dt>开发入口</dt>
              <dd class="is-path">{{ selected.panels.find((panel) => panel.devPaneUrl)?.devPaneUrl }}</dd>
            </div>
            <div><dt>安装体积</dt><dd>{{ formatBytes(selected.sizeBytes) }}</dd></div>
            <div>
              <dt>私有存储</dt>
              <dd>{{ selected.storageBytes ? formatBytes(selected.storageBytes) : '无' }}</dd>
            </div>
            <div><dt>安装来源</dt><dd>{{ installSourceLabel(selected) }}</dd></div>
            <div><dt>安装签名</dt><dd>{{ installedSignatureLabel(selected) }}</dd></div>
            <div><dt>安装路径</dt><dd class="is-path">{{ selected.path }}</dd></div>
          </dl>
          <section class="plugin-audit" aria-label="能力调用审计">
            <div class="plugin-audit-head">
              <div>
                <b>能力调用审计</b>
                <small>最近 50 条 · 仅本机内存 · 重启后清空</small>
              </div>
              <div class="plugin-audit-actions">
                <button
                  type="button"
                  class="prod-btn is-small"
                  :disabled="auditStatus === 'loading'"
                  @click="refreshAudit()"
                >
                  <LoaderCircle v-if="auditStatus === 'loading'" :size="12" class="plugin-spin" />
                  <RefreshCw v-else :size="12" />
                  刷新
                </button>
                <button
                  type="button"
                  class="prod-btn is-small"
                  :disabled="auditClearing || !auditEvents.length"
                  @click="clearAudit"
                >
                  <Trash2 :size="12" /> 清空
                </button>
              </div>
            </div>
            <p v-if="auditError" class="plugin-audit-error" role="alert">{{ auditError }}</p>
            <p v-if="auditStatus === 'loading' && !auditEvents.length" class="plugin-audit-empty">
              正在读取调用记录…
            </p>
            <p v-else-if="!auditEvents.length" class="plugin-audit-empty">
              还没有能力调用记录。打开这个插件的工作区并操作一次后回来刷新。
            </p>
            <ol v-else class="plugin-audit-list">
              <li
                v-for="(event, index) in auditEvents"
                :key="`${event.timestamp}-${index}`"
                :class="event.ok ? 'is-ok' : 'is-bad'"
              >
                <span class="plugin-audit-result">{{ event.ok ? '成功' : '失败' }}</span>
                <code>{{ event.capability }}</code>
                <span class="plugin-audit-method">{{ event.method }}</span>
                <span class="plugin-audit-duration">{{ auditDuration(event.durationMs) }}</span>
                <time>{{ auditTime(event.timestamp) }}</time>
                <small v-if="event.error">{{ event.error }}</small>
              </li>
            </ol>
          </section>
          <div class="plugin-tech-actions">
            <button
              v-if="selected.previousVersion"
              type="button"
              class="prod-btn is-small"
              :disabled="busy === `rollback:${selected.id}`"
              @click="rollback(selected)"
            >
              <LoaderCircle v-if="busy === `rollback:${selected.id}`" :size="12" class="plugin-spin" />
              <RotateCcw v-else :size="12" />
              {{ rollbackLabel(selected) }}
            </button>
            <button type="button" class="prod-btn is-small" @click="openFolder">
              <FolderOpen :size="12" /> 打开插件目录
            </button>
          </div>
          <div class="plugin-uninstall">
            <div>
              <b>卸载插件</b>
              <small>删除插件文件；已保存的私有数据默认保留。</small>
            </div>
            <div class="plugin-uninstall-side">
              <label
                v-if="selected.storageBytes > 0 && uninstallArmed === selected.id"
                class="plugin-uninstall-option"
              >
                <input v-model="removeStorageOnUninstall" type="checkbox" />
                同时删除私有存储（{{ formatBytes(selected.storageBytes) }}）
              </label>
              <div class="plugin-uninstall-actions">
                <template v-if="uninstallArmed === selected.id">
                  <button
                    type="button"
                    class="prod-btn is-small is-danger"
                    :disabled="busy === `remove:${selected.id}`"
                    @click="remove(selected)"
                  >
                    <LoaderCircle v-if="busy === `remove:${selected.id}`" :size="12" class="plugin-spin" />
                    {{ removeStorageOnUninstall ? '确认卸载并清空数据' : '确认卸载' }}
                  </button>
                  <button type="button" class="prod-btn is-small" @click="uninstallArmed = ''">取消</button>
                </template>
                <button v-else type="button" class="prod-btn is-small" @click="uninstallArmed = selected.id">
                  <Trash2 :size="12" /> 卸载
                </button>
              </div>
            </div>
          </div>
        </details>
      </section>

      <section v-else class="plugin-detail is-empty">
        <CircleAlert :size="24" />
        <b>没有匹配的插件</b>
        <p>调整搜索或筛选条件，或者清除筛选查看全部已安装插件。</p>
        <button type="button" class="prod-btn is-small" @click="clearFilters">清除筛选</button>
      </section>
    </div>
    </template>

    <template v-else>
      <div v-if="catalogStatus === 'loading' && !catalog" class="plugins-loading">
        <LoaderCircle :size="17" class="plugin-spin" /> 正在读取插件市场…
      </div>
      <div v-else-if="catalogStatus === 'error' && !catalog" class="plugins-empty" role="alert">
        <CircleAlert :size="24" />
        <b>无法读取插件市场</b>
        <p>{{ catalogError }}</p>
        <div class="plugins-empty-actions">
          <button type="button" class="prod-btn is-primary" @click="loadCatalog(true)">
            <RefreshCw :size="13" /> 重试
          </button>
        </div>
      </div>
      <div v-else-if="!catalog || !catalog.plugins.length" class="plugins-empty">
        <Store :size="24" />
        <b>市场里还没有插件</b>
        <p>索引已连接，但当前没有可安装条目。已安装插件不受影响。</p>
        <div class="plugins-empty-actions">
          <button type="button" class="prod-btn" @click="loadCatalog(true)">
            <RefreshCw :size="13" /> 刷新市场
          </button>
          <button type="button" class="prod-btn" @click="switchSurface('installed')">返回已安装</button>
        </div>
      </div>
      <div v-else class="plugins-workbench market-workbench">
        <aside class="plugin-rail" aria-label="插件市场">
          <div class="plugin-rail-search">
            <Search :size="13" />
            <input
              v-model="catalogQuery"
              type="search"
              placeholder="搜索市场插件、作者或分类"
              aria-label="搜索市场插件"
            />
            <button
              v-if="catalogQuery"
              type="button"
              class="plugin-rail-clear"
              title="清空搜索"
              @click="catalogQuery = ''"
            >
              <X :size="12" />
            </button>
          </div>
          <div v-if="catalogCategories.length > 2" class="plugin-rail-filters" role="group" aria-label="市场分类">
            <button
              v-for="category in catalogCategories"
              :key="category"
              type="button"
              :class="{ 'is-active': catalogCategory === category }"
              :aria-pressed="catalogCategory === category"
              @click="catalogCategory = category"
            >
              {{ category === 'all' ? '全部' : category }}
            </button>
          </div>
          <div class="plugin-rail-list">
            <button
              v-for="entry in filteredCatalog"
              :key="entry.id"
              type="button"
              class="plugin-row"
              :class="{ 'is-active': entry.id === catalogSelected?.id }"
              :aria-current="entry.id === catalogSelected?.id ? 'true' : undefined"
              @click="selectCatalog(entry.id)"
            >
              <span class="plugin-avatar is-small" :class="avatarTone({ id: entry.id } as PluginInfo)">
                <span class="plugin-avatar-letter">{{ pluginInitial({ id: entry.id, name: entry.name } as PluginInfo) }}</span>
              </span>
              <span class="plugin-row-body">
                <span class="plugin-row-title">
                  <span class="plugin-row-name">{{ entry.name }}</span>
                  <em>v{{ entry.latest.version }}</em>
                </span>
                <span class="plugin-row-desc">{{ entry.summary || entry.description || '没有写摘要' }}</span>
                <span class="plugin-row-tags">
                  <span class="plugin-status" :class="`is-${catalogState(entry).tone}`">
                    {{ catalogState(entry).label }}
                  </span>
                  <span v-if="entry.author" class="plugin-chip is-muted">{{ entry.author }}</span>
                </span>
              </span>
            </button>
            <p v-if="!filteredCatalog.length" class="plugin-rail-empty">
              没有匹配的插件。
              <button type="button" @click="clearCatalogFilters">清除筛选</button>
            </p>
          </div>
          <p class="plugin-rail-hint">市场安装会校验索引签名、发布签名、大小、SHA256、ZIP 清单和权限。</p>
        </aside>

        <section v-if="catalogSelected" class="plugin-detail">
          <header class="plugin-detail-head">
            <span class="plugin-avatar is-large" :class="avatarTone({ id: catalogSelected.id } as PluginInfo)">
              <span class="plugin-avatar-letter">{{ pluginInitial({ id: catalogSelected.id, name: catalogSelected.name } as PluginInfo) }}</span>
            </span>
            <div class="plugin-detail-title">
              <div class="plugin-title-line">
                <h2>{{ catalogSelected.name }}</h2>
                <span class="plugin-status" :class="`is-${catalogState(catalogSelected).tone}`">
                  {{ catalogState(catalogSelected).label }}
                </span>
                <span class="plugin-chip is-muted">v{{ catalogSelected.latest.version }}</span>
              </div>
              <p class="plugin-meta">
                <span v-if="catalogSelected.author">作者 {{ catalogSelected.author }}</span>
                <span v-if="catalogSelected.license">{{ catalogSelected.license }}</span>
                <span v-if="catalogSelected.latest.minAppVersion">
                  需文溯 ≥ {{ catalogSelected.latest.minAppVersion }}
                </span>
                <span>{{ catalogSelected.id }}</span>
              </p>
            </div>
            <div class="plugin-detail-actions">
              <button
                type="button"
                class="prod-btn is-primary"
                :disabled="busy === `catalog:${catalogSelected.id}` || ['installed', 'incompatible'].includes(catalogState(catalogSelected).key)"
                @click="installCatalogPlugin(catalogSelected)"
              >
                <LoaderCircle
                  v-if="busy === `catalog:${catalogSelected.id}`"
                  :size="13"
                  class="plugin-spin"
                />
                <Download v-else :size="13" />
                {{ catalogBusy(catalogSelected) ? '下载并校验…' : catalogPrimaryLabel(catalogSelected) }}
              </button>
            </div>
          </header>

          <p v-if="actionError" class="plugins-error" role="alert">{{ actionError }}</p>
          <p v-else-if="catalogError" class="plugins-error" role="alert">{{ catalogError }}</p>

          <p class="plugin-detail-desc">
            {{ catalogSelected.description || catalogSelected.summary || '这个插件没有写描述。' }}
          </p>

          <dl class="plugin-market-facts">
            <div>
              <dt>来源</dt>
              <dd>{{ catalogSourceHost(catalogSelected.latest.zip) }}</dd>
            </div>
            <div>
              <dt>包大小</dt>
              <dd>{{ catalogSelected.latest.size ? formatBytes(catalogSelected.latest.size) : '未声明' }}</dd>
            </div>
            <div>
              <dt>更新时间</dt>
              <dd>{{ formatCatalogDate(catalogSelected.latest.publishedAt) }}</dd>
            </div>
            <div>
              <dt>SHA256</dt>
              <dd><code>{{ catalogSelected.latest.sha256.slice(0, 12) }}…</code></dd>
            </div>
            <div>
              <dt>索引签名</dt>
              <dd>{{ catalog?.verified ? '已验证' : '未签名（开发期）' }}</dd>
            </div>
            <div>
              <dt>发布签名</dt>
              <dd>{{ catalogSignatureLabel(catalogSelected) }}</dd>
            </div>
          </dl>
          <p
            v-if="catalogSelected.latest.signatureError"
            class="plugin-detail-note"
          >
            {{ catalogSelected.latest.signatureError }}
          </p>

          <section class="plugin-section">
            <h3>权限</h3>
            <p v-if="!catalogSelected.latest.permissions.length" class="plugin-detail-note">不申请额外权限。</p>
            <ul v-else class="plugin-permission-list">
              <li v-for="permission in catalogSelected.latest.permissions" :key="permission">
                <div>
                  <b>{{ permissionLabel(permission) }}</b>
                  <p>{{ permissionDetail(permission) }}</p>
                </div>
                <code>{{ permission }}</code>
              </li>
            </ul>
          </section>

          <section
            v-if="catalogSelected.categories.length || catalogSelected.keywords.length"
            class="plugin-section"
          >
            <h3>分类</h3>
            <div class="plugin-feature-list">
              <span v-for="category in catalogSelected.categories" :key="`category-${category}`">
                {{ category }}
              </span>
              <span v-for="keyword in catalogSelected.keywords" :key="`keyword-${keyword}`">
                #{{ keyword }}
              </span>
            </div>
          </section>

          <section v-if="catalogSelected.latest.capabilities.length" class="plugin-section">
            <h3>能力</h3>
            <div class="plugin-feature-list">
              <span v-for="capability in catalogSelected.latest.capabilities" :key="capability">
                {{ capability }}
              </span>
            </div>
          </section>

          <section class="plugin-section">
            <h3>更新说明</h3>
            <p class="plugin-changelog">{{ catalogSelected.latest.changelog || '这一版没有提供更新说明。' }}</p>
          </section>

          <section v-if="catalogSelected.repository" class="plugin-section">
            <h3>仓库</h3>
            <button type="button" class="prod-btn is-small" @click="openLink(catalogSelected.repository)">
              <Github :size="12" /> 打开仓库
            </button>
          </section>

          <p class="plugin-detail-note">
            点击安装后会先下载并校验大小与 SHA256，再读取 ZIP 内清单确认 id/版本；任何一步失败都不会替换当前版本。
          </p>
        </section>

        <section v-else class="plugin-detail is-empty">
          <CircleAlert :size="24" />
          <b>没有匹配的插件</b>
          <p>调整搜索或分类，或者清除筛选查看全部市场条目。</p>
          <button type="button" class="prod-btn is-small" @click="clearCatalogFilters">清除筛选</button>
        </section>
      </div>
    </template>

    <details class="plugins-security">
      <summary>安全与边界</summary>
      <p>
        命令插件在独立 Worker 中运行，不能直接写笔记、联网或访问 Tauri IPC；面板插件在跨域
        sandbox iframe 中加载，只能通过声明的权限和白名单 RPC 读写宿主数据，不共享登录态。权限按插件声明逐项授权，启用即表示你信任它读取相应数据。
        插件状态和私有存储默认只保存在本机，不参与同步。
      </p>
    </details>

    <PluginPanelHost
      v-if="panelPreview"
      :plugin="panelPreview.plugin"
      :panel="panelPreview.panel"
      :params="{}"
      @close="panelPreview = null"
    />
  </div>
</template>
