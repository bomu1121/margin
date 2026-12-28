<script setup lang="ts">
import { computed, onMounted, onUnmounted, reactive, ref, watch } from 'vue'
import { useRouter } from 'vue-router'
import QRCode from 'qrcode'
import { writeText } from '@tauri-apps/plugin-clipboard-manager'
import { open } from '@tauri-apps/plugin-dialog'
import { disable as disableAutostart, enable as enableAutostart } from '@tauri-apps/plugin-autostart'
import { CheckCircle2, Copy, FolderOpen, KeyRound, LoaderCircle, LogOut, QrCode, RefreshCw, Smartphone, Trash2, Upload } from 'lucide-vue-next'

import * as api from '../../lib/api'
import { engineTemplates, isEngineTemplate, legacyTemplates, promptNames } from '../../lib/productionEngine'
import SettingsSwitch from '../settings/SettingsSwitch.vue'
import {
  production,
  productionUi,
  refreshSettings,
  visiblePrompts,
  visibleTemplates,
} from '../../stores/production'
import type { AsrUsageSummary, AutoSettings, BalanceResult, GlossaryTerm, ModelOption, PriceQuote, ProductionSaveSettings, ProviderPreset, SaveAutoSettings, TestModelResult, UsageSummary, VisualSkillInfo } from '../../types'

const props = defineProps<{ embedded?: boolean; section?: string }>()

const emit = defineEmits<{ login: [] }>()
const router = useRouter()

const SECTION_ALIASES: Record<string, string> = { storage: 'data' }
const localActive = ref('ai')
const active = computed(() => {
  if (!props.embedded) return localActive.value
  const requested = props.section || 'ai'
  return SECTION_ALIASES[requested] ?? requested
})
const saving = ref(false)
const notice = ref('')
const error = ref('')
const syncStatus = ref<api.SyncState | null>(null)
const syncReport = ref<api.SyncReport | null>(null)
const syncHealth = ref<api.SyncHealth | null>(null)
const syncBusy = ref(false)
const syncHealthBusy = ref(false)
const syncError = ref('')
const syncNotice = ref('')
const syncForm = reactive({ serverUrl: '', token: '', vaultId: '', autoEnabled: true, autoMinutes: 1 })
const pairing = ref<api.PairingSession | null>(null)
const pairingQr = ref('')
const pairingBusy = ref(false)
const pairingError = ref('')
const pairingClock = ref(Date.now())
const pairedDevices = ref<api.PairingDevice[]>([])
const pairingDevicesBusy = ref(false)
const pairedDevicesError = ref('')
let syncTimer = 0
let syncHealthTimer = 0
let pairingClockTimer = 0
const syncFormDirty = ref(false)

function markSyncFormDirty(): void {
  syncFormDirty.value = true
}

function openStudioView(view: 'prompts' | 'subscriptions'): void {
  productionUi.view = view
  void router.push('/studio')
}
const autoSettings = ref<AutoSettings | null>(null)
const autoSaving = ref(false)
const autoNotice = ref('')
const autoForm = reactive({
  enabled: true,
  pauseOnBudget: true,
  maxPerCheck: 3,
  maxPerDay: 50,
  defaultIntervalMinutes: 30,
  closeToTray: false,
  autostart: false,
})
const providers = ref<ProviderPreset[]>([])
const models = ref<ModelOption[]>([])
const modelSearch = ref('')
const modelLoading = ref(false)
const modelSource = ref('')
const modelWarning = ref('')
const aiError = ref('')
const balance = ref<BalanceResult | null>(null)
const balanceLoading = ref(false)
const asrUsage = ref<AsrUsageSummary | null>(null)
const asrUsageLoading = ref(false)
const asrUsageError = ref('')
const asrUsageDays = ref(7)
const usageSummary = ref<UsageSummary | null>(null)
const testing = ref(false)
const testResult = ref<TestModelResult | null>(null)
const testError = ref('')
const priceQuote = ref<PriceQuote | null>(null)
const modelSort = ref<'recommended' | 'context' | 'input' | 'output'>('recommended')
const copyNotice = ref('')
let copyTimer = 0
let modelSeq = 0
let priceSeq = 0
let balanceSeq = 0

const form = reactive({
  aiProvider: 'deepseek',
  aiProtocol: 'openai',
  aiBaseUrl: '',
  aiModel: '',
  aiKey: '',
  aiExchangeRate: 7.2,
  monthlyBudgetCny: 0,
  asrEngine: 'mimo',
  asrBaseUrl: '',
  asrModel: '',
  asrKey: '',
  asrFallbackBaseUrl: '',
  asrFallbackModel: 'whisper-small',
  asrFallbackKey: '',
  searchProvider: 'deepseek',
  searchKey: '',
  ctextKey: '',
  searchMaxResults: 5,
  ragEnabled: true,
  ragBaseUrl: 'https://api.siliconflow.cn/v1',
  ragEmbeddingModel: 'BAAI/bge-m3',
  ragRerankModel: 'BAAI/bge-reranker-v2-m3',
  ragKey: '',
  visualEnabled: true,
  visualBaseUrl: '',
  visualModel: '',
  visualKey: '',
  visualSkill: '',
  visualLayout: false,
  defaultTemplate: 'ai-note',
  retries: 2,
  notify: true,
  sound: true,
  ffmpegPath: '',
  defaultPrompt: '速览版',
  glossary: [] as GlossaryTerm[],
})

const visualSkills = ref<VisualSkillInfo[]>([])
const visualSkillsBusy = ref(false)
const visualSkillNotice = ref('')
const visualSkillError = ref('')
const selectedVisualSkill = computed(() => visualSkills.value.find((item) => item.id === form.visualSkill))
const visualSkillSummary = computed(() => {
  const ready = visualSkills.value.filter((item) => item.ready).length
  return `${ready} / ${visualSkills.value.length} 个就绪`
})

async function loadVisualSkills(): Promise<void> {
  visualSkillsBusy.value = true
  visualSkillError.value = ''
  try {
    visualSkills.value = await api.productionVisualSkills()
  } catch (cause) {
    visualSkillError.value = api.errorText(cause)
  } finally {
    visualSkillsBusy.value = false
  }
}

async function importVisualSkill(): Promise<void> {
  visualSkillError.value = ''
  visualSkillNotice.value = ''
  try {
    const picked = await open({ directory: true, multiple: false, title: '选择视觉 Skill 目录' })
    if (typeof picked !== 'string' || !picked.trim()) return
    visualSkillsBusy.value = true
    const imported = await api.productionImportVisualSkill(picked)
    await loadVisualSkills()
    visualSkillNotice.value = imported.ready
      ? `已导入「${imported.name}」`
      : `已导入「${imported.name}」，但尚未就绪：${imported.issue}`
  } catch (cause) {
    visualSkillError.value = api.errorText(cause)
  } finally {
    visualSkillsBusy.value = false
  }
}

async function openVisualSkillsDir(): Promise<void> {
  visualSkillError.value = ''
  visualSkillNotice.value = ''
  try {
    const path = await api.productionOpenVisualSkillsDir()
    visualSkillNotice.value = `Skill 目录：${path}`
  } catch (cause) {
    visualSkillError.value = api.errorText(cause)
  }
}

function splitGlossaryList(value: string): string[] {
  return value
    .split(/[,，\n]/)
    .map((item) => item.trim())
    .filter(Boolean)
}

function setGlossaryList(term: GlossaryTerm, key: 'aliases' | 'context', value: string): void {
  term[key] = splitGlossaryList(value)
}

function onGlossaryListInput(term: GlossaryTerm, key: 'aliases' | 'context', event: Event): void {
  setGlossaryList(term, key, (event.target as HTMLInputElement).value)
}

function addGlossaryTerm(): void {
  form.glossary.push({ canonical: '', aliases: [], context: [], ambiguous: false })
}

function removeGlossaryTerm(index: number): void {
  form.glossary.splice(index, 1)
}

const asrPriceLabel = computed(() => (
  form.asrEngine === 'mimo' && form.asrModel === 'mimo-v2.5-asr'
    ? '¥0.5 / 小时 · 约 ¥0.0083 / 分钟'
    : '按模型目录价自动计算；未收录时标「未计价」'
))

const groups = [
  { key: 'ai', label: 'AI 模型', section: '引擎能力' },
  { key: 'asr', label: '语音识别', section: '引擎能力' },
  { key: 'search', label: '联网检索', section: '引擎能力' },
  { key: 'rag', label: 'RAG 检索', section: '引擎能力' },
  { key: 'visual', label: '视觉评审', section: '引擎能力' },
  { key: 'glossary', label: '术语校正', section: '引擎能力' },
  { key: 'make', label: '默认任务', section: '引擎默认' },
  { key: 'auto', label: '自动检查', section: '自动化' },
  { key: 'notify', label: '通知', section: '自动化' },
  { key: 'bili', label: 'B站账号', section: '账号与存储' },
  { key: 'sync', label: '云同步', section: '账号与存储' },
  { key: 'data', label: '数据与存储', section: '账号与存储' },
]
const groupedGroups = computed(() => {
  const sections: { label: string; groups: typeof groups }[] = []
  for (const group of groups) {
    const last = sections[sections.length - 1]
    if (last && last.label === group.section) last.groups.push(group)
    else sections.push({ label: group.section, groups: [group] })
  }
  return sections
})
const templates = computed(() => {
  const list = [...visibleTemplates.value]
  if (form.defaultTemplate && !list.some((item) => item.id === form.defaultTemplate)) {
    const current = production.templates.find((item) => item.id === form.defaultTemplate)
    if (current) list.unshift(current)
  }
  return [...engineTemplates(list), ...legacyTemplates(list)]
})
const promptOptions = computed(() => {
  const names = promptNames(visiblePrompts.value)
  if (form.defaultPrompt && !names.includes(form.defaultPrompt)) names.unshift(form.defaultPrompt)
  return names
})
const selectedProvider = computed(() => providers.value.find((item) => item.id === form.aiProvider))
const hasSavedKeyForForm = computed(() => Boolean(production.settings?.hasAiKey && production.settings.aiProvider === form.aiProvider))
const selectedModel = computed(() => models.value.find((item) => item.id === form.aiModel))
const selectedPrice = computed(() => selectedModel.value?.price ?? priceQuote.value)
const displayPrice = computed(() => selectedPrice.value)
const matchedModels = computed(() => {
  const query = modelSearch.value.trim().toLowerCase()
  if (!query) return models.value
  return models.value.filter((model) => model.id.toLowerCase().includes(query) || model.name.toLowerCase().includes(query))
})
const filteredModels = computed(() => {
  const list = [...matchedModels.value]
  if (modelSort.value !== 'recommended') {
    list.sort((a, b) => {
      if (modelSort.value === 'context') return compareOptional(a.contextLength > 0 ? a.contextLength : null, b.contextLength > 0 ? b.contextLength : null, 'desc') || a.id.localeCompare(b.id)
      const key = modelSort.value === 'input' ? 'inputCny' : 'outputCny'
      return compareOptional(a.price ? a.price[key] : null, b.price ? b.price[key] : null, 'asc') || a.id.localeCompare(b.id)
    })
  }
  return list.slice(0, 80)
})
const pinnedModel = computed(() => {
  const id = form.aiModel.trim()
  if (!id || modelSearch.value.trim()) return null
  const selected = models.value.find((item) => item.id === id)
  return selected && !filteredModels.value.some((item) => item.id === id) ? selected : null
})

