<script setup lang="ts">
import { readText } from '@tauri-apps/plugin-clipboard-manager'
import { computed, onMounted, reactive, ref, watch } from 'vue'
import { useRouter } from 'vue-router'
import {
  BookOpen,
  ClipboardPaste,
  Cpu,
  FileAudio,
  FileText,
  LayoutGrid,
  Link2,
  ListVideo,
  LoaderCircle,
  Plus,
  ScanText,
  Settings2,
  Sparkles,
  Star,
  Video,
  X,
} from 'lucide-vue-next'

import BiliLoginDialog from '../components/production/BiliLoginDialog.vue'
import EngineAbilities from '../components/production/EngineAbilities.vue'
import ProductionArchitecture from '../components/production/ProductionArchitecture.vue'
import ProductionSubscriptions from '../components/production/ProductionSubscriptions.vue'
import ProductionTaskDialog from '../components/production/ProductionTaskDialog.vue'
import ProductionWizard from '../components/production/ProductionWizard.vue'
import TemplateCard from '../components/production/TemplateCard.vue'
import * as api from '../lib/api'
import { useModalDialog } from '../lib/modalDialog'
import { confirmAction } from '../stores/confirm'
import { ENGINE_PRESETS, engineTemplates, legacyTemplates, pipelineFor, promptByName } from '../lib/productionEngine'
import {
  buildQuickBiliRequest,
  extractBiliLink,
  formatDate,
  formatTokens,
  looksLikeBiliLink,
  mediaUrl,
  progressOf,
  sourceSummary,
  displayError,
  statusClass,
  jobStatusLabel,
  templateById,
} from '../lib/production'
import { refreshNotes } from '../stores/library'
import {
  activeJobs,
  loadProduction,
  production,
  productionUi,
  refreshJobs,
  refreshPrompts,
  refreshSettings,
  startProduction,
  visiblePrompts,
  visibleTemplates,
} from '../stores/production'
import type {
  BiliVideoPreview,
  ProductionConflict,
  ProductionJob,
  ProductionPrompt,
  ProductionTemplate,
  PromptVersion,
  VisualSkillInfo,
} from '../types'

const taskFilter = ref<'all' | 'running' | 'success' | 'failed' | 'auto'>('all')
const router = useRouter()
const knownSuccess = new Set<string>()
const notice = ref('')
const promptOpen = ref(false)
const promptSaving = ref(false)
const promptError = ref('')
const promptDraft = reactive({ id: '', name: '', description: '', system: '' })
const promptTab = ref<'edit' | 'versions'>('edit')
const promptVersions = ref<PromptVersion[]>([])
const selectedPromptVersion = ref<PromptVersion | null>(null)
const promptVersionLoading = ref(false)
const promptVersionError = ref('')
const promptRestoreVersion = ref(0)
const promptRestoreNotice = ref('')

// Quick production: one clipboard link -> default AI 成稿, no wizard. The
// preview is also what tells the user which video is about to be processed.
const quickUrl = ref('')
const quickSource = ref<'clipboard' | 'manual' | ''>('')
const quickPreview = ref<BiliVideoPreview | null>(null)
const quickPreviewUrl = ref('')
const quickResolving = ref(false)
const quickStarting = ref(false)
const quickError = ref('')
const quickVisualSkills = ref<VisualSkillInfo[]>([])
const quickVisualSkill = ref('')
const quickVisualSkillsLoading = ref(false)
let quickVisualSkillsRequest = 0
const quickVisualSkillsReady = computed(() => quickVisualSkills.value.filter((item) => item.ready))
const quickDefaultSkillLabel = computed(() => {
  const id = production.settings?.visualSkill || ''
  if (!id) return '原文溯自动导演'
  return quickVisualSkills.value.find((item) => item.id === id)?.name || id
})
const quickConflict = ref<ProductionConflict | null>(null)
let quickTimer: number | undefined
let quickSeq = 0
let clipboardChecked = false

async function refreshQuickVisualSkills(): Promise<void> {
  const request = ++quickVisualSkillsRequest
  quickVisualSkillsLoading.value = true
  try {
    const items = await api.productionVisualSkills()
    if (request !== quickVisualSkillsRequest) return
    quickVisualSkills.value = items
    if (quickVisualSkill.value && !items.some((item) => item.ready && item.id === quickVisualSkill.value)) {
      quickVisualSkill.value = ''
    }
  } catch {
    // Keep the last known list so the row keeps its geometry and selection.
  } finally {
    if (request === quickVisualSkillsRequest) quickVisualSkillsLoading.value = false
  }
}

const sourceCards = [
  { kind: 'bili', icon: Link2, title: 'B站链接', desc: '粘贴 BV / av / b23 链接，自动解析标题、UP 主和音频。', meta: '公开视频 · 无需登录' },
  { kind: 'favorites', icon: Star, title: 'B站收藏', desc: '登录后从收藏夹、稍后再看或历史里勾选素材。', meta: '需要登录' },
  { kind: 'file', icon: FileAudio, title: '本地音视频', desc: '拖入 mp4 / m4a / mp3，ffmpeg 只在本机提取音频。', meta: '需要 ffmpeg' },
  { kind: 'text', icon: ClipboardPaste, title: '粘贴文稿', desc: '已有转写稿、文章或会议记录，直接交给引擎。', meta: '最快 · 不消耗转写' },
]

// Home is a start surface, not a status dashboard. Everything below feeds the
// first fold: what the engine is doing right now, and what it produced.
const homeStats = computed(() => {
  const jobs = production.jobs
  const running = jobs.filter((job) => job.status === 'running' || job.status === 'queued')
  const failed = jobs.filter((job) => job.status === 'error' || job.status === 'interrupted')
  let tokens = 0
  let cost = 0
  for (const job of jobs) {
    tokens += job.usage.promptTokens + job.usage.completionTokens
    cost += job.usage.estimatedCost || 0
  }
  const today = new Date()
  const todayKey = `${today.getFullYear()}-${today.getMonth()}-${today.getDate()}`
  const todayDone = jobs.filter((job) => {
    if (job.status !== 'success') return false
    const date = new Date(job.updatedAt)
    return `${date.getFullYear()}-${date.getMonth()}-${date.getDate()}` === todayKey
  }).length
  return { running, failed, tokens, cost, todayDone }
})

const recentJobs = computed(() => production.jobs.slice(0, 6))
const quickModeId = ref<'ai-note' | 'tech-note'>('ai-note')
const dayLabel = (timestamp: number): string => {
  if (!timestamp) return '更早'
  const date = new Date(timestamp)
  const now = new Date()
  const key = (d: Date) => `${d.getFullYear()}-${d.getMonth()}-${d.getDate()}`
  if (key(date) === key(now)) return '今天'
  const yesterday = new Date(now)
  yesterday.setDate(now.getDate() - 1)
  if (key(date) === key(yesterday)) return '昨天'
  return `${date.getMonth() + 1} 月 ${date.getDate()} 日`
}
// Static mirror of the backend bili pipelines. The two mode cards render on
// the first frame with their final geometry, before templates arrive, so the
// quick-start section below never gets pushed down by data loading.
const ENGINE_FALLBACK_STEPS: Record<string, string[]> = {
  'ai-note': ['来源', '转写', 'AI 成稿', '视觉排版', '入库', '出处'],
  'tech-note': ['来源', '转写', '画面', '术语', 'AI 成稿', '视觉排版', '入库'],
}
function modeSteps(id: string): string[] {
  const template = production.templates.find((item) => item.id === id)
  return template ? pipelineFor(template, 'bili') : (ENGINE_FALLBACK_STEPS[id] ?? [])
}

const templateIcons: Record<string, unknown> = {
  'video-note': BookOpen,
  'text-note': FileText,
  'long-note': BookOpen,
  mindmap: LayoutGrid,
  drill: ListVideo,
  gameguide: BookOpen,
  'multi-style': LayoutGrid,
  series: LayoutGrid,
  trace: Sparkles,
  'multi-branch': LayoutGrid,
}

const engineModeCards = computed(() => ENGINE_PRESETS.map((preset) => ({
  preset,
  template: production.templates.find((item) => item.id === preset.id),
})))

const engineModeTemplates = computed(() => engineTemplates(visibleTemplates.value))
const legacyModeTemplates = computed(() => legacyTemplates(visibleTemplates.value))
const MODE_SOURCE_LABELS: Record<string, string> = {
  bili: 'B站',
  favorites: '收藏',
  file: '本地文件',
  text: '文稿',
}
const selectedEngineModeId = ref<'ai-note' | 'tech-note'>('ai-note')
const selectedEngineMode = computed(() => (
  engineModeTemplates.value.find((template) => template.id === selectedEngineModeId.value)
  ?? engineModeTemplates.value[0]
))
const selectedEnginePreset = computed(() => (
  ENGINE_PRESETS.find((preset) => preset.id === selectedEngineMode.value?.id)
  ?? ENGINE_PRESETS[0]
))
const defaultModeName = computed(() => {
  const id = production.settings?.defaultTemplate
  return (id ? templateById(production.templates, id)?.name : '') || 'AI 成稿'
})

watch(() => production.settings?.defaultTemplate, (id) => {
  if (id === 'ai-note' || id === 'tech-note') selectedEngineModeId.value = id
}, { immediate: true })

const ENGINE_VIEWS = ['architecture', 'templates', 'prompts', 'capabilities'] as const
const isEngineView = computed(() => (ENGINE_VIEWS as readonly string[]).includes(productionUi.view))

function openEngine(): void {
  productionUi.view = 'architecture'
}
const quickPromptName = computed(() => production.settings?.defaultPrompt?.trim() || '成稿 Agent')
const quickPromptSystem = computed(() => (
  promptByName(production.prompts, quickPromptName.value)?.system?.trim() ?? ''
))
const quickReady = computed(() => Boolean(
  quickPreview.value
  && quickPreviewUrl.value === quickUrl.value.trim()
  && !quickResolving.value,
))
const quickButtonLabel = computed(() => {
  if (quickStarting.value) return '正在创建任务'
  if (quickResolving.value) return '解析中'
  return quickReady.value ? '开始制作' : '解析并开始'
})
const taskFilters = [
  { id: 'all', label: '全部' },
  { id: 'running', label: '进行中' },
  { id: 'success', label: '已完成' },
  { id: 'failed', label: '失败 / 取消 / 中断' },
  { id: 'auto', label: '自动' },
] as const
const taskFilterCounts = computed(() => ({
  all: production.jobs.length,
  running: production.jobs.filter((job) => ['running', 'queued'].includes(job.status)).length,
  success: production.jobs.filter((job) => job.status === 'success').length,
  failed: production.jobs.filter((job) => ['error', 'cancelled', 'interrupted'].includes(job.status)).length,
  auto: production.jobs.filter((job) => job.options.auto).length,
}))
const taskEmptyText = computed(() => ({
  all: '还没有制作任务。从上面的素材或模式开始。',
  running: '现在没有等待或进行中的任务。',
  success: '还没有已完成的制作。',
  failed: '没有失败、取消或中断的任务。',
  auto: '还没有 UP 订阅自动创建的任务。',
}[taskFilter.value]))
const filteredJobs = computed(() => {
  if (taskFilter.value === 'all') return production.jobs
  if (taskFilter.value === 'failed') return production.jobs.filter((job) => ['error', 'cancelled', 'interrupted'].includes(job.status))
  if (taskFilter.value === 'auto') return production.jobs.filter((job) => job.options.auto)
  return production.jobs.filter((job) => (taskFilter.value === 'running' ? ['running', 'queued'].includes(job.status) : job.status === taskFilter.value))
})
// The task log is grouped by day so a hundred runs read as a history instead of
// one flat table: the newest day is what you came for, the rest scrolls away.
// Jobs are sorted by creation, so the group key has to be creation too, or the
// same day shows up twice when a retried job was updated on a later day.
const jobGroups = computed(() => {
  const groups: { label: string; jobs: ProductionJob[] }[] = []
  for (const job of filteredJobs.value) {
    const label = dayLabel(job.createdAt)
    const last = groups[groups.length - 1]
    if (last && last.label === label) last.jobs.push(job)
    else groups.push({ label, jobs: [job] })
  }
  return groups
})
const totals = computed(() => {
  let prompt = 0
  let completion = 0
  let cost = 0
  for (const job of production.jobs) {
    prompt += job.usage.promptTokens
    completion += job.usage.completionTokens
    cost += job.usage.estimatedCost || 0
  }
  return { tokens: prompt + completion, cost }
})
const promptGroups = computed(() => {
  const builtin = visiblePrompts.value.filter((item) => item.builtin)
  const custom = visiblePrompts.value.filter((item) => !item.builtin)
  return [
    { key: 'builtin', label: '内置配方', items: builtin },
    { key: 'custom', label: '自定义', items: custom },
  ].filter((group) => group.items.length > 0)
})

function notify(message: string): void {
  notice.value = message
  window.setTimeout(() => {
    if (notice.value === message) notice.value = ''
  }, 2400)
}


function beep(): void {
  try {
    const AudioCtor = window.AudioContext ?? (window as unknown as { webkitAudioContext?: typeof AudioContext }).webkitAudioContext
    if (!AudioCtor) return
    const context = new AudioCtor()
    const oscillator = context.createOscillator()
    const gain = context.createGain()
    oscillator.type = 'sine'
    oscillator.frequency.value = 880
    gain.gain.setValueAtTime(0.05, context.currentTime)
    gain.gain.exponentialRampToValueAtTime(0.0001, context.currentTime + 0.16)
    oscillator.connect(gain).connect(context.destination)
    oscillator.start()
    oscillator.stop(context.currentTime + 0.17)
  } catch {}
}