function compareOptional(a: number | null, b: number | null, direction: 'asc' | 'desc'): number {
  if (a === null && b === null) return 0
  if (a === null) return 1
  if (b === null) return -1
  return direction === 'desc' ? b - a : a - b
}

function fill(): void {
  const settings = production.settings
  if (!settings) return
  form.aiProvider = settings.aiProvider
  form.aiProtocol = settings.aiProtocol
  form.aiBaseUrl = settings.aiBaseUrl
  form.aiModel = settings.aiModel
  form.aiExchangeRate = settings.aiExchangeRate
  form.monthlyBudgetCny = settings.monthlyBudgetCny
  priceQuote.value = null
  form.asrEngine = settings.asrEngine
  form.asrBaseUrl = settings.asrBaseUrl
  form.asrModel = settings.asrModel
  form.asrFallbackBaseUrl = settings.asrFallbackBaseUrl || ''
  form.asrFallbackModel = settings.asrFallbackModel || 'whisper-small'
  form.searchProvider = settings.searchProvider
  form.searchMaxResults = settings.searchMaxResults
  form.ragEnabled = settings.ragEnabled
  form.ragBaseUrl = settings.ragBaseUrl || 'https://api.siliconflow.cn/v1'
  form.ragEmbeddingModel = settings.ragEmbeddingModel || 'BAAI/bge-m3'
  form.ragRerankModel = settings.ragRerankModel || 'BAAI/bge-reranker-v2-m3'
  form.visualEnabled = settings.visualEnabled ?? true
  form.visualBaseUrl = settings.visualBaseUrl || ''
  form.visualModel = settings.visualModel || ''
  form.visualSkill = settings.visualSkill || ''
  form.visualLayout = settings.visualLayout ?? false
  form.defaultTemplate = settings.defaultTemplate
  form.retries = settings.retries
  form.notify = settings.notify
  form.sound = settings.sound
  form.ffmpegPath = settings.ffmpegPath
  form.defaultPrompt = settings.defaultPrompt
  form.glossary = (settings.glossary ?? []).map((term) => ({
    canonical: term.canonical,
    aliases: [...term.aliases],
    context: [...term.context],
    ambiguous: term.ambiguous,
  }))
}

watch(() => production.settings, fill, { immediate: true })

async function save(): Promise<void> {
  saving.value = true
  error.value = ''
  notice.value = ''
  const input: ProductionSaveSettings = {
    aiProvider: form.aiProvider,
    aiProtocol: form.aiProtocol,
    aiBaseUrl: form.aiBaseUrl,
    aiModel: form.aiModel,
    aiExchangeRate: form.aiExchangeRate,
    monthlyBudgetCny: form.monthlyBudgetCny,
    asrEngine: form.asrEngine,
    asrBaseUrl: form.asrBaseUrl,
    asrModel: form.asrModel,
    asrFallbackBaseUrl: form.asrFallbackBaseUrl,
    asrFallbackModel: form.asrFallbackModel,
    searchProvider: form.searchProvider,
    searchMaxResults: form.searchMaxResults,
    ctextKey: form.ctextKey,
    ragEnabled: form.ragEnabled,
    ragBaseUrl: form.ragBaseUrl,
    ragEmbeddingModel: form.ragEmbeddingModel,
    ragRerankModel: form.ragRerankModel,
    visualEnabled: form.visualEnabled,
    visualBaseUrl: form.visualBaseUrl,
    visualModel: form.visualModel,
    visualSkill: form.visualSkill,
    visualLayout: form.visualLayout,
    defaultTemplate: form.defaultTemplate,
    retries: form.retries,
    notify: form.notify,
    sound: form.sound,
    ffmpegPath: form.ffmpegPath,
    defaultPrompt: form.defaultPrompt,
    glossary: form.glossary,
  }
  if (form.aiKey.trim()) input.aiKey = form.aiKey.trim()
  if (form.asrKey.trim()) input.asrKey = form.asrKey.trim()
  if (form.asrFallbackKey.trim()) input.asrFallbackKey = form.asrFallbackKey.trim()
  if (form.searchKey.trim()) input.searchKey = form.searchKey.trim()
  if (form.ctextKey.trim()) input.ctextKey = form.ctextKey.trim()
  if (form.ragKey.trim()) input.ragKey = form.ragKey.trim()
  if (form.visualKey.trim()) input.visualKey = form.visualKey.trim()
  try {
    production.settings = await api.productionSaveSettings(input)
    form.aiKey = ''
    form.asrKey = ''
    form.asrFallbackKey = ''
    form.searchKey = ''
    form.ctextKey = ''
    form.ragKey = ''
    form.visualKey = ''
    notice.value = '设置已保存'
    void loadUsageSummary()
    window.setTimeout(() => { notice.value = '' }, 2200)
  } catch (cause) {
    error.value = api.errorText(cause)
  } finally {
    saving.value = false
  }
}

function formatCny(value: number): string {
  if (!Number.isFinite(value)) return '—'
  return `¥${value.toFixed(value < 0.01 ? 4 : 2)}`
}

function formatMoney(value: number): string {
  return `¥${value.toFixed(2)}`
}

function formatUsd(value: number): string {
  return `$${value.toFixed(value < 0.01 ? 4 : 2)}`
}

async function onProviderChange(): Promise<void> {
  const preset = selectedProvider.value
  form.aiProtocol = preset?.protocol ?? 'openai'
  form.aiBaseUrl = preset?.baseUrl ?? ''
  form.aiModel = preset?.defaultModel ?? ''
  form.aiKey = ''
  models.value = []
  modelSearch.value = ''
  modelSource.value = ''
  balance.value = null
  priceQuote.value = null
  modelWarning.value = ''
  aiError.value = ''
  testResult.value = null
  testError.value = ''
  await loadModels()
}

async function loadModels(): Promise<void> {
  if (!form.aiProvider) return
  const seq = ++modelSeq
  modelLoading.value = true
  aiError.value = ''
  try {
    const result = await api.productionModels(form.aiProvider, form.aiBaseUrl, form.aiKey)
    if (seq !== modelSeq) return
    models.value = result.models
    modelSource.value = result.source
    modelWarning.value = result.warning
    if (!form.aiModel && result.models[0]) form.aiModel = result.models[0].id
    await loadPrice()
  } catch (cause) {
    if (seq === modelSeq) aiError.value = api.errorText(cause)
  } finally {
    if (seq === modelSeq) modelLoading.value = false
  }
}

function chooseModel(model: ModelOption): void {
  form.aiModel = model.id
  priceQuote.value = model.price
  modelSearch.value = ''
  testResult.value = null
  testError.value = ''
}

watch(
  () => [form.aiProvider, form.aiBaseUrl, form.aiModel, form.aiKey],
  () => {
    testResult.value = null
    testError.value = ''
  },
)

watch(
  () => form.aiModel,
  (next) => {
    if (selectedModel.value?.id !== next) priceQuote.value = null
  },
)

async function testModel(): Promise<void> {
  if (!form.aiModel.trim()) {
    testError.value = '先选择或填写一个模型 ID'
    return
  }
  testing.value = true
  testError.value = ''
  testResult.value = null
  try {
    testResult.value = await api.productionTestModel(form.aiProvider, form.aiBaseUrl, form.aiModel, form.aiKey)
  } catch (cause) {
    testError.value = api.errorText(cause)
  } finally {
    testing.value = false
  }
}

async function loadPrice(force = false): Promise<void> {
  const model = form.aiModel.trim()
  const seq = ++priceSeq
  if (!model) {
    priceQuote.value = null
    return
  }
  const known = models.value.find((item) => item.id === model)
  if (known && !force) {
    priceQuote.value = known.price
    return
  }
  try {
    const quote = await api.productionPrice(form.aiProvider, model)
    if (seq === priceSeq) priceQuote.value = quote
  } catch {
    if (seq === priceSeq) priceQuote.value = null
  }
}

async function copyModelId(modelId: string): Promise<void> {
  // navigator.clipboard makes WebView2 show a "read clipboard" permission
  // prompt. The Tauri clipboard plugin writes directly through Rust.
  let copied = false
  try {
    await writeText(modelId)
    copied = true
  } catch {
    copied = false
  }
  copyNotice.value = copied ? `已复制 ${modelId}` : '复制失败，请手动选择模型 ID'
  window.clearTimeout(copyTimer)
  copyTimer = window.setTimeout(() => { copyNotice.value = '' }, 2200)
}

function formatContext(value: number): string {
  if (value >= 1_000_000) return `${(value / 1_000_000).toFixed(value % 1_000_000 === 0 ? 0 : 1)}M`
  if (value >= 1_000) return `${Math.round(value / 1_000)}K`
  return String(value)
}

function formatDate(value: number): string {
  if (!value) return '—'
  const date = new Date(value < 1_000_000_000_000 ? value * 1000 : value)
  if (Number.isNaN(date.getTime())) return '—'
  return `${date.getFullYear()}年${date.getMonth() + 1}月${date.getDate()}日`
}

async function queryBalance(): Promise<void> {
  const seq = ++balanceSeq
  balanceLoading.value = true
  aiError.value = ''
  try {
    const result = await api.productionBalance(form.aiProvider, form.aiBaseUrl, form.aiKey)
    if (seq === balanceSeq) balance.value = result
  } catch (cause) {
    if (seq === balanceSeq) {
      aiError.value = api.errorText(cause)
      balance.value = null
    }
  } finally {
    if (seq === balanceSeq) balanceLoading.value = false
  }
}

function formatAudioMinutes(seconds: number): string {
  return `${(seconds / 60).toFixed(1)} 分钟`
}

async function queryAsrUsage(): Promise<void> {
  asrUsageLoading.value = true
  asrUsageError.value = ''
  try {
    asrUsage.value = await api.productionAsrUsage(asrUsageDays.value)
  } catch (cause) {
    asrUsageError.value = api.errorText(cause)
    asrUsage.value = null
  } finally {
    asrUsageLoading.value = false
  }
}