function notifyFinished(job: ProductionJob): void {
  const settings = production.settings
  if (!settings) return
  if (settings.sound) beep()
  if (!settings.notify) return
  if (!('Notification' in window)) return
  if (Notification.permission === 'granted') {
    new Notification(job.templateId === 'note-trace' ? '溯源完成' : '制作完成', { body: job.templateId === 'note-trace' ? `${job.title} 已更新事实库` : `${job.title} 已保存到笔记库` })
  }
}

function openSettingsTab(tab: string): void {
  void router.push(`/settings/${tab}`)
}

function openWizard(source = '', template = '', initialUrl = ''): void {
  productionUi.wizardSource = source
  productionUi.wizardTemplate = template
  productionUi.wizardInitialUrl = initialUrl
  productionUi.wizardOpen = true
  productionUi.taskId = ''
}

function resetQuick(): void {
  window.clearTimeout(quickTimer)
  quickSeq += 1
  quickUrl.value = ''
  quickSource.value = ''
  quickPreview.value = null
  quickPreviewUrl.value = ''
  quickResolving.value = false
  quickError.value = ''
  quickConflict.value = null
}

function scheduleQuickParse(): void {
  window.clearTimeout(quickTimer)
  quickPreview.value = null
  quickPreviewUrl.value = ''
  quickError.value = ''
  quickConflict.value = null
  const value = quickUrl.value.trim()
  if (!value || !looksLikeBiliLink(value)) return
  quickTimer = window.setTimeout(() => void resolveQuick(value), 520)
}

function onQuickInput(value: string): void {
  quickUrl.value = value
  quickSource.value = value.trim() ? 'manual' : ''
  scheduleQuickParse()
}

function clearQuick(): void {
  resetQuick()
}

async function resolveQuick(input = quickUrl.value): Promise<BiliVideoPreview | null> {
  const value = input.trim()
  if (!value) return null
  if (!looksLikeBiliLink(value)) {
    quickError.value = '只识别 B 站视频链接：BV 号、av 号、b23.tv 或 bilibili.com/video'
    return null
  }
  const seq = ++quickSeq
  quickResolving.value = true
  quickError.value = ''
  quickConflict.value = null
  let timeoutId: number | undefined
  try {
    const timeout = new Promise<never>((_, reject) => {
      timeoutId = window.setTimeout(() => reject(new Error('解析超时，请检查网络后重试')), 15000)
    })
    const parsed = await Promise.race([api.productionBiliPreview(value), timeout])
    if (seq !== quickSeq || quickUrl.value.trim() !== value) return null
    quickPreview.value = parsed
    quickPreviewUrl.value = value
    return parsed
  } catch (cause) {
    if (seq !== quickSeq || quickUrl.value.trim() !== value) return null
    quickPreview.value = null
    quickPreviewUrl.value = ''
    quickError.value = api.errorText(cause)
    return null
  } finally {
    if (timeoutId) window.clearTimeout(timeoutId)
    if (seq === quickSeq) quickResolving.value = false
  }
}

async function startQuick(): Promise<void> {
  if (quickStarting.value || quickResolving.value) return
  quickStarting.value = true
  quickError.value = ''
  quickConflict.value = null
  try {
    const preview = quickReady.value ? quickPreview.value : await resolveQuick()
    if (!preview) return
    const request = buildQuickBiliRequest(preview, quickPreviewUrl.value, {
      prompt: quickPromptName.value,
      noteTask: quickPromptSystem.value,
      searchProvider: production.settings?.searchProvider ?? 'deepseek',
      templateId: quickModeId.value,
      visualSkill: quickVisualSkill.value,
    })
    const conflict = await api.productionConflictCheck(request)
    if (conflict) {
      quickConflict.value = conflict
      quickError.value = `《${conflict.title}》在生成后被手改过。要覆盖并备份或另存为新笔记，请点「完整配置」。`
      return
    }
    await startProduction(request)
    notify(`已开始制作《${preview.title}》`)
    resetQuick()
  } catch (cause) {
    quickError.value = api.errorText(cause)
  } finally {
    quickStarting.value = false
  }
}

function quickToWizard(): void {
  openWizard('bili', 'ai-note', quickUrl.value.trim())
}

async function detectClipboardLink(): Promise<void> {
  if (productionUi.view !== 'home' || clipboardChecked || quickUrl.value.trim()) return
  clipboardChecked = true
  try {
    const text = await readText()
    if (!text || quickUrl.value.trim()) return
    const link = extractBiliLink(text)
    if (!link) return
    quickUrl.value = link
    quickSource.value = 'clipboard'
    await resolveQuick(link)
  } catch {
    // Clipboard can be empty or denied; the manual input still works.
  }
}

function templateSource(template: ProductionTemplate): string {
  if (template.sources.includes('bili')) return 'bili'
  if (template.sources.includes('text')) return 'text'
  return template.sources[0] ?? 'bili'
}

function openTask(job: ProductionJob): void {
  productionUi.taskId = job.id
}

function templateName(id: string): string {
  return templateById(production.templates, id)?.name ?? '历史任务'
}

/// Show the actual prompt on AI 成稿 tasks. The template name alone cannot tell
/// 成稿 Agent apart from 速览版/结构版, which is exactly the confusion worth avoiding.
function jobChainLabel(job: ProductionJob): string {
  if (job.templateId === 'whiteboard-research') return '白板研究 Agent'
  if (job.templateId === 'note-trace') return '笔记溯源 Agent'
  const name = templateName(job.templateId)
  if (job.templateId === 'ai-note' && job.options.prompt) return `${name} · ${job.options.prompt}`
  return name
}

function iconFor(id: string): unknown {
  return templateIcons[id] ?? BookOpen
}

function openPrompt(prompt?: ProductionPrompt): void {
  promptError.value = ''
  promptTab.value = 'edit'
  promptVersions.value = []
  selectedPromptVersion.value = null
  promptVersionError.value = ''
  promptRestoreVersion.value = 0
  promptRestoreNotice.value = ''
  if (prompt) {
    promptDraft.id = prompt.id
    promptDraft.name = prompt.name
    promptDraft.description = prompt.description
    promptDraft.system = prompt.system
  } else {
    promptDraft.id = ''
    promptDraft.name = ''
    promptDraft.description = ''
    promptDraft.system = ''
  }
  promptOpen.value = true
  if (prompt?.id) void loadPromptVersions(prompt.id)
}

function closePrompt(): void {
  if (promptSaving.value) return
  promptOpen.value = false
}

const { dialogRef: promptDialogRef, onDialogKeydown: onPromptDialogKeydown } = useModalDialog({
  open: () => promptOpen.value,
  close: closePrompt,
  canClose: () => !promptSaving.value,
  initialFocus: () => promptDialogRef.value?.querySelector<HTMLInputElement>('.prod-input') ?? null,
})

async function loadPromptVersions(promptId = promptDraft.id): Promise<void> {
  if (!promptId) return
  promptVersionLoading.value = true
  promptVersionError.value = ''
  try {
    promptVersions.value = await api.productionPromptVersions(promptId)
    if (!selectedPromptVersion.value || !promptVersions.value.some((item) => item.version === selectedPromptVersion.value?.version)) {
      const latest = promptVersions.value[0]
      if (latest) await viewPromptVersion(latest)
    }
  } catch (cause) {
    promptVersionError.value = api.errorText(cause)
  } finally {
    promptVersionLoading.value = false
  }
}

async function viewPromptVersion(version: PromptVersion): Promise<void> {
  if (!promptDraft.id) return
  promptVersionError.value = ''
  try {
    selectedPromptVersion.value = await api.productionPromptVersion(promptDraft.id, version.version)
  } catch (cause) {
    promptVersionError.value = api.errorText(cause)
  }
}

async function restorePromptVersion(): Promise<void> {
  if (!promptDraft.id || !promptRestoreVersion.value) return
  try {
    const restored = await api.productionRestorePromptVersion(promptDraft.id, promptRestoreVersion.value)
    promptDraft.name = restored.name
    promptDraft.description = restored.description
    promptDraft.system = restored.system
    promptRestoreVersion.value = 0
    promptRestoreNotice.value = `已恢复为 v${selectedPromptVersion.value?.version ?? ''}，并保存为一个新版本。`
    await refreshPrompts()
    await loadPromptVersions()
    promptTab.value = 'edit'
    notify(`配方「${restored.name}」已恢复`)
  } catch (cause) {
    promptVersionError.value = api.errorText(cause)
  }
}

function diffLines(before: string, after: string): Array<{ type: 'same' | 'add' | 'remove'; text: string }> {
  const a = before.split('\n')
  const b = after.split('\n')
  const table = Array.from({ length: a.length + 1 }, () => new Array<number>(b.length + 1).fill(0))
  for (let i = a.length - 1; i >= 0; i -= 1) {
    for (let j = b.length - 1; j >= 0; j -= 1) {
      table[i][j] = a[i] === b[j] ? table[i + 1][j + 1] + 1 : Math.max(table[i + 1][j], table[i][j + 1])
    }
  }
  const rows: Array<{ type: 'same' | 'add' | 'remove'; text: string }> = []
  let i = 0
  let j = 0
  while (i < a.length && j < b.length) {
    if (a[i] === b[j]) {
      rows.push({ type: 'same', text: a[i] })
      i += 1
      j += 1
    } else if (table[i + 1][j] >= table[i][j + 1]) {
      rows.push({ type: 'remove', text: a[i] })
      i += 1
    } else {
      rows.push({ type: 'add', text: b[j] })
      j += 1
    }
  }
  while (i < a.length) rows.push({ type: 'remove', text: a[i++] })
  while (j < b.length) rows.push({ type: 'add', text: b[j++] })
  return rows
}

const promptDiff = computed(() => diffLines(selectedPromptVersion.value?.system ?? '', promptDraft.system))
const promptShadowsBuiltin = computed(() => production.prompts.some((item) => item.builtin && item.name === promptDraft.name.trim()))

async function savePrompt(): Promise<void> {
  promptSaving.value = true
  promptError.value = ''
  try {
    const saved = await api.productionSavePrompt({
      id: promptDraft.id,
      name: promptDraft.name.trim(),
      description: promptDraft.description.trim(),
      system: promptDraft.system,
      builtin: false,
      createdAt: 0,
      updatedAt: Date.now(),
    })
    await refreshPrompts()
    production.settings = await api.productionSettings()
    promptOpen.value = false
    notify(`配方「${saved.name}」已保存`)
  } catch (cause) {
    promptError.value = api.errorText(cause)
  } finally {
    promptSaving.value = false
  }
}

async function removePrompt(prompt: ProductionPrompt): Promise<void> {
  if (prompt.builtin) return
  const ok = await confirmAction({
    title: `删除配方「${prompt.name}」？`,
    detail: '删除后不可恢复；同名的内置配方会重新生效。',
    confirmLabel: '删除配方',
    tone: 'danger',
  })
  if (!ok) return
  try {
    await api.productionDeletePrompt(prompt.id)
    await refreshPrompts()
    notify('配方已删除')
  } catch (cause) {
    notify(api.errorText(cause))
  }
}

async function setDefaultPrompt(prompt: ProductionPrompt): Promise<void> {
  try {
    production.settings = await api.productionSaveSettings({ defaultPrompt: prompt.name })
    notify(`默认写作配方已切到「${prompt.name}」`)
  } catch (cause) {
    notify(api.errorText(cause))
  }
}

function openLogin(): void {
  productionUi.loginOpen = true
}

async function onLoginSuccess(): Promise<void> {
  await refreshSettings()
  notify('B 站账号已连接')
}

async function onStarted(): Promise<void> {
  await refreshJobs()
  notify('制作已开始')
}

watch(
  () => production.jobs.map((job) => `${job.id}:${job.status}`).join('|'),
  async (_next, previous) => {
    if (!previous) {
      for (const job of production.jobs.filter((item) => item.status === 'success')) knownSuccess.add(job.id)
      return
    }
    let changed = false
    for (const job of production.jobs) {
      if (job.status === 'success' && !knownSuccess.has(job.id)) {
        knownSuccess.add(job.id)
        notifyFinished(job)
        changed = true
      }
    }
    if (changed) {
      await new Promise((resolve) => window.setTimeout(resolve, 300))
      await refreshNotes()
    }
  },
)

watch(
  () => productionUi.view,
  (view) => {
    if (view === 'home') void detectClipboardLink()
  },
)

const mainScroller = ref<HTMLElement | null>(null)

watch(
  () => productionUi.view,
  () => {
    mainScroller.value?.scrollTo({ top: 0 })
  },
  { flush: 'post' },
)

onMounted(async () => {
  for (const job of production.jobs.filter((item) => item.status === 'success')) knownSuccess.add(job.id)
  if ('Notification' in window && Notification.permission === 'default') void Notification.requestPermission()
  if (!production.loaded) await loadProduction()
  void refreshQuickVisualSkills()
  await detectClipboardLink()
})

watch(() => productionUi.view, (view) => {
  if (view === 'home') {
    void refreshQuickVisualSkills()
  }
})

</script>