async function loadUsageSummary(): Promise<void> {
  try {
    usageSummary.value = await api.productionUsageSummary()
  } catch {
    usageSummary.value = null
  }
}

async function logout(): Promise<void> {
  try {
    await api.productionBiliLogout()
    await refreshSettings()
    notice.value = '已退出 B 站账号'
  } catch (cause) {
    error.value = api.errorText(cause)
  }
}

async function loadAutoSettings(): Promise<void> {
  try {
    const settings = await api.productionAutoSettings()
    autoSettings.value = settings
    autoForm.enabled = settings.enabled
    autoForm.pauseOnBudget = settings.pauseOnBudget
    autoForm.maxPerCheck = settings.maxPerCheck
    autoForm.maxPerDay = settings.maxPerDay
    autoForm.defaultIntervalMinutes = settings.defaultIntervalMinutes
    autoForm.closeToTray = settings.closeToTray
    autoForm.autostart = settings.autostart
  } catch {
    autoSettings.value = null
  }
}

function toggleAutostart(): void {
  if (autoForm.autostart) autoForm.closeToTray = true
}

async function saveAutoSettings(): Promise<void> {  autoSaving.value = true
  autoNotice.value = ''
  error.value = ''
  if (autoForm.autostart) autoForm.closeToTray = true
  const previous = autoSettings.value
  const autostartChanged = Boolean(previous && previous.autostart !== autoForm.autostart)
  try {
    if (autostartChanged) {
      if (autoForm.autostart) await enableAutostart()
      else await disableAutostart()
    }
  } catch (cause) {
    error.value = `系统自启设置失败：${api.errorText(cause)}。可以稍后重试，或手动把文溯加入启动项。`
    autoSaving.value = false
    return
  }
  const input: SaveAutoSettings = {
    enabled: autoForm.enabled,
    pauseOnBudget: autoForm.pauseOnBudget,
    maxPerCheck: Math.max(1, Math.min(10, Number(autoForm.maxPerCheck) || 3)),
    maxPerDay: Math.max(1, Math.min(50, Number(autoForm.maxPerDay) || 50)),
    defaultIntervalMinutes: Math.max(10, Math.min(1440, Number(autoForm.defaultIntervalMinutes) || 30)),
    closeToTray: autoForm.closeToTray,
    autostart: autoForm.autostart,
  }
  try {
    autoSettings.value = await api.productionSaveAutoSettings(input)
    autoNotice.value = '自动检查设置已保存'
    window.setTimeout(() => { if (autoNotice.value) autoNotice.value = '' }, 2200)
  } catch (cause) {
    // 后端保存失败时把系统自启恢复成之前的状态，避免界面和真实启动项不一致。
    if (autostartChanged) {
      try {
        if (previous?.autostart) await enableAutostart()
        else await disableAutostart()
      } catch {}
    }
    error.value = api.errorText(cause)
  } finally {
    autoSaving.value = false
  }
}

function avatarUrl(face: string): string {
  if (face.startsWith("//")) return `https:${face}`
  if (face.startsWith("http://")) return `https://${face.slice(7)}`
  return face
}

async function loadSync(): Promise<void> {
  try {
    const status = await api.syncStatus()
    syncStatus.value = status
    // The 10s status refresh must not overwrite what the user is typing, but
    // it should still reflect a background migration of the server address.
    if (!syncFormDirty.value) {
      syncForm.serverUrl = status.serverUrl
      syncForm.vaultId = status.vaultId
      syncForm.autoEnabled = status.configured ? status.autoEnabled : true
      syncForm.autoMinutes = status.autoMinutes || 1
    }
    if (status.configured) {
      void loadPairedDevices()
    } else {
      pairedDevices.value = []
      pairedDevicesError.value = ''
    }
  } catch (cause) {
    syncError.value = api.errorText(cause)
  }
}

async function loadSyncHealth(): Promise<void> {
  if (syncHealthBusy.value) return
  syncHealthBusy.value = true
  try {
    syncHealth.value = await api.syncHealth()
  } catch (cause) {
    syncError.value = api.errorText(cause)
  } finally {
    syncHealthBusy.value = false
  }
}

async function saveSync(): Promise<void> {
  syncBusy.value = true
  syncError.value = ''
  syncNotice.value = ''
  try {
    syncForm.serverUrl = syncForm.serverUrl.trim()
    syncForm.vaultId = syncForm.vaultId.trim()
    await api.syncConfigure(syncForm.serverUrl, syncForm.token, syncForm.vaultId)
    await api.syncSetAuto(syncForm.autoEnabled, syncForm.autoMinutes)
    syncForm.token = ''
    syncFormDirty.value = false
    syncNotice.value = '已保存。自动同步已开启：本地改动几秒内推送，不需要再点任何按钮。'
    await loadSync()
    await loadSyncHealth()
  } catch (cause) {
    syncError.value = api.errorText(cause)
  } finally {
    syncBusy.value = false
  }
}

async function runSync(): Promise<void> {
  syncBusy.value = true
  syncError.value = ''
  syncNotice.value = ''
  try {
    syncReport.value = await api.syncNow()
    syncNotice.value = '同步完成'
    await loadSync()
    await loadSyncHealth()
  } catch (cause) {
    syncError.value = api.errorText(cause)
    await loadSync()
  } finally {
    syncBusy.value = false
  }
}

async function adoptRecommendedServer(): Promise<void> {
  const url = syncHealth.value?.recommendedUrl
  if (!url) return
  syncBusy.value = true
  syncError.value = ''
  syncNotice.value = ''
  try {
    await api.syncConfigure(url, '', syncForm.vaultId || syncStatus.value?.vaultId || '')
    await api.syncSetAuto(syncForm.autoEnabled, syncForm.autoMinutes)
    syncForm.serverUrl = url
    syncFormDirty.value = false
    syncNotice.value = `已切换到 ${url}，正在同步…`
    syncReport.value = await api.syncNow()
    syncNotice.value = `已切换到 ${url}，同步完成`
    await loadSync()
    await loadSyncHealth()
  } catch (cause) {
    syncError.value = api.errorText(cause)
    await loadSync()
  } finally {
    syncBusy.value = false
  }
}

async function createPairing(): Promise<void> {
  pairingBusy.value = true
  pairingError.value = ''
  syncNotice.value = ''
  try {
    const session = await api.syncCreatePairing(300)
    pairing.value = session
    pairingQr.value = await QRCode.toDataURL(session.payload, {
      width: 300,
      margin: 1,
      color: { dark: '#14171a', light: '#ffffff' },
    })
    pairingClock.value = Date.now()
  } catch (cause) {
    pairingError.value = api.errorText(cause)
  } finally {
    pairingBusy.value = false
  }
}

async function copyPairingCode(): Promise<void> {
  if (!pairing.value) return
  await writeText(pairing.value.code)
  syncNotice.value = '连接码已复制。请在手机的「设置 → 连接笔记库」中输入。'
}

async function loadPairedDevices(): Promise<void> {
  if (!syncStatus.value?.configured || pairingDevicesBusy.value) return
  pairingDevicesBusy.value = true
  pairedDevicesError.value = ''
  try {
    pairedDevices.value = await api.syncListDevices()
  } catch (cause) {
    pairedDevicesError.value = api.errorText(cause)
  } finally {
    pairingDevicesBusy.value = false
  }
}

async function revokePairedDevice(device: api.PairingDevice): Promise<void> {
  if (!window.confirm(`撤销“${device.name}”的同步权限？该手机需要重新输入连接码才能再次同步。`)) return
  pairedDevicesError.value = ''
  try {
    await api.syncRevokeDevice(device.id)
    syncNotice.value = `已撤销 ${device.name}`
    await loadPairedDevices()
  } catch (cause) {
    pairedDevicesError.value = api.errorText(cause)
  }
}

const pairingRemaining = computed(() => Math.max(0, Math.ceil(((pairing.value?.expiresAt || 0) - pairingClock.value) / 1000)))
const pairingExpired = computed(() => Boolean(pairing.value) && pairingRemaining.value <= 0)

function pairingRemainingLabel(): string {
  const seconds = pairingRemaining.value
  if (seconds <= 0) return '已过期'
  const minutes = Math.floor(seconds / 60)
  return minutes > 0 ? `${minutes} 分 ${seconds % 60} 秒` : `${seconds} 秒`
}

function deviceTime(ms: number): string {
  if (!ms) return '尚未同步'
  return new Date(ms).toLocaleString('zh-CN', { hour12: false })
}

const syncAge = computed(() => {
  const at = syncStatus.value?.lastSyncAt ?? 0
  if (!at) return '从未'
  const minutes = Math.floor((Date.now() - at) / 60_000)
  if (minutes < 1) return '刚刚'
  if (minutes < 60) return `${minutes} 分钟前`
  const hours = Math.floor(minutes / 60)
  if (hours < 48) return `${hours} 小时前`
  return `${Math.floor(hours / 24)} 天前`
})

const syncStale = computed(() => {
  const status = syncStatus.value
  if (!status?.configured || !status.autoEnabled) return false
  const at = status.lastSyncAt
  return !at || Date.now() - at > 60 * 60_000
})

function syncTime(ms: number): string {
  return ms ? new Date(ms).toLocaleString('zh-CN', { hour12: false }) : '从未'
}

onMounted(async () => {
  if (!production.loaded) await refreshSettings()
  try {
    providers.value = await api.productionProviders()
  } catch (cause) {
    error.value = api.errorText(cause)
  }
  void loadUsageSummary()
  void loadAutoSettings()
  void loadVisualSkills()
  void loadSync()
  void loadSyncHealth()
  void loadPairedDevices()
  syncTimer = window.setInterval(() => {
    void loadSync()
    if (active.value === 'sync' && document.visibilityState === 'visible') void loadPairedDevices()
  }, 10_000)
  pairingClockTimer = window.setInterval(() => {
    pairingClock.value = Date.now()
  }, 1_000)
  // Probing involves a network round trip; only do it while the user is
  // looking at the sync panel.
  syncHealthTimer = window.setInterval(() => {
    if (active.value === 'sync' && document.visibilityState === 'visible') void loadSyncHealth()
  }, 30_000)
  watch(active, (value) => {
    if (value === 'sync') {
      void loadSyncHealth()
      void loadPairedDevices()
    }
    if (value === 'asr' && production.settings?.hasAsrKey && !asrUsage.value && !asrUsageLoading.value) {
      void queryAsrUsage()
    }
  })
  if (production.settings) void loadModels()
})

onUnmounted(() => {
  if (syncTimer) window.clearInterval(syncTimer)
  if (syncHealthTimer) window.clearInterval(syncHealthTimer)
  if (pairingClockTimer) window.clearInterval(pairingClockTimer)
})
</script>