<template>
  <div
    class="prod-layout"
    :class="{
      'is-architecture': productionUi.view === 'architecture',
      'is-engine': isEngineView,
      'is-home': productionUi.view === 'home',
      'is-subscriptions': productionUi.view === 'subscriptions',
    }"
  >
    <div ref="mainScroller" class="prod-main">
      <div class="prod-main-inner">
        <nav v-if="isEngineView" class="prod-engine-tabs" aria-label="引擎分区">
          <button type="button" :class="{ 'is-active': productionUi.view === 'architecture' }" @click="productionUi.view = 'architecture'">框架</button>
          <button type="button" :class="{ 'is-active': productionUi.view === 'templates' }" @click="productionUi.view = 'templates'">模式</button>
          <button type="button" :class="{ 'is-active': productionUi.view === 'prompts' }" @click="productionUi.view = 'prompts'">配方</button>
          <button type="button" :class="{ 'is-active': productionUi.view === 'capabilities' }" @click="productionUi.view = 'capabilities'">能力</button>
        </nav>
      <div v-if="notice" class="prod-banner is-toast" role="status" aria-live="polite">
        <span class="prod-banner-tag">提示</span>{{ notice }}
      </div>

      <template v-if="productionUi.view === 'home'">
        <!-- Home is one question and one answer: paste a link, pick how to
             write, start. Mode and source are choices inside that flow, not
             separate sections of the page. -->
        <section class="home-start">
          <header class="home-start-head">
            <h1>把素材交给引擎</h1>
            <p>粘贴一条 B 站链接，选怎么写，直接开始。引擎在本机读素材、调工具、写整篇笔记。</p>
          </header>

          <div class="home-url">
            <Link2 :size="18" />
            <input
              :value="quickUrl"
              type="text"
              spellcheck="false"
              placeholder="粘贴 B 站链接：BV… / av… / b23.tv / bilibili.com/video"
              aria-label="快捷制作的 B 站链接"
              @input="onQuickInput(($event.target as HTMLInputElement).value)"
              @keydown.enter.prevent="startQuick"
            />
            <button v-if="quickUrl" type="button" class="home-url-clear" aria-label="清空链接" @click="clearQuick"><X :size="14" /></button>
            <button
              type="button"
              class="home-go"
              :disabled="quickStarting || quickResolving || !quickUrl.trim()"
              @click="startQuick"
            >
              <LoaderCircle v-if="quickStarting || quickResolving" :size="16" class="prod-spin" />
              <span>{{ quickButtonLabel }}</span>
            </button>
          </div>

          <div v-if="quickPreview || quickResolving" class="home-detected">
            <span class="home-detected-thumb">
              <img v-if="quickPreview?.cover" :src="mediaUrl(quickPreview.cover)" alt="" referrerpolicy="no-referrer" loading="lazy" />
              <Video v-else :size="18" />
            </span>
            <div class="home-detected-copy">
              <b>{{ quickResolving ? '正在解析这个链接…' : quickPreview?.title }}</b>
              <span v-if="quickPreview">
                {{ quickPreview.author }} · {{ quickPreview.pages.length > 1 ? `${quickPreview.pages.length} 个分P` : '公开视频' }}
                <template v-if="quickSource === 'clipboard'"> · 来自剪贴板</template>
              </span>
            </div>
            <button type="button" class="home-detected-config" :disabled="!quickUrl.trim()" @click="quickToWizard">完整配置</button>
          </div>
          <div v-else class="home-url-foot">
            <span>不用选参数；成稿先进「待整理」，之后可以再归档。</span>
            <button type="button" class="home-detected-config" :disabled="!quickUrl.trim()" @click="quickToWizard">完整配置</button>
          </div>

          <div v-if="quickError" class="home-error" role="alert">
            <span>{{ quickError }}</span>
            <button v-if="quickConflict" type="button" @click="quickToWizard">去完整配置处理</button>
          </div>

          <div class="home-modes" role="radiogroup" aria-label="写作方式">
            <button
              v-for="item in engineModeCards"
              :key="item.preset.id"
              type="button"
              role="radio"
              :aria-checked="quickModeId === item.preset.id"
              class="home-mode"
              :class="{ 'is-on': quickModeId === item.preset.id }"
              @click="quickModeId = item.preset.id as 'ai-note' | 'tech-note'"
            >
              <span class="home-mode-top">
                <component :is="item.preset.id === 'ai-note' ? Sparkles : ScanText" :size="16" />
                <b>{{ item.template?.name ?? item.preset.name }}</b>
                <span v-if="item.preset.id === production.settings?.defaultTemplate" class="home-mode-tag">默认</span>
              </span>
              <span class="home-mode-role">{{ item.preset.role }}</span>
              <span class="home-mode-desc">{{ item.preset.description }}</span>
              <span class="home-mode-steps">
                <template v-for="(step, index) in modeSteps(item.preset.id)" :key="step">
                  <i v-if="index" aria-hidden="true" />{{ step }}
                </template>
              </span>
            </button>
          </div>
          <p class="home-modes-note">
            两种写法共用同一个引擎，只换读什么、怎么写。<button type="button" class="prod-link" @click="openEngine">看引擎怎么跑 →</button>
          </p>
          <label v-if="quickModeId === 'ai-note'" class="home-visual-field">
            <span>视觉 Skill</span>
            <select v-if="quickVisualSkillsReady.length" v-model="quickVisualSkill" class="home-visual-select">
              <option value="">沿用默认（{{ quickDefaultSkillLabel }}）</option>
              <option v-for="skill in quickVisualSkillsReady" :key="skill.id" :value="skill.id">{{ skill.name }} · {{ skill.runtime }}</option>
            </select>
            <select v-else class="home-visual-select" disabled aria-label="视觉 Skill">
              <option value="">{{ quickVisualSkillsLoading ? '正在读取视觉 Skill…' : '暂无可用视觉 Skill · 沿用默认' }}</option>
            </select>
            <small>仅本次任务 · 隔离工作区</small>
          </label>
        </section>

        <section class="home-other">
          <h2>别的进料口</h2>
          <div class="home-sources">
            <button
              v-for="source in sourceCards.filter((item) => item.kind !== 'bili')"
              :key="source.kind"
              type="button"
              class="home-source"
              @click="openWizard(source.kind, quickModeId)"
            >
              <component :is="source.icon" :size="16" />
              <span class="home-source-copy">
                <b>{{ source.title }}</b>
                <span>{{ source.meta }}</span>
              </span>
            </button>
          </div>
        </section>

        <section class="home-work">
          <header class="home-work-head">
            <h2>正在做和刚做完的</h2>
            <div class="home-work-stats">
              <span><b>{{ homeStats.running.length }}</b>进行中</span>
              <span><b>{{ homeStats.todayDone }}</b>今天完成</span>
              <span><b>{{ formatTokens(homeStats.tokens) }}</b>累计 tokens</span>
            </div>
            <button type="button" class="prod-link" @click="productionUi.view = 'tasks'">全部任务 →</button>
          </header>

          <div v-if="homeStats.running.length" class="home-running">
            <button v-for="job in homeStats.running" :key="job.id" type="button" class="home-run" @click="openTask(job)">
              <span class="home-run-head">
                <b>{{ job.title }}</b>
                <span>{{ jobStatusLabel(job) }} · {{ progressOf(job) }}%</span>
              </span>
              <span class="home-run-bar"><i :style="{ width: `${progressOf(job)}%` }" /></span>
              <span class="home-run-step">进行到「{{ job.currentStep || '准备' }}」</span>
            </button>
          </div>

          <div v-if="recentJobs.length" class="home-recent">
            <button v-for="job in recentJobs" :key="job.id" type="button" class="home-recent-row" @click="openTask(job)">
              <i class="prod-dot" :class="statusClass(job.status) === 'is-success' ? 'is-green' : statusClass(job.status) === 'is-error' ? 'is-red' : statusClass(job.status) === 'is-gold' ? 'is-gold' : 'is-blue'" />
              <span class="home-recent-title" :title="job.title">
                {{ job.title }}
                <span v-if="job.options.auto" class="prod-auto-badge">自动</span>
              </span>
              <span class="home-recent-meta">{{ jobChainLabel(job) }}</span>
              <span class="home-recent-status" :class="statusClass(job.status)">{{ jobStatusLabel(job) }}</span>
              <span class="home-recent-time">{{ formatDate(job.updatedAt) }}</span>
            </button>
          </div>
          <div v-else class="prod-empty">还没有制作任务。粘贴一条 B 站链接开始第一条。</div>
        </section>

        <details v-if="legacyModeTemplates.length" class="prod-legacy">
          <summary>
            <span>旧式流水线</span>
            <em>{{ legacyModeTemplates.length }} 个 · 单次生成，不走 Agent 循环</em>
          </summary>
          <p class="prod-legacy-note">这些是硬编码阶段的单次 LLM 生成；仍可用，但不会读取工具结果或自行改写段落。新制作优先用上面的两种写法。</p>
          <div class="prod-template-grid">
            <TemplateCard
              v-for="template in legacyModeTemplates"
              :key="template.id"
              :template="template"
              :icon="iconFor(template.id)"
              @select="openWizard(templateSource(template), template.id)"
            />
          </div>
        </details>
      </template>

      <template v-else-if="productionUi.view === 'tasks'">
        <!-- Tasks is a log, not a spreadsheet: filter, then read day by day.
             Every row is one job with its own status and cost; the day header
             is the only thing that groups them. -->
        <header class="log-head">
          <h1>任务</h1>
          <div class="log-filters" role="tablist" aria-label="筛选任务">
            <button
              v-for="filter in taskFilters"
              :key="filter.id"
              type="button"
              role="tab"
              :aria-selected="taskFilter === filter.id"
              :class="{ 'is-active': taskFilter === filter.id }"
              @click="taskFilter = filter.id"
            >
              {{ filter.label }}
              <span>{{ taskFilterCounts[filter.id] }}</span>
            </button>
          </div>
        </header>

        <div v-if="!filteredJobs.length" class="log-empty">{{ taskEmptyText }}</div>

        <div v-for="group in jobGroups" :key="group.label" class="log-day">
          <div class="log-day-head">
            <b>{{ group.label }}</b>
            <span>{{ group.jobs.length }} 个</span>
          </div>
          <button v-for="job in group.jobs" :key="job.id" type="button" class="log-row" @click="openTask(job)">
            <i class="prod-dot" :class="statusClass(job.status) === 'is-success' ? 'is-green' : statusClass(job.status) === 'is-error' ? 'is-red' : statusClass(job.status) === 'is-gold' ? 'is-gold' : 'is-blue'" />
            <span class="log-main">
              <span class="log-title" :title="job.title">
                {{ job.title }}
                <span v-if="job.options.auto" class="prod-auto-badge">自动</span>
              </span>
              <span class="log-meta">
                {{ jobChainLabel(job) }} · {{ sourceSummary(job.source) }}
                <template v-if="job.status === 'running'"> · 进行到「{{ job.currentStep || '准备' }}」</template>
              </span>
              <span v-if="job.status !== 'running' && job.error" class="log-error" :title="job.error">{{ displayError(job.error) }}</span>
            </span>
            <span class="log-side">
              <span class="log-status" :class="statusClass(job.status)">
                <span v-if="job.status === 'running' || job.status === 'queued'" class="log-progress"><i :style="{ width: `${progressOf(job)}%` }" /></span>
                {{ jobStatusLabel(job) }}
              </span>
              <span class="log-numbers">
                <span>{{ formatTokens(job.usage.promptTokens + job.usage.completionTokens) }}</span>
                <span>{{ formatDate(job.updatedAt) }}</span>
              </span>
            </span>
          </button>
        </div>
      </template>

      <template v-else-if="productionUi.view === 'templates'">
        <div class="prod-page-head mode-page-head">
          <div>
            <div class="prod-eyebrow">引擎 / 模式</div>
            <h1>选择制作模式</h1>
            <p>两种模式共用同一个 Rust Agent 循环。切换只改变素材准备、写作要求和产物处理。</p>
          </div>
          <div class="prod-page-actions"><button type="button" class="prod-btn" @click="openWizard()"><Plus :size="14" />新建制作</button></div>
        </div>

        <section class="prod-mode-workbench">
          <nav class="prod-mode-picker" aria-label="选择引擎模式">
            <header>
              <b>引擎模式</b>
              <span>{{ engineModeTemplates.length }} 个可用</span>
            </header>
            <button
              v-for="template in engineModeTemplates"
              :key="template.id"
              type="button"
              :aria-pressed="selectedEngineMode?.id === template.id"
              :class="{ 'is-active': selectedEngineMode?.id === template.id }"
              @click="selectedEngineModeId = template.id as 'ai-note' | 'tech-note'"
            >
              <span class="prod-mode-picker-icon"><component :is="iconFor(template.id)" :size="16" /></span>
              <span class="prod-mode-picker-copy">
                <span>
                  <b>{{ template.name }}</b>
                  <em v-if="template.id === production.settings?.defaultTemplate">默认</em>
                </span>
                <small>{{ ENGINE_PRESETS.find((preset) => preset.id === template.id)?.role }}</small>
                <span>{{ template.description }}</span>
              </span>
              <ArrowUpRight v-if="selectedEngineMode?.id === template.id" :size="14" />
            </button>
            <footer>
              <span>同一运行时</span>
              <span>同一循环</span>
              <span>只换插件</span>
            </footer>
          </nav>

          <article v-if="selectedEngineMode" class="prod-mode-detail">
            <header class="prod-mode-detail-head">
              <div>
                <span>当前模式 · {{ selectedEnginePreset.role }}</span>
                <h2>{{ selectedEngineMode.name }}</h2>
              </div>
              <span v-if="selectedEngineMode.id === production.settings?.defaultTemplate" class="prod-mode-default">默认模式</span>
            </header>
            <p class="prod-mode-description">{{ selectedEnginePreset.description }}</p>

            <dl class="prod-mode-properties">
              <div>
                <dt>写作要求</dt>
                <dd>{{ selectedEnginePreset.instruction }}</dd>
              </div>
              <div>
                <dt>上下文</dt>
                <dd>{{ selectedEnginePreset.context }}</dd>
              </div>
              <div>
                <dt>工具</dt>
                <dd>{{ selectedEnginePreset.tools }}</dd>
              </div>
              <div>
                <dt>产物</dt>
                <dd>{{ selectedEnginePreset.output }}</dd>
              </div>
            </dl>

            <div class="prod-mode-flow">
              <span class="prod-mode-flow-label">处理流程</span>
              <div>
                <template v-for="(step, index) in selectedEngineMode.pipeline" :key="step">
                  <span>{{ step }}</span>
                  <i v-if="index < selectedEngineMode.pipeline.length - 1">→</i>
                </template>
              </div>
            </div>

            <footer class="prod-mode-detail-foot">
              <span>来源 · {{ selectedEngineMode.sources.map((source) => MODE_SOURCE_LABELS[source] ?? source).join(' · ') }}</span>
              <button type="button" class="prod-btn is-primary" @click="openWizard(templateSource(selectedEngineMode), selectedEngineMode.id)">
                用此模式开始 <ArrowUpRight :size="13" />
              </button>
            </footer>
          </article>

          <aside class="prod-mode-runtime">
            <span class="prod-mode-runtime-kicker">共享运行时</span>
            <b>Rust Agent</b>
            <p>模型在本机读取素材、调用工具并根据观察继续写作。模式不会启动第二套循环。</p>
            <dl>
              <div><dt>本地工具</dt><dd>6 个</dd></div>
              <div><dt>回合上限</dt><dd>100</dd></div>
              <div><dt>进程</dt><dd>1 个</dd></div>
            </dl>
            <button type="button" class="prod-link" @click="openEngine">查看六层框架 <ArrowUpRight :size="12" /></button>
          </aside>
        </section>

        <details class="prod-mode-legacy">
          <summary>
            <span>
              <b>兼容旧任务的流水线</b>
              <small>固定阶段单次生成，不走 Agent 循环</small>
            </span>
            <em>{{ legacyModeTemplates.length }} 个</em>
          </summary>
          <p>保留这些入口只为继续运行旧订阅和旧任务。新制作优先使用上方的引擎模式。</p>
          <div class="prod-mode-legacy-list">
            <button
              v-for="template in legacyModeTemplates"
              :key="template.id"
              type="button"
              @click="openWizard(templateSource(template), template.id)"
            >
              <span class="prod-mode-legacy-icon"><component :is="iconFor(template.id)" :size="15" /></span>
              <span>
                <b>{{ template.name }}</b>
                <small>{{ template.description }}</small>
              </span>
              <span class="prod-mode-legacy-flow">{{ template.pipeline.join(' → ') }}</span>
              <em>使用 →</em>
            </button>
          </div>
        </details>
      </template>

      <template v-else-if="productionUi.view === 'prompts'">
        <div class="prod-page-head">
          <div><div class="prod-eyebrow">引擎 / 配方</div><h1>写作配方</h1><p>配方是本次写作要求的正文，只进入 user 消息，不替换 ZCode Agent 的 system。内置配方开箱可用；自定义配方可以新建、编辑和停用。</p></div>
          <div class="prod-page-actions"><button type="button" class="prod-btn" @click="openPrompt()"><Plus :size="14" />新建配方</button></div>
        </div>
        <div v-for="group in promptGroups" :key="group.key" class="prod-prompt-group">
          <div class="prod-prompt-group-head"><h2>{{ group.label }}</h2><span>{{ group.items.length }} 个</span></div>
          <div v-for="prompt in group.items" :key="prompt.id" class="prod-prompt-row" :class="{ 'is-default': production.settings?.defaultPrompt === prompt.name }">
            <span class="prod-prompt-name">{{ prompt.name }}</span>
            <span class="prod-prompt-desc">{{ prompt.description || '自定义配方' }}</span>
            <span style="display: flex; gap: 5px; justify-self: end">
              <button type="button" class="prod-btn is-small" :disabled="production.settings?.defaultPrompt === prompt.name" @click="setDefaultPrompt(prompt)">{{ production.settings?.defaultPrompt === prompt.name ? '默认' : '设为默认' }}</button>
              <button v-if="!prompt.builtin" type="button" class="prod-icon-btn" aria-label="编辑" @click="openPrompt(prompt)"><Settings2 :size="13" /></button>
              <button v-if="!prompt.builtin" type="button" class="prod-icon-btn" aria-label="删除" @click="removePrompt(prompt)"><X :size="13" /></button>
            </span>
          </div>
        </div>
        <div v-if="!visiblePrompts.some((prompt) => !prompt.builtin)" class="prod-prompt-group">
          <div class="prod-prompt-group-head"><h2>自定义</h2><span>0 个</span></div>
          <div class="prod-empty">还没有自定义配方。新建一个，或从内置配方复制后修改。</div>
        </div>
      </template>

      <ProductionArchitecture v-else-if="productionUi.view === 'architecture'" />
      <EngineAbilities v-else-if="productionUi.view === 'capabilities'" />
      <ProductionSubscriptions v-else-if="productionUi.view === 'subscriptions'" @login="openLogin" @changed="onStarted" />
    </div>

    </div>
    <aside v-if="!isEngineView" class="prod-rail">
      <div class="prod-rail-head"><span>制作引擎</span><span class="prod-engine-pill">本地</span></div>
      <div class="prod-engine-card">
        <div class="prod-engine-top"><Cpu :size="14" /><strong>Rust 任务引擎</strong><i class="prod-dot" :class="production.settings?.hasAiKey ? 'is-green' : 'is-gold'" /></div>
        <p>{{ activeJobs.length ? `${activeJobs.length} 个进行中` : '空闲' }} · 不常驻 HTTP 服务、不占端口</p>
      </div>
      <div class="prod-rail-section">
        <div class="prod-rail-label"><span>默认任务</span><button type="button" class="prod-link" @click="openSettingsTab('make')">设置</button></div>
        <dl class="prod-kv">
          <div><dt>模式</dt><dd>{{ defaultModeName }}</dd></div>
          <div><dt>配方</dt><dd>{{ production.settings?.defaultPrompt || '速览版' }}</dd></div>
        </dl>
      </div>
      <div class="prod-rail-section">
        <div class="prod-rail-label"><span>引擎能力</span><button type="button" class="prod-link" @click="openSettingsTab('ai')">设置</button></div>
        <dl class="prod-kv">
          <div><dt>AI</dt><dd>{{ production.settings?.aiModel || '未配置' }}</dd></div>
          <div><dt>ASR</dt><dd>{{ production.settings?.asrModel || '未配置' }}</dd></div>
          <div><dt>检索</dt><dd>{{ production.settings?.searchProvider || '未配置' }}</dd></div>
        </dl>
      </div>
      <div class="prod-rail-section">
        <div class="prod-rail-label"><span>入库</span></div>
        <div class="prod-note">手动任务可指定目录；自动任务先入「待整理」。</div>
      </div>
      <div class="prod-rail-section">
        <div class="prod-rail-label"><span>累计用量</span></div>
        <div class="prod-rail-usage"><strong>{{ formatTokens(totals.tokens) }}</strong><span>tokens</span><em>{{ totals.cost ? `≈ ¥ ${totals.cost.toFixed(2)}` : '—' }}</em></div>
        <div class="prod-note">金额按模型目录参考价估算。</div>
      </div>
      <div class="prod-rail-section">
        <div class="prod-rail-label"><span>连接</span></div>
        <div class="prod-note"><i class="prod-dot" :class="production.account ? 'is-green' : 'is-gold'" /> {{ production.account ? `B站：${production.account.name}` : 'B站：未登录（公开链接仍可用）' }}</div>
      </div>
    </aside>

    <ProductionWizard
      :open="productionUi.wizardOpen"
      :initial-source="productionUi.wizardSource"
      :initial-template="productionUi.wizardTemplate"
      :initial-url="productionUi.wizardInitialUrl"
      @close="productionUi.wizardOpen = false"
      @started="onStarted"
      @login="openLogin"
    />
    <ProductionTaskDialog :job-id="productionUi.taskId" @close="productionUi.taskId = ''" />
    <BiliLoginDialog :open="productionUi.loginOpen" @close="productionUi.loginOpen = false" @success="onLoginSuccess" />

    <div v-if="promptOpen" class="prod-overlay" @click.self="closePrompt">
      <div
        ref="promptDialogRef"
        class="prod-dialog"
        role="dialog"
        aria-modal="true"
        aria-labelledby="prodPromptTitle"
        tabindex="-1"
        @keydown="onPromptDialogKeydown"
      >
        <header class="prod-dialog-head">
          <div><div class="prod-eyebrow">引擎 / 配方</div><h2 id="prodPromptTitle">{{ promptDraft.id ? '编辑配方' : '新建配方' }}</h2></div>
          <button type="button" class="prod-icon-btn" aria-label="关闭" @click="closePrompt"><X :size="15" /></button>
        </header>
        <div v-if="promptDraft.id" class="prod-prompt-tabs">
          <button type="button" :class="{ 'is-active': promptTab === 'edit' }" @click="promptTab = 'edit'">编辑</button>
          <button type="button" :class="{ 'is-active': promptTab === 'versions' }" @click="promptTab = 'versions'; if (!promptVersions.length) void loadPromptVersions()">版本 <span>{{ promptVersions.length }}</span></button>
        </div>
        <div class="prod-dialog-body">
          <p v-if="promptShadowsBuiltin" class="prod-warning-line" style="margin: 0 0 10px">这个自定义配方与内置「{{ promptDraft.name }}」同名，会覆盖内置版本；删除自定义后会回落到内置。</p>
          <p v-if="promptRestoreNotice" class="prod-notice-line" style="margin: 0 0 10px">{{ promptRestoreNotice }}</p>
          <template v-if="promptTab === 'edit'">
            <div class="prod-options-grid">
              <label class="prod-field is-wide"><span>名称</span><input v-model="promptDraft.name" class="prod-input" placeholder="例如：我的行业观察" /></label>
              <label class="prod-field is-wide"><span>描述</span><input v-model="promptDraft.description" class="prod-input" placeholder="一句话说明这条配方" /></label>
              <label class="prod-field is-wide"><span>配方正文（进入 user 消息）</span><textarea v-model="promptDraft.system" class="prod-textarea" placeholder="例如：结论先行；只保留可验证的数字；技术名词保留英文。不要写“你是一名…”这类角色设定。" /></label>
            </div>
            <p class="prod-wizard-hint" style="margin: 6px 0 10px">system 始终是 ZCode Agent 基座 + 输出契约；配方只作为本次任务的写作要求追加到 user 消息。</p>
            <p v-if="promptError" class="prod-wizard-hint" style="color: var(--red)">{{ promptError }}</p>
          </template>
          <template v-else>
            <div v-if="promptVersionError" class="prod-error-box" style="margin-bottom: 10px"><p>{{ promptVersionError }}</p></div>
            <div v-if="promptVersionLoading" class="prod-wizard-hint">正在读取版本…</div>
            <div v-else-if="!promptVersions.length" class="prod-wizard-hint">还没有历史版本；保存一次后会生成 v1。</div>
            <div v-else class="prod-prompt-version-layout">
              <div class="prod-version-list">
                <button v-for="version in promptVersions" :key="version.version" type="button" class="prod-version-row" :class="{ 'is-selected': selectedPromptVersion?.version === version.version }" @click="viewPromptVersion(version)">
                  <b>v{{ version.version }} <span v-if="version.version === promptVersions[0]?.version" class="prod-badge is-blue">当前</span></b>
                  <span>{{ formatDate(version.createdAt) }}</span>
                  <small>{{ version.chars }} 字</small>
                </button>
              </div>
              <div class="prod-version-detail">
                <div v-if="selectedPromptVersion" class="prod-version-detail-head">
                  <div><b>v{{ selectedPromptVersion.version }} · {{ selectedPromptVersion.name }}</b><span>当前草稿 vs v{{ selectedPromptVersion.version }} · {{ selectedPromptVersion.chars }} 字</span></div>
                  <button type="button" class="prod-btn is-small" @click="promptRestoreVersion = selectedPromptVersion.version">恢复此版本</button>
                </div>
                <div v-if="selectedPromptVersion" class="prod-prompt-diff">
                  <div v-for="(line, index) in promptDiff" :key="index" class="prod-prompt-diff-row" :class="`is-${line.type}`"><span>{{ line.type === 'add' ? '+' : line.type === 'remove' ? '−' : ' ' }}</span><code>{{ line.text || ' ' }}</code></div>
                </div>
              </div>
            </div>
            <div v-if="promptRestoreVersion" class="prod-delete-confirm" style="margin-top: 10px">
              <div><b>恢复 v{{ promptRestoreVersion }}？</b><span>当前配方会被替换；恢复动作会保存成一个新版本，不会删除旧版本。</span></div>
              <button type="button" class="prod-btn is-small is-danger" @click="restorePromptVersion">确认恢复</button>
              <button type="button" class="prod-btn is-small" @click="promptRestoreVersion = 0">取消</button>
            </div>
          </template>
        </div>
        <footer class="prod-dialog-foot">
          <button type="button" class="prod-btn" @click="closePrompt">取消</button>
          <button v-if="promptTab === 'edit'" type="button" class="prod-btn is-primary" :disabled="promptSaving || !promptDraft.name.trim() || !promptDraft.system.trim()" @click="savePrompt"><LoaderCircle v-if="promptSaving" :size="13" class="prod-spin" />保存</button>
          <button v-else type="button" class="prod-btn is-primary" @click="promptTab = 'edit'">返回编辑</button>
        </footer>
      </div>
    </div>
  </div>
</template>

<style scoped>
.prod-spin { animation: prod-spin 1s linear infinite; }
.prod-mono { font-family: var(--mono); color: var(--ink-3); font-size: 12px; }
@keyframes prod-spin { to { transform: rotate(360deg); } }
</style>