<template>
  <header v-if="!embedded" class="prod-page-head">
    <div>
      <div class="prod-eyebrow">引擎 / 设置</div>
      <h1>引擎与工作区</h1>
      <p>引擎能力、默认任务、自动化和本地数据；保存后立即生效。引擎框架和运行方式在「引擎 → 框架」。</p>
    </div>
  </header>
  <div class="prod-settings-layout" :class="{ 'is-embedded': embedded }">
    <nav v-if="!embedded" class="prod-settings-nav" aria-label="设置分类">
      <template v-for="section in groupedGroups" :key="section.label">
        <div class="prod-settings-nav-section">{{ section.label }}</div>
        <button v-for="group in section.groups" :key="group.key" type="button" :class="{ 'is-active': active === group.key }" @click="localActive = group.key">{{ group.label }}</button>
      </template>
    </nav>

    <div class="prod-settings-body" :class="{ 'settings-embed': embedded }">
      <div v-if="notice" class="prod-banner" style="margin-bottom: 10px"><span class="prod-banner-tag">完成</span>{{ notice }}</div>
      <div v-if="error" class="prod-error-box" style="margin-bottom: 10px"><p>{{ error }}</p></div>

      <section v-if="active === 'ai'" class="prod-settings-panel is-active">
        <div class="prod-panel-head"><h2>AI 模型</h2><p>选服务商、填 Key、拉取模型。价格优先用服务商返回值，缺失时按 models.dev 目录价折算；没有目录价就标未计价，不需要手动填写。</p></div>

        <div class="prod-provider-bar">
          <label class="prod-field"><span>服务商</span>
            <select v-model="form.aiProvider" class="prod-select" @change="onProviderChange">
              <option v-for="provider in providers" :key="provider.id" :value="provider.id">{{ provider.name }}</option>
            </select>
          </label>
          <div class="prod-provider-note">
            <span v-if="selectedProvider?.local" class="prod-badge">本地 · 不计费</span>
            <span v-else-if="selectedProvider?.catalogId" class="prod-badge is-blue">已收录价格</span>
            <span>{{ selectedProvider?.note }}</span>
          </div>
        </div>

        <div class="prod-form-grid">
          <label class="prod-field is-wide"><span>API Key <em v-if="hasSavedKeyForForm" class="prod-field-state">已保存</em></span>
            <input v-model="form.aiKey" type="password" class="prod-input" autocomplete="off" :placeholder="selectedProvider?.local ? '本地模型可留空' : hasSavedKeyForForm ? '已保存，留空不修改' : '粘贴 API Key'" />
          </label>
          <div class="prod-field is-wide prod-field-actions">
            <button type="button" class="prod-btn" :disabled="modelLoading" @click="loadModels">
              <LoaderCircle v-if="modelLoading" :size="13" class="prod-spin" /><RefreshCw v-else :size="13" />{{ modelLoading ? '正在获取' : '获取模型' }}
            </button>
            <button type="button" class="prod-btn" :disabled="testing || !form.aiModel" @click="testModel">
              <LoaderCircle v-if="testing" :size="13" class="prod-spin" /><CheckCircle2 v-else :size="13" />{{ testing ? '测试中' : '测试生成' }}
            </button>
            <button v-if="selectedProvider?.supportsBalance" type="button" class="prod-btn" :disabled="balanceLoading" @click="queryBalance">
              <LoaderCircle v-if="balanceLoading" :size="13" class="prod-spin" /><RefreshCw v-else :size="13" />查询余额
            </button>
            <a v-if="selectedProvider?.docsUrl" class="prod-link" href="#" @click.prevent="api.openExternalUrl(selectedProvider.docsUrl)">获取 Key / 文档</a>
          </div>
          <p v-if="aiError" class="prod-warning-line is-error">{{ aiError }}</p>
          <div v-if="testResult" class="prod-test-result">
            <CheckCircle2 :size="15" />
            <span><b>连接成功</b> · {{ testResult.latencyMs }} ms · {{ testResult.model }} · 回复「{{ testResult.reply }}」 · {{ testResult.promptTokens + testResult.completionTokens }} tokens</span>
          </div>
          <p v-if="testError" class="prod-warning-line is-error">{{ testError }}</p>
        </div>

        <div class="prod-model-section">
          <div class="prod-section-line">
            <span class="prod-section-title">模型</span>
            <span class="prod-section-hint">{{ models.length ? `${models.length} 个可用` : '先获取模型，或直接填写模型 ID' }}</span>
          </div>
          <div class="prod-model-current">
            <input v-model="form.aiModel" class="prod-input" placeholder="模型 ID，例如 deepseek-chat" @change="loadPrice()" />
            <span v-if="displayPrice" class="prod-model-current-price">{{ formatCny(displayPrice.inputCny) }} / {{ formatCny(displayPrice.outputCny) }}</span>
            <span v-else-if="selectedProvider?.local" class="prod-model-current-price is-muted">本地不计费</span>
            <span v-else class="prod-model-current-price is-muted">待查价</span>
          </div>
          <div v-if="models.length" class="prod-model-filter">
            <input v-model="modelSearch" class="prod-input" placeholder="搜索模型 ID 或名称…" />
            <div class="prod-model-sortbar">
              <div class="prod-model-sort" role="group" aria-label="模型排序">
                <button type="button" :class="{ 'is-active': modelSort === 'recommended' }" @click="modelSort = 'recommended'">推荐</button>
                <button type="button" :class="{ 'is-active': modelSort === 'context' }" @click="modelSort = 'context'">上下文</button>
                <button type="button" :class="{ 'is-active': modelSort === 'input' }" @click="modelSort = 'input'">输入价</button>
                <button type="button" :class="{ 'is-active': modelSort === 'output' }" @click="modelSort = 'output'">输出价</button>
              </div>
              <span class="prod-model-count">显示 {{ filteredModels.length }} / {{ models.length }}</span>
              <span v-if="copyNotice" class="prod-model-copy-note" role="status">{{ copyNotice }}</span>
            </div>
          </div>
          <div v-if="pinnedModel" class="prod-model-pinned">
            <span class="prod-model-pin-label">当前选择</span>
            <div class="prod-model-row is-selected">
              <button type="button" class="prod-model-select" @click="chooseModel(pinnedModel)">
                <span class="prod-model-name"><b>{{ pinnedModel.id }}</b><small v-if="pinnedModel.name && pinnedModel.name !== pinnedModel.id">{{ pinnedModel.name }}</small></span>
                <span class="prod-model-meta">
                  <span v-if="pinnedModel.contextLength">{{ formatContext(pinnedModel.contextLength) }} 上下文</span>
                  <span v-if="pinnedModel.price" class="prod-model-price">{{ formatCny(pinnedModel.price.inputCny) }} / {{ formatCny(pinnedModel.price.outputCny) }}</span>
                  <span v-else class="prod-model-price is-muted">未收录价格</span>
                </span>
              </button>
              <button type="button" class="prod-model-copy" aria-label="复制模型 ID" title="复制模型 ID" @click="copyModelId(pinnedModel.id)"><Copy :size="13" /></button>
            </div>
          </div>
          <div v-if="filteredModels.length" class="prod-model-list">
            <div v-for="model in filteredModels" :key="model.id" class="prod-model-row" :class="{ 'is-selected': model.id === form.aiModel }">
              <button type="button" class="prod-model-select" @click="chooseModel(model)">
                <span class="prod-model-name"><b>{{ model.id }}</b><small v-if="model.name && model.name !== model.id">{{ model.name }}</small></span>
                <span class="prod-model-meta">
                  <span v-if="model.contextLength">{{ formatContext(model.contextLength) }} 上下文</span>
                  <span v-if="model.price" class="prod-model-price">{{ formatCny(model.price.inputCny) }} / {{ formatCny(model.price.outputCny) }}</span>
                  <span v-else class="prod-model-price is-muted">未收录价格</span>
                </span>
              </button>
              <button type="button" class="prod-model-copy" aria-label="复制模型 ID" title="复制模型 ID" @click="copyModelId(model.id)"><Copy :size="13" /></button>
            </div>
          </div>
          <p v-else-if="!modelLoading && modelSearch" class="prod-wizard-hint">没有匹配「{{ modelSearch }}」的模型。</p>
          <p v-if="modelSource" class="prod-source-line">模型列表：{{ modelSource === 'provider' ? '服务商返回' : modelSource === 'catalog' ? '内置目录' : modelSource }} · 价格：服务商返回优先，缺失时用 models.dev 目录估算</p>
          <p v-if="modelWarning" class="prod-warning-line">{{ modelWarning }}</p>
        </div>

        <div v-if="displayPrice" class="prod-price-card">
          <div class="prod-price-head">
            <b>参考价</b>
            <span>每 100 万 token · 估算</span>
          </div>
          <div class="prod-price-grid">
            <div><span>输入</span><strong>{{ formatCny((displayPrice)!.inputCny) }}</strong><small>{{ formatUsd((displayPrice)!.inputUsd) }}</small></div>
            <div><span>输出</span><strong>{{ formatCny((displayPrice)!.outputCny) }}</strong><small>{{ formatUsd((displayPrice)!.outputUsd) }}</small></div>
            <div><span>缓存读</span><strong>{{ formatCny(displayPrice!.cacheReadPriced ? displayPrice!.cacheReadCny : displayPrice!.inputCny) }}</strong><small>{{ displayPrice!.cacheReadPriced ? '目录价' : '按输入价' }}</small></div>
            <div><span>缓存写</span><strong>{{ formatCny(displayPrice!.cacheWritePriced ? displayPrice!.cacheWriteCny : displayPrice!.inputCny) }}</strong><small>{{ displayPrice!.cacheWritePriced ? '目录价' : '按输入价' }}</small></div>
          </div>
          <p v-if="displayPrice!.note" class="prod-source-line">{{ displayPrice!.note }}</p>
          <p class="prod-source-line">来源 {{ (displayPrice)!.source }} · 更新于 {{ formatDate((displayPrice)!.updatedAt) }} · 汇率 1 USD = {{ (displayPrice)!.exchangeRate }} CNY · 实际账单以服务商为准</p>
        </div>
        <p v-else-if="form.aiModel && !selectedProvider?.local" class="prod-warning-line">目录里没有这个模型的价格，只会记录 token，不会显示假金额。</p>

        <details class="prod-advanced">
          <summary>高级：接口地址、协议与汇率</summary>
          <div class="prod-form-grid">
            <label class="prod-field is-wide"><span>接口地址</span><input v-model="form.aiBaseUrl" class="prod-input" :placeholder="selectedProvider?.baseUrl" /></label>
            <label class="prod-field"><span>协议</span>
              <select v-if="form.aiProvider === 'custom'" v-model="form.aiProtocol" class="prod-select"><option value="openai">OpenAI 兼容</option><option value="anthropic">Anthropic Messages</option><option value="gemini">Gemini</option></select>
              <input v-else class="prod-input" :value="form.aiProtocol" disabled />
            </label>
            <label class="prod-field"><span>美元兑人民币汇率</span><input v-model.number="form.aiExchangeRate" type="number" step="0.01" min="0.01" class="prod-input" /></label>
          </div>
          <p class="prod-wizard-hint">内置服务商的协议固定；自定义服务商才需要手选。汇率只影响估算展示，不参与扣费。</p>
        </details>

        <div class="prod-usage-card">
          <div class="prod-usage-head">
            <div><span class="prod-section-title">本月用量</span><small v-if="usageSummary">{{ usageSummary.month }} · 本地账本{{ usageSummary.actualJobs ? ` · ${usageSummary.actualJobs} 个实报` : '' }}</small></div>
            <span class="prod-usage-amount">{{ formatMoney(usageSummary?.spendCny ?? 0) }}<small v-if="usageSummary?.budgetCny"> / {{ formatMoney(usageSummary.budgetCny) }}</small></span>
          </div>
          <div v-if="usageSummary?.budgetCny" class="prod-budget-track"><span :class="{ 'is-over': usageSummary.percent >= 80 }" :style="{ width: Math.min(100, usageSummary.percent) + '%' }"></span></div>
          <p v-if="usageSummary?.budgetCny" class="prod-source-line" :class="{ 'is-warning': usageSummary.percent >= 80 }">
            已用 {{ usageSummary.percent.toFixed(1) }}%{{ usageSummary.percent >= 80 ? '，接近或超过本月预算（只提醒，不拦截）' : '' }}
          </p>
          <div v-if="usageSummary" class="prod-usage-stats">
            <span><b>{{ usageSummary.tokens.toLocaleString() }}</b> tokens</span>
            <span><b>{{ usageSummary.jobs }}</b> 个任务</span>
            <span><b>{{ usageSummary.pricedJobs }}</b> 个有价任务</span>
            <span v-if="usageSummary.actualJobs"><b>{{ usageSummary.actualJobs }}</b> 个实报任务</span>
            <span v-if="usageSummary.usageEvents"><b>{{ usageSummary.usageEvents }}</b> 次单次调用</span>
          </div>
          <div v-if="usageSummary?.byModel.length" class="prod-usage-models">
            <div v-for="row in usageSummary.byModel" :key="row.model"><span>{{ row.model }}</span><span>{{ row.tokens.toLocaleString() }} tokens</span><b>{{ formatMoney(row.spendCny) }}</b></div>
          </div>
          <p v-else class="prod-wizard-hint">本月任务没有记录 token 用量。</p>
          <div v-if="usageSummary?.recentEvents.length" class="prod-usage-events">
            <div class="prod-usage-events-head"><span>最近单次调用</span><small>最多 8 条</small></div>
            <div v-for="row in usageSummary.recentEvents" :key="row.id" class="prod-usage-event">
              <span class="prod-usage-event-label" :title="row.label">{{ row.label || row.kind }}</span>
              <span>{{ row.model || '未知模型' }} · {{ (row.promptTokens + row.completionTokens).toLocaleString() }} tok</span>
              <b>{{ row.estimatedCost > 0 ? formatCny(row.estimatedCost) : '未计价' }}</b>
              <time>{{ formatDate(row.createdAt) }}</time>
            </div>
          </div>
          <p class="prod-source-line">{{ usageSummary?.actualJobs ? '金额优先用服务商实报，ASR 按官方价、其余任务和单次调用按目录参考价估算；' : '金额 = token × 目录参考价，属于估算；' }}余额是账户级，不是单次任务账单。</p>
        </div>

        <div v-if="balance" class="prod-balance-card">
          <div class="prod-usage-head"><div><span class="prod-section-title">{{ balance.providerLabel }} 余额</span><small>{{ formatDate(balance.fetchedAt) }} 更新</small></div></div>
          <div class="prod-balance-entries">
            <div v-for="entry in balance.entries" :key="entry.label"><span>{{ entry.label }}</span><b>{{ entry.amount }} {{ entry.currency }}</b></div>
          </div>
        </div>

        <div class="prod-form-grid" style="margin-top: 12px">
          <label class="prod-field"><span>每月预算（元，0 = 不提醒）</span><input v-model.number="form.monthlyBudgetCny" type="number" step="1" min="0" class="prod-input" /></label>
        </div>
        <div class="prod-inline-actions"><button type="button" class="prod-btn is-primary" :disabled="saving" @click="save"><LoaderCircle v-if="saving" :size="13" class="prod-spin" />保存设置</button></div>
      </section>

      <section v-if="active === 'asr'" class="prod-settings-panel is-active">
        <div class="prod-panel-head"><h2>语音识别</h2><p>B站/本地音频的转写；文本来源不经过这里。</p></div>
        <div class="prod-form-grid">
          <label class="prod-field"><span>引擎</span><select v-model="form.asrEngine" class="prod-select"><option value="mimo">MiMo-V2.5</option><option value="openai-compatible">OpenAI 兼容</option></select></label>
          <label class="prod-field"><span>模型</span><input v-model="form.asrModel" class="prod-input" /></label>
          <label class="prod-field is-wide"><span>接口地址</span><input v-model="form.asrBaseUrl" class="prod-input" /></label>
          <label class="prod-field is-wide"><span>API Key</span><input v-model="form.asrKey" type="password" class="prod-input" :placeholder="production.settings?.hasAsrKey ? '已保存，留空不修改' : 'API Key'" /></label>
          <label class="prod-field is-wide"><span>ffmpeg 路径</span><input v-model="form.ffmpegPath" class="prod-input" placeholder="留空使用 PATH 里的 ffmpeg" /></label>
          <div class="prod-section-line" style="grid-column: 1 / -1">
            <span class="prod-section-title">本地兜底（可选）</span>
            <span class="prod-section-hint">主 ASR 拒答/失败时，改用你本机运行的 OpenAI 兼容转写服务</span>
          </div>
          <label class="prod-field is-wide"><span>本地接口地址</span><input v-model="form.asrFallbackBaseUrl" class="prod-input" placeholder="例如 http://127.0.0.1:8790/v1" /></label>
          <label class="prod-field"><span>本地模型名</span><input v-model="form.asrFallbackModel" class="prod-input" placeholder="whisper-small" /></label>
          <label class="prod-field"><span>本地 Key（可空）</span><input v-model="form.asrFallbackKey" type="password" class="prod-input" :placeholder="production.settings?.hasAsrFallbackKey ? '已保存，留空不修改' : '本地服务不需要 Key 可留空'" /></label>
          <div class="asr-auto-price">
            <span>计费</span>
            <b>{{ asrPriceLabel }}</b>
            <small>单价由模型自动带入，不需要手动维护</small>
          </div>
        </div>
        <details class="prod-notes">
          <summary>计费与转写边界</summary>
          <p class="prod-wizard-hint">MiMo 按官方 ¥0.5/小时自动计算；没有目录价的模型会标「未计价」，不需要你填价格。</p>
          <p class="prod-wizard-hint">MiMo 走 <code>chat/completions</code> 传 base64 音频；单次上限约 10MB，长音频会自动转 48kbps MP3。超过上限请缩短音频或改用 OpenAI 兼容转写。</p>
          <p class="prod-wizard-hint">本地兜底不打包模型：需要你自己运行 faster-whisper / whisper.cpp 等 OpenAI 兼容服务，提供 <code>POST /v1/audio/transcriptions</code>、返回 <code>{"text":"..."}</code>；主 ASR 失败时页边只把该音频分段发给这个地址，不会上传到第三方。</p>
        </details>
        <section class="asr-usage-card">
          <div class="asr-usage-head">
            <div>
              <b>官方用量（MiMo 日账）</b>
              <p>按 UTC 日期和 Key 聚合，调用官方 <code>/platform/usage/daily</code>；包含账号下所有 Key，不只是当前设备。</p>
            </div>
            <div class="asr-usage-actions">
              <select v-model.number="asrUsageDays" class="prod-select">
                <option :value="7">近 7 天</option>
                <option :value="30">近 30 天</option>
              </select>
              <button type="button" class="prod-btn" :disabled="asrUsageLoading" @click="queryAsrUsage">
                <LoaderCircle v-if="asrUsageLoading" :size="13" class="prod-spin" /><RefreshCw v-else :size="13" />查询官方用量
              </button>
            </div>
          </div>
          <p v-if="asrUsageError" class="prod-error">{{ asrUsageError }}</p>
          <template v-else-if="asrUsage">
            <div class="asr-usage-stats">
              <div><span>消耗</span><b>{{ formatCny(asrUsage.totalAmount) }}</b></div>
              <div><span>请求</span><b>{{ asrUsage.totalRequests.toLocaleString() }}</b></div>
              <div><span>音频</span><b>{{ formatAudioMinutes(asrUsage.totalAudioSeconds) }}</b></div>
              <div><span>范围</span><b>{{ asrUsage.startDate }} → {{ asrUsage.endDate }}</b></div>
            </div>
            <div class="asr-usage-keys">
              <div v-for="key in asrUsage.keys" :key="key.maskedApiKey">
                <code>{{ key.maskedApiKey }}</code>
                <span>{{ formatCny(key.amount) }} · {{ key.requests }} 次 · {{ formatAudioMinutes(key.audioSeconds) }}</span>
              </div>
            </div>
            <p class="prod-wizard-hint">{{ asrUsage.note }}</p>
          </template>
          <p v-else class="prod-wizard-hint">点击查询后显示官方金额、请求数和音频时长；不会保存或上传 API Key。</p>
        </section>
        <div class="prod-inline-actions"><button type="button" class="prod-btn is-primary" :disabled="saving" @click="save">保存设置</button></div>
      </section>

      <section v-if="active === 'search'" class="prod-settings-panel is-active">
        <div class="prod-panel-head"><h2>联网检索</h2><p>仅「速览与溯源」等研究型任务需要。</p></div>
        <div class="prod-form-grid">
          <label class="prod-field"><span>检索渠道</span><select v-model="form.searchProvider" class="prod-select"><option value="deepseek">DeepSeek Search</option><option value="zhipu">智谱 BigModel</option><option value="tavily">Tavily</option></select></label>
          <label class="prod-field"><span>每次最多结果</span><input v-model.number="form.searchMaxResults" type="number" min="1" max="10" class="prod-input" /></label>
          <label class="prod-field is-wide"><span>API Key</span><input v-model="form.searchKey" type="password" class="prod-input" :placeholder="form.searchProvider === 'deepseek' ? '可留空，复用 DeepSeek 模型 Key' : production.settings?.hasSearchKey ? '已保存，留空不修改' : 'API Key'" /></label>
          <label class="prod-field is-wide"><span>ctext API Key（可选）</span><input v-model="form.ctextKey" type="password" class="prod-input" :placeholder="production.settings?.hasCtextKey ? '已保存，留空不修改' : 'ctext 订阅 API Key；没有则 ctext 只保留候选链接'" /></label>
        </div>
        <details class="prod-notes">
          <summary>渠道与史料检索说明</summary>
          <p class="prod-wizard-hint">DeepSeek Search 使用官方 <code>/v1/tools/search</code>，与 DeepSeek 模型共用一个平台 Key；检索 Key 留空时会复用模型 Key。智谱/Tavily 仍需单独填检索 Key。</p>
          <p class="prod-wizard-hint">史料检索会优先查 Wikisource / Internet Archive；ctext 只走官方 JSON API（需要订阅 Key），不抓网页。</p>
        </details>
        <div class="prod-inline-actions"><button type="button" class="prod-btn is-primary" :disabled="saving" @click="save">保存设置</button></div>
      </section>

      <section v-if="active === 'rag'" class="prod-settings-panel is-active">
        <div class="prod-panel-head"><h2>RAG 检索 API</h2><p>问笔记的 dense + rerank 通道。DeepSeek 没有 embedding 接口，所以单独走一个 OpenAI-compatible embeddings + Cohere-style rerank 的 API；开启后必须配置完整；缺少 Key 或调用失败时问笔记会停止并提示，不会静默回退 BM25。</p></div>
        <div class="settings-toggle-row">
          <div class="settings-toggle-copy">
            <b>启用混合检索</b>
            <span>BM25 + 向量 + 重排。开启后需要完整配置；缺 Key 或调用失败会停止回答并提示，不会静默回退。</span>
          </div>
          <SettingsSwitch v-model="form.ragEnabled" label="启用混合检索" />
        </div>
        <div class="prod-form-grid" style="margin-top: 14px">
          <label class="prod-field is-wide"><span>Base URL</span><input v-model="form.ragBaseUrl" class="prod-input" placeholder="https://api.siliconflow.cn/v1" /></label>
          <label class="prod-field is-wide"><span>API Key <em v-if="production.settings?.hasRagKey" class="prod-field-state">已保存</em></span><input v-model="form.ragKey" type="password" class="prod-input" autocomplete="off" :placeholder="production.settings?.hasRagKey ? '已保存，留空不修改' : '粘贴 embedding / rerank 服务的 API Key'" /></label>
          <label class="prod-field"><span>Embedding 模型</span><input v-model="form.ragEmbeddingModel" class="prod-input" placeholder="BAAI/bge-m3" /></label>
          <label class="prod-field"><span>Rerank 模型</span><input v-model="form.ragRerankModel" class="prod-input" placeholder="BAAI/bge-reranker-v2-m3" /></label>
        </div>
        <details class="prod-notes">
          <summary>推荐配置与失败边界</summary>
          <p class="prod-wizard-hint">推荐 SiliconFlow：<code>https://api.siliconflow.cn/v1</code> + <code>BAAI/bge-m3</code> + <code>BAAI/bge-reranker-v2-m3</code>；这两个基础模型有免费额度，Pro 版按量计费。启用后会把笔记 chunk 文本和查询发给该 API 做 embedding/rerank；向量缓存只存本机，Key 不参与同步。未启用时才使用本地 BM25，并在聊天里明确标注；启用后没有 Key、限流或网络失败会直接停止回答，不降级。不要把 DeepSeek 的 Key 填在这里，DeepSeek 不提供 embeddings。</p>
        </details>
        <div class="prod-inline-actions"><button type="button" class="prod-btn is-primary" :disabled="saving" @click="save">保存设置</button></div>
      </section>

      <section v-if="active === 'visual'" class="prod-settings-panel is-active">
        <div class="prod-panel-head"><h2>视觉评审</h2><p>把真实渲染截图交给视觉模型做六维审美检查。几何验收只保证不溢出、不裁切；评审不合格的图会回到结构化视觉编辑重排，仍不合格就剔除，不阻断正文。</p></div>
        <div class="settings-toggle-row">
          <div class="settings-toggle-copy">
            <b>整篇笔记版式</b>
            <span>默认关闭：新笔记使用基于 Markdown 的旧视觉导演与配图，保留标注、目录、检索等完整笔记功能。开启后新笔记额外生成整篇阅读版式，可在笔记内切换查看；设置默认旧视觉 Skill 后优先走旧流程；历史笔记不批量重排。</span>
          </div>
          <SettingsSwitch v-model="form.visualLayout" label="整篇笔记版式" />
        </div>
        <div class="prod-option-section visual-skill-section">
          <h4>默认视觉 Skill · {{ visualSkillSummary }}</h4>
          <div class="prod-form-grid">
            <label class="prod-field is-wide">
              <span>配图生产方案</span>
              <select v-model="form.visualSkill" class="prod-select">
                <option value="">原文溯自动导演（8 种结构图型）</option>
                <option v-for="skill in visualSkills" :key="skill.id" :value="skill.id" :disabled="!skill.ready">
                  {{ skill.name }} · {{ skill.runtime }}{{ skill.ready ? '' : '（未就绪）' }}
                </option>
              </select>
            </label>
          </div>
          <p class="prod-wizard-hint">每个 Skill 在独立工作区运行，按自己的指令、脚本和设计系统输出自由 HTML / SVG / 位图，不强制套用旧 8 种图型。选定默认 Skill 后走旧视觉流程；Skill 失败只跳过本次视觉阶段并保留正文，不会静默回退到旧导演；单次任务可在新建向导里覆盖。</p>
          <div class="prod-inline-actions">
            <button type="button" class="prod-btn" :disabled="visualSkillsBusy" @click="importVisualSkill">
              <Upload :size="13" /> 导入 Skill 目录
            </button>
            <button type="button" class="prod-btn" :disabled="visualSkillsBusy" @click="loadVisualSkills">
              <RefreshCw :size="13" /> 刷新 Skill 列表
            </button>
            <button type="button" class="prod-btn" @click="openVisualSkillsDir">
              <FolderOpen :size="13" /> 打开 Skill 目录
            </button>
          </div>
          <div v-if="visualSkillNotice" class="prod-banner" style="margin: 8px 0"><span class="prod-banner-tag">Skill</span>{{ visualSkillNotice }}</div>
          <div v-if="visualSkillError" class="prod-error-box" style="margin: 8px 0"><p>{{ visualSkillError }}</p></div>
          <div class="visual-skill-list">
            <button
              v-for="skill in visualSkills"
              :key="skill.id"
              type="button"
              class="visual-skill-row"
              :class="{ 'is-selected': form.visualSkill === skill.id, 'is-blocked': !skill.ready }"
              @click="skill.ready && (form.visualSkill = skill.id)"
            >
              <span class="visual-skill-row-head">
                <b>{{ skill.name }}</b>
                <code>{{ skill.id }}</code>
                <em>{{ skill.runtime }}</em>
                <i>{{ skill.builtin ? '内置' : '外部' }}</i>
              </span>
              <span class="visual-skill-desc">{{ skill.description }}</span>
              <small v-if="!skill.ready">未就绪：{{ skill.issue }}</small>
              <small v-else-if="skill.source">来源：{{ skill.source }}</small>
            </button>
          </div>
          <p v-if="selectedVisualSkill" class="prod-wizard-hint">
            当前默认：{{ selectedVisualSkill.name }}（{{ selectedVisualSkill.runtime }}，最多 {{ selectedVisualSkill.maxVisuals }} 张/篇）。留空保存会恢复原来的自动导演。
          </p>
        </div>
        <div class="settings-toggle-row">
          <div class="settings-toggle-copy">
            <b>启用截图审美评审</b>
            <span>关闭后只做 1120 / 575 / 350 明暗几何验收，不调用视觉模型。</span>
          </div>
          <SettingsSwitch v-model="form.visualEnabled" label="启用截图审美评审" />
        </div>
        <div class="prod-form-grid" style="margin-top: 14px">
          <label class="prod-field is-wide"><span>Base URL</span><input v-model="form.visualBaseUrl" class="prod-input" placeholder="留空复用 RAG / 画面识别端点；例如 https://api.siliconflow.cn/v1" /></label>
          <label class="prod-field is-wide"><span>视觉模型</span><input v-model="form.visualModel" class="prod-input" placeholder="留空自动使用 Qwen/Qwen3-VL-32B-Instruct" /></label>
          <label class="prod-field is-wide"><span>API Key <em v-if="production.settings?.hasVisualKey" class="prod-field-state">已保存</em></span><input v-model="form.visualKey" type="password" class="prod-input" autocomplete="off" :placeholder="production.settings?.hasVisualKey ? '已保存，留空不修改' : '可留空复用 RAG / 画面识别 Key'" /></label>
        </div>
        <details class="prod-notes">
          <summary>评审方式与边界</summary>
          <p class="prod-wizard-hint">每张图会渲染 1120px 浅色、575px 浅色、575px 深色三张截图，按层级、留白、焦点、密度、忠实度、完成度六项打分；评审只改 JSON 规格，不写 HTML/CSS/SVG，也不会补造正文没有的事实。推荐 SiliconFlow 的 <code>Qwen/Qwen3-VL-32B-Instruct</code>，需要 OpenAI 兼容的 <code>image_url</code> 输入；OCR 模型（如 DeepSeek-OCR）不适合判断构图。</p>
          <p class="prod-wizard-hint">模型评审不等于人类盲评；接口失败或关闭时任务会明确标「审美未评审」，不会把几何通过说成审美通过。截图会发送到所填端点，Key 不参与云同步。</p>
        </details>
        <div class="prod-inline-actions"><button type="button" class="prod-btn is-primary" :disabled="saving" @click="save">保存设置</button></div>
      </section>

      <section v-if="active === 'make'" class="prod-settings-panel is-active">
        <div class="prod-panel-head"><h2>默认任务</h2><p>新任务默认走哪个引擎模式、用哪条写作配方；长任务失败可重试。</p></div>
        <div class="prod-form-grid">
          <label class="prod-field"><span>默认模式</span><select v-model="form.defaultTemplate" class="prod-select"><option v-for="template in templates" :key="template.id" :value="template.id">{{ template.name }}{{ isEngineTemplate(template.id) ? '' : '（旧式流水线）' }}{{ visibleTemplates.some((item) => item.id === template.id) ? '' : '（已隐藏）' }}</option></select></label>
          <label class="prod-field"><span>失败重试</span><select v-model.number="form.retries" class="prod-select"><option :value="0">不重试</option><option :value="1">1 次</option><option :value="2">2 次</option><option :value="3">3 次</option></select></label>
          <label class="prod-field is-wide"><span>默认写作配方</span><select v-model="form.defaultPrompt" class="prod-select"><option v-for="name in promptOptions" :key="name" :value="name">{{ name }}{{ visiblePrompts.some((item) => item.name === name) ? '' : '（已隐藏）' }}</option></select></label>
        </div>
        <details class="prod-notes" style="margin-top: 10px">
          <summary>默认配方如何生效</summary>
          <p class="prod-wizard-hint">AI 成稿会把它作为默认写作 brief，快捷制作、手动向导和自动订阅都跟随。引擎模式下配方只进入 user 消息，不替换 system；旧式流水线仍按旧机制把它当 system prompt。</p>
        </details>
        <div class="settings-row is-actions">
          <div class="settings-row-copy">
            <b>写作配方库</b>
            <span>新建、编辑、停用或恢复配方版本</span>
          </div>
          <button type="button" class="settings-ghost-btn" @click="openStudioView('prompts')">管理配方</button>
        </div>
        <div class="prod-inline-actions"><button type="button" class="prod-btn is-primary" :disabled="saving" @click="save">保存设置</button></div>
      </section>

      <section v-if="active === 'glossary'" class="prod-settings-panel is-active">
        <div class="prod-panel-head"><h2>术语校正</h2><p>技术笔记等带「术语校正」阶段的任务会用它纠正转写；只做确定性词表替换，不调用 LLM。</p></div>
        <div class="prod-section-line">
          <div>
            <p class="prod-wizard-hint">别名只在「规范名 / 别名 / 上下文」命中时替换，勾选「歧义」后必须命中上下文词，否则只进待确认。</p>
          </div>
          <button type="button" class="prod-btn is-small" @click="addGlossaryTerm">新增术语</button>
        </div>
        <div v-if="form.glossary.length" class="glossary-table">
          <div class="glossary-head-row" aria-hidden="true">
            <span>规范名</span>
            <span>识别别名</span>
            <span>上下文词</span>
            <span></span>
            <span></span>
          </div>
          <div v-for="(term, index) in form.glossary" :key="index" class="glossary-row">
            <input v-model="term.canonical" class="prod-input glossary-canonical" placeholder="例如 Claude" aria-label="规范名" />
            <input :value="term.aliases.join('，')" class="prod-input" placeholder="逗号分隔，例如 Cloud" aria-label="识别别名" @input="onGlossaryListInput(term, 'aliases', $event)" />
            <input :value="term.context.join('，')" class="prod-input" placeholder="出现这些词时才替换" aria-label="上下文词" @input="onGlossaryListInput(term, 'context', $event)" />
            <button
              type="button"
              class="glossary-flag"
              :class="{ 'is-on': term.ambiguous }"
              :aria-pressed="term.ambiguous"
              @click="term.ambiguous = !term.ambiguous"
            >歧义</button>
            <button type="button" class="prod-icon-btn" aria-label="删除术语" @click="removeGlossaryTerm(index)"><Trash2 :size="13" /></button>
          </div>
        </div>
        <p v-else class="prod-wizard-hint">还没有术语；保存后只对之后包含术语校正阶段的任务生效。</p>
        <div class="prod-inline-actions"><button type="button" class="prod-btn is-primary" :disabled="saving" @click="save">保存设置</button></div>
      </section>

      <section v-if="active === 'auto'" class="prod-settings-panel is-active">
        <div class="prod-panel-head"><h2>自动检查</h2><p>选定 UP 主更新后自动创建制作任务。检查只在应用运行时进行；结果先放到「待整理」。</p></div>
        <div v-if="autoNotice" class="prod-notice-line" style="margin-bottom: 10px">{{ autoNotice }}</div>
        <div v-if="autoSettings && autoSettings.monthlyBudgetCny > 0" class="prod-auto-budget" :class="{ 'is-warn': autoForm.pauseOnBudget && autoSettings.monthlySpendCny >= autoSettings.monthlyBudgetCny }">
          <div><b>本月已用 ¥{{ autoSettings.monthlySpendCny.toFixed(2) }} / 预算 ¥{{ autoSettings.monthlyBudgetCny.toFixed(2) }}</b><span>{{ autoForm.pauseOnBudget ? '达到预算后会暂停自动检查；手动检查也会被拦住。' : '只提醒，不拦截自动任务。' }}</span></div>
          <span class="prod-badge" :class="autoForm.pauseOnBudget && autoSettings.monthlySpendCny >= autoSettings.monthlyBudgetCny ? 'is-gold' : 'is-blue'">{{ autoForm.pauseOnBudget ? '预算闸门开启' : '只提醒' }}</span>
        </div>
        <section class="settings-group">
          <div class="settings-group-head">
            <h2>检查开关</h2>
            <p>自动检查只在你打开应用时运行，不会常驻后台。</p>
          </div>
          <div class="settings-toggle-row">
            <div class="settings-toggle-copy">
              <b>开启自动检查</b>
              <span>按间隔查询已订阅 UP 主；新视频先进入「待整理」，不会直接发布。</span>
            </div>
            <SettingsSwitch v-model="autoForm.enabled" label="开启自动检查" />
          </div>
          <div class="settings-toggle-row">
            <div class="settings-toggle-copy">
              <b>预算用完时暂停</b>
              <span>本月花费达到模型预算后，自动检查和手动检查都会被拦住。</span>
            </div>
            <SettingsSwitch v-model="autoForm.pauseOnBudget" label="预算用完时暂停" />
          </div>
        </section>
        <section class="settings-group">
          <div class="settings-group-head">
            <h2>频率与上限</h2>
            <p>间隔越短越及时，但请求 B 站也越频繁；每天上限按本地自然日计算。</p>
          </div>
          <div class="prod-form-grid is-three">
            <label class="prod-field"><span>默认检查间隔</span>
              <select v-model.number="autoForm.defaultIntervalMinutes" class="prod-select">
                <option :value="15">15 分钟</option><option :value="30">30 分钟</option><option :value="60">1 小时</option><option :value="120">2 小时</option><option :value="360">6 小时</option><option :value="720">12 小时</option>
              </select>
            </label>
            <label class="prod-field"><span>每次最多新任务</span><input v-model.number="autoForm.maxPerCheck" type="number" min="1" max="10" class="prod-input" /></label>
            <label class="prod-field"><span>每天最多新任务</span><input v-model.number="autoForm.maxPerDay" type="number" min="1" max="50" class="prod-input" /></label>
          </div>
        </section>
        <section class="settings-group">
          <div class="settings-group-head">
            <h2>托盘与启动</h2>
            <p>关闭窗口后是否继续驻留，以及登录系统后是否自动打开。</p>
          </div>
          <div class="settings-toggle-row">
            <div class="settings-toggle-copy">
              <b>关闭窗口时留在托盘</b>
              <span>从托盘图标可以重新打开窗口或彻底退出。</span>
            </div>
            <SettingsSwitch v-model="autoForm.closeToTray" label="关闭窗口时留在托盘" />
          </div>
          <div class="settings-toggle-row">
            <div class="settings-toggle-copy">
              <b>开机自动启动</b>
              <span>带 <code>--hidden</code> 启动；只有同时开启托盘驻留时才会隐藏窗口。</span>
            </div>
            <SettingsSwitch
              :model-value="autoForm.autostart"
              label="开机自动启动"
              @update:model-value="(value) => { autoForm.autostart = value; toggleAutostart() }"
            />
          </div>
          <details class="prod-notes">
            <summary>检查与退避规则</summary>
            <p class="prod-wizard-hint">每次检查串行请求 B 站；遇到登录过期、风控（412 / -352）会自动退避。自动检查结果只进入「待整理」，不会跳过人工确认。</p>
          </details>
        </section>
        <div class="prod-inline-actions">
          <button type="button" class="prod-btn is-primary" :disabled="autoSaving" @click="saveAutoSettings"><LoaderCircle v-if="autoSaving" :size="13" class="prod-spin" />保存自动检查设置</button>
          <button type="button" class="prod-btn" @click="openStudioView('subscriptions')"><RefreshCw :size="13" />管理 UP 订阅</button>
        </div>
        <p v-if="autoSettings && !autoSettings.biliLoggedIn" class="prod-warning-line">B 站未登录时自动检查不会发出请求；先在「B站账号」里扫码。</p>
      </section>

      <section v-if="active === 'bili'" class="prod-settings-panel is-active">
        <div class="prod-panel-head"><h2>B站账号</h2><p>公开链接不需要登录；收藏夹、稍后再看需要。</p></div>
        <div class="prod-account-card">
          <img
            v-if="production.account?.face"
            class="prod-account-avatar prod-account-image"
            :src="avatarUrl(production.account.face)"
            alt=""
            referrerpolicy="no-referrer"
            loading="lazy"
          />
          <span v-else class="prod-account-avatar">{{ production.account?.name?.slice(0, 1) || '?' }}</span>
          <span class="prod-account-copy">
            <b>{{ production.account?.name || '未登录' }}</b>
            <span>{{ production.account ? `UID ${production.account.mid}` : '公开链接仍可用' }}</span>
          </span>
          <span v-if="production.account" class="prod-badge is-blue" style="margin-left: auto">已连接</span>
        </div>
        <div class="prod-inline-actions">
          <button type="button" class="prod-btn" @click="emit('login')"><KeyRound :size="13" />扫码登录 / 重新登录</button>
          <button v-if="production.account" type="button" class="prod-btn" @click="logout"><LogOut :size="13" />退出登录</button>
        </div>
      </section>

      <section v-if="active === 'sync'" class="prod-settings-panel is-active">
        <div class="prod-panel-head"><h2>云同步</h2><p>保存后自动同步，不需要手动点按钮：本地改动几秒内推送，远端按下面的间隔拉取。冲突自动处理。</p></div>

        <div class="prod-pair-card">
          <div class="prod-pair-head">
            <div class="prod-pair-title">
              <span class="prod-pair-icon" aria-hidden="true"><Smartphone :size="18" /></span>
              <div>
                <h2>连接手机</h2>
                <p>在文溯手机版输入一次性连接码即可。连接后手机自动获得自己的同步凭证，不需要 VPN、服务器地址或 Token。</p>
              </div>
            </div>
            <button type="button" class="prod-btn is-primary" :disabled="pairingBusy || !syncStatus?.configured" @click="createPairing">
              <LoaderCircle v-if="pairingBusy" :size="13" class="prod-spin" /><QrCode v-else :size="14" />生成连接码
            </button>
          </div>

          <div v-if="pairing" class="prod-pair-grid" :class="{ 'is-expired': pairingExpired }">
            <div class="prod-pair-qr">
              <img v-if="pairingQr" :src="pairingQr" alt="手机配对二维码" />
            </div>
            <div class="prod-pair-detail">
              <span class="prod-pair-label">一次性连接码</span>
              <button type="button" class="prod-pair-code" title="复制连接码" @click="copyPairingCode">
                <b>{{ pairing.code }}</b><Copy :size="14" />
              </button>
              <p v-if="!pairingExpired" class="prod-pair-meta">还有 {{ pairingRemainingLabel() }} 有效 · 只可使用一次</p>
              <p v-else class="prod-warning-line is-error">连接码已过期，请重新生成。</p>
              <p class="prod-pair-steps">1. 打开手机「文溯」→「设置」→「连接笔记库」<br />2. 输入上面的连接码，完成首次同步<br />3. 之后无需再次配对，联网自动同步</p>
              <div class="prod-inline-actions">
                <button type="button" class="prod-btn" :disabled="pairingExpired" @click="copyPairingCode"><Copy :size="13" />复制连接码</button>
                <button type="button" class="prod-btn" :disabled="pairingBusy" @click="createPairing"><RefreshCw :size="13" />换一个</button>
              </div>
            </div>
          </div>
          <p v-if="!syncStatus?.configured" class="prod-wizard-hint">先完成下方同步服务初始化，才能为手机生成连接码。</p>
          <p v-if="pairingError" class="prod-warning-line is-error">{{ pairingError }}</p>
        </div>

        <div class="prod-pair-devices">
          <div class="prod-pair-devices-head">
            <div>
              <h2>已连接的手机</h2>
              <p>每台手机使用独立凭证，可在这里单独撤销。</p>
            </div>
            <button type="button" class="prod-btn" :disabled="pairingDevicesBusy || !syncStatus?.configured" @click="loadPairedDevices">
              <LoaderCircle v-if="pairingDevicesBusy" :size="13" class="prod-spin" /><RefreshCw v-else :size="13" />刷新
            </button>
          </div>
          <p v-if="pairedDevicesError" class="prod-warning-line is-error">{{ pairedDevicesError }}</p>
          <p v-if="!pairedDevices.length" class="prod-pair-empty">还没有已连接的手机。</p>
          <div v-for="device in pairedDevices" :key="device.id" class="prod-pair-device">
            <span class="prod-pair-device-icon"><Smartphone :size="15" /></span>
            <div class="prod-pair-device-copy">
              <b>{{ device.name }}</b>
              <span>配对 {{ deviceTime(device.createdAt) }} · 最近同步 {{ deviceTime(device.lastSeenAt) }}</span>
            </div>
            <button type="button" class="prod-btn is-danger" @click="revokePairedDevice(device)"><Trash2 :size="13" />撤销</button>
          </div>
        </div>

        <details class="prod-advanced">
          <summary>高级：同步服务器与当前设备凭据</summary>
          <div class="settings-group-head">
            <h2>服务器与身份</h2>
            <p>同一笔记库 ID 对应同一份操作日志；Token 只保存在本机，不会写入手机连接码。</p>
          </div>
          <div v-if="syncHealth?.configured" class="prod-sync-health" :class="syncHealth.current.ok ? 'is-ok' : 'is-bad'">
            <span class="prod-sync-dot" aria-hidden="true"></span>
            <div class="prod-sync-body">
              <p class="prod-sync-title">
                <strong>{{ syncHealth.current.ok ? '服务器可达' : '服务器不可达' }}</strong>
                <span>{{ syncHealth.current.url }}</span>
                <span v-if="syncHealth.current.ok">{{ syncHealth.current.latencyMs }}ms</span>
                <span v-else-if="syncHealth.current.status">HTTP {{ syncHealth.current.status }}</span>
              </p>
              <p class="prod-sync-hint">
                {{ syncHealth.hint }}
                <template v-if="!syncHealth.current.ok && syncHealth.current.error">（{{ syncHealth.current.error }}）</template>
              </p>
              <p v-if="syncHealth.current.legacy" class="prod-sync-warn">当前使用的是已停用的旧同步地址。</p>
              <p v-if="syncHealth.recommendedUrl" class="prod-sync-warn">检测到可用地址：{{ syncHealth.recommendedUrl }}</p>
            </div>
            <div class="prod-sync-actions">
              <button v-if="syncHealth.recommendedUrl" type="button" class="prod-btn is-primary" :disabled="syncBusy" @click="adoptRecommendedServer">切换到可用地址</button>
              <button type="button" class="prod-btn" :disabled="syncHealthBusy" @click="loadSyncHealth"><LoaderCircle v-if="syncHealthBusy" :size="13" class="prod-spin" /><RefreshCw v-else :size="13" />重新体检</button>
            </div>
          </div>
          <div class="prod-form-grid">
            <label class="prod-field is-wide"><span>服务器地址</span>
              <input v-model="syncForm.serverUrl" class="prod-input" placeholder="https://119.91.210.85" autocomplete="off" @input="markSyncFormDirty" />
            </label>
            <label class="prod-field"><span>笔记库 ID</span>
              <input v-model="syncForm.vaultId" class="prod-input" placeholder="sync-server create-vault 输出" autocomplete="off" @input="markSyncFormDirty" />
            </label>
            <label class="prod-field"><span>Token <em v-if="syncStatus?.hasToken" class="prod-field-state">已保存</em></span>
              <input v-model="syncForm.token" type="password" class="prod-input" autocomplete="off" placeholder="留空不修改" @input="markSyncFormDirty" />
            </label>
          </div>
          <div class="settings-group-head" style="margin-top: 22px">
            <h2>自动同步</h2>
            <p>本地改动几秒内推送；远端按间隔拉取。手动同步只用于立即对齐。</p>
          </div>
          <div class="settings-toggle-row">
            <div class="settings-toggle-copy">
              <b>保持自动同步</b>
              <span>关闭后仍可手动同步，但不会在后台推送或拉取。</span>
            </div>
            <div class="settings-sync-inline">
              <label>远端每 <input v-model.number="syncForm.autoMinutes" type="number" min="1" max="1440" class="prod-input" @input="markSyncFormDirty" /> 分钟拉取</label>
              <SettingsSwitch
                :model-value="syncForm.autoEnabled"
                label="保持自动同步"
                @update:model-value="(value) => { syncForm.autoEnabled = value; markSyncFormDirty() }"
              />
            </div>
          </div>
          <div class="prod-inline-actions">
            <button type="button" class="prod-btn is-primary" :disabled="syncBusy" @click="saveSync"><LoaderCircle v-if="syncBusy" :size="13" class="prod-spin" /><CheckCircle2 v-else :size="13" />保存配置</button>
            <button type="button" class="prod-btn" :disabled="syncBusy || !syncStatus?.configured" @click="runSync"><RefreshCw :size="13" />手动同步一次</button>
          </div>
        </details>

        <div class="settings-group-head">
          <h2>同步状态</h2>
          <p>桌面端改动会在后台自动推送；手机下次联网时拉取。</p>
        </div>
        <p v-if="syncStatus" class="prod-wizard-hint" style="margin-top: 9px">设备 {{ syncStatus.deviceId.slice(0, 8) }} · 游标 {{ syncStatus.cursor }} · 上次同步 {{ syncAge }}（{{ syncTime(syncStatus.lastSyncAt) }}）</p>
        <p v-if="syncStale" class="prod-warning-line is-error">自动同步已经很久没有成功：上次同步在 {{ syncAge }}。上面显示“服务器可达”才说明传输是通的。</p>
        <p v-if="syncReport" class="prod-wizard-hint">推送 {{ syncReport.pushed }} · 拉取 {{ syncReport.pulled }} · 应用 {{ syncReport.applied }} · 冲突留档 {{ syncReport.conflicts }}</p>
        <p v-if="syncNotice" class="prod-banner" style="margin-top: 9px">{{ syncNotice }}</p>
        <p v-if="syncStatus?.lastError" class="prod-warning-line is-error">上次错误：{{ syncStatus.lastError }}</p>
        <p v-if="syncError" class="prod-warning-line is-error">{{ syncError }}</p>
      </section>

      <section v-if="active === 'notify'" class="prod-settings-panel is-active">
        <div class="prod-panel-head"><h2>通知</h2><p>长任务结束后提醒一次。</p></div>
        <section class="settings-group">
          <div class="settings-group-head">
            <h2>提醒方式</h2>
            <p>只在长任务完成或失败时提醒一次；不用于普通保存、同步或订阅检查。</p>
          </div>
          <div class="settings-toggle-row">
            <div class="settings-toggle-copy">
              <b>发系统通知</b>
              <span>由操作系统弹出通知；应用在后台或被最小化时也能看到。</span>
            </div>
            <SettingsSwitch v-model="form.notify" label="发系统通知" />
          </div>
          <div class="settings-toggle-row">
            <div class="settings-toggle-copy">
              <b>播放提示音</b>
              <span>通知出现时播放一声短提示音；系统静音时不会响。</span>
            </div>
            <SettingsSwitch v-model="form.sound" label="播放提示音" />
          </div>
        </section>
        <div class="prod-inline-actions"><button type="button" class="prod-btn is-primary" :disabled="saving" @click="save">保存设置</button></div>
      </section>
    </div>
  </div>
</template>

<style scoped>
.prod-spin { animation: prod-spin 1s linear infinite; }
@keyframes prod-spin { to { transform: rotate(360deg); } }
.visual-skill-section { margin-bottom: 18px; padding-bottom: 16px; border-bottom: 1px solid var(--line); }
.visual-skill-list { display: grid; gap: 8px; margin-top: 10px; }
.visual-skill-row { display: grid; gap: 5px; width: 100%; padding: 10px 12px; border: 1px solid var(--line); border-radius: 6px; background: var(--surface); color: var(--ink); text-align: left; cursor: pointer; }
.visual-skill-row:hover { border-color: var(--line-2); }
.visual-skill-row.is-selected { border-color: var(--blue); box-shadow: inset 3px 0 0 var(--blue); }
.visual-skill-row.is-blocked { opacity: .62; cursor: not-allowed; }
.visual-skill-row-head { display: flex; flex-wrap: wrap; align-items: center; gap: 7px; }
.visual-skill-row-head b { font-size: 13px; }
.visual-skill-row-head code, .visual-skill-row-head em, .visual-skill-row-head i { padding: 1px 6px; border-radius: 4px; font-style: normal; font-size: 11px; background: var(--rail); color: var(--ink-3); }
.visual-skill-row-head em { color: var(--blue); }
.visual-skill-desc { font-size: 12.5px; line-height: 1.5; color: var(--ink-2); }
.visual-skill-row small { font-size: 11.5px; color: var(--ink-3); overflow-wrap: anywhere; }
</style>
