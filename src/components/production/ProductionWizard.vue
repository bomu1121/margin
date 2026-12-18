<script setup lang="ts">
import { computed, nextTick, onBeforeUnmount, onMounted, ref, watch } from 'vue'
import {
  BookOpen,
  Check,
  ChevronLeft,
  ChevronRight,
  FileAudio,
  FileText,
  Link2,
  LoaderCircle,
  Star,
  X,
} from 'lucide-vue-next'

import * as api from '../../lib/api'
import ProductionConflictDialog from './ProductionConflictDialog.vue'
import { mediaUrl, templateById } from '../../lib/production'
import { engineTemplates, legacyTemplates, pipelineFor, preferredTemplateId, promptByName, promptNames } from '../../lib/productionEngine'
import {
  loadProduction,
  production,
  startProduction,
  startProductionBatch,
  visiblePrompts,
  visibleTemplates,
} from '../../stores/production'
import type {
  BiliFolder,
  BiliVideoPreview,
  BiliVideoRef,
  ProductionConflict,
  ProductionSource,
  ProductionStartRequest,
  VisualSkillInfo,
} from '../../types'

const props = defineProps<{
  open: boolean
  initialSource?: string
  initialTemplate?: string
  initialUrl?: string
}>()
const emit = defineEmits<{ close: []; started: []; login: [] }>()

const step = ref(1)
const wizardStepLabels = ['来源', '引擎', '选项', '确认']
const wizardStepSubLabels = ['选择素材', '确定模式', '调整细节', '核对配置']
const wizardStepMeta = [
  {
    title: '先把素材放进来',
    description: '链接会自动解析公开信息，本地文件只在本机处理，已有文稿可直接交给引擎。',
  },
  {
    title: '选择这次怎么写',
    description: '模式决定读取哪些素材、使用什么写作契约，以及最终生成怎样的笔记。',
  },
  {
    title: '把写作细节定下来',
    description: '标题、配方、补要求和入库位置会随这次任务一起保存。',
  },
  {
    title: '最后核对一次',
    description: '确认来源、模式与输出位置。开始后会保留完整步骤日志，可以随查看进度。',
  },
] as const
const sourceKind = ref('bili')
const vaultFolders = ref<string[]>([])
const destination = ref<'auto' | 'folder'>('folder')
const destinationFolder = ref('待整理')
const folderChoices = computed(() => {
  const set = new Set(vaultFolders.value.filter((item) => item.trim()))
  set.delete('待整理')
  return ['待整理', ...[...set].sort((a, b) => a.localeCompare(b, 'zh'))]
})

async function loadVaultFolders(): Promise<void> {
  try {
    vaultFolders.value = await api.listFolders()
  } catch {
    vaultFolders.value = []
  }
}
const dialogRef = ref<HTMLElement | null>(null)
let lastFocus: HTMLElement | null = null
const templateId = ref('ai-note')
const biliUrl = ref('')
const preview = ref<BiliVideoPreview | null>(null)
const selectedPages = ref<number[]>([])
const biliLoading = ref(false)
const biliError = ref('')
const favFolders = ref<BiliFolder[]>([])
const favVideos = ref<BiliVideoRef[]>([])
const selectedFavIds = ref<string[]>([])
const favFolderId = ref(0)
const favPage = ref(0)
const favHasMore = ref(false)
const favTotal = ref(0)
const favLoading = ref(false)
const favError = ref('')
const favLoadStage = ref<'folders' | 'videos' | ''>('')
const filePath = ref('')
const text = ref('')
const title = ref('')
const titleAuto = ref(false)
const prompt = ref('速览版')
const enginePrompt = ref('速览版')
const split = ref(true)
const exportMarkdown = ref(false)
const chapter = ref('medium')
const maxChapters = ref(20)
const traceMax = ref(5)
const traceClaims = ref(10)
const drillCount = ref(6)
const mindDepth = ref(3)
const styleA = ref('成文版')
const styleB = ref('速览版')
const noteTask = ref('')
const noteMode = ref<'analysis' | 'operation'>('analysis')
const screenVision = ref(false)
const extraTermsText = ref('')
const sourceNotesText = ref('')
const visualSkill = ref('')
const visualSkills = ref<VisualSkillInfo[]>([])
const starting = ref(false)
const error = ref('')
const conflictOpen = ref(false)
const conflicts = ref<ProductionConflict[]>([])
const pendingRequests = ref<ProductionStartRequest[]>([])
const pendingConflictIndexes = ref<number[]>([])
let parseTimer: number | undefined
let parseSeq = 0

const promptChoices = computed(() => {
  const names = promptNames(visiblePrompts.value)
  const preferred = production.settings?.defaultPrompt?.trim()
  if (preferred && !names.includes(preferred)) names.unshift(preferred)
  return names
})
const enginePromptEntry = computed(() => promptByName(production.prompts, enginePrompt.value))
const selectedTemplate = computed(() => templateById(production.templates, templateId.value))
const supportsOperation = computed(() => ['video-note', 'text-note'].includes(templateId.value))
const supportsScreen = computed(() => templateId.value === 'video-note' && sourceKind.value !== 'text')
const isTechNote = computed(() => templateId.value === 'tech-note')
const visualSkillsReady = computed(() => visualSkills.value.filter((item) => item.ready))
const defaultVisualSkillLabel = computed(() => {
  const id = production.settings?.visualSkill || ''
  if (!id) return '原文溯自动导演'
  return visualSkills.value.find((item) => item.id === id)?.name || id
})
const isOperation = computed(() => supportsOperation.value && noteMode.value === 'operation')
const operationHint = computed(() => {
  if (!supportsOperation.value || isOperation.value) return false
  const text = `${title.value} ${preview.value?.title ?? ''} ${preview.value?.description ?? ''}`
  return /(安装|配置|部署|教程|步骤|设置|下载|命令行|端口|VPS|服务器|防封|使用说明)/i.test(text)
})
const selectedVideos = computed(() => favVideos.value.filter((video) => selectedFavIds.value.includes(video.bvid)))
const splitByVideo = computed(() => sourceKind.value === 'favorites' && selectedVideos.value.length > 0 && templateId.value !== 'series')
const batchTooLarge = computed(() => splitByVideo.value && selectedVideos.value.length > 10)
const allFavSelected = computed(() => favVideos.value.length > 0 && favVideos.value.every((video) => selectedFavIds.value.includes(video.bvid)))
const allPagesSelected = computed(() => Boolean(preview.value && preview.value.pages.length > 0 && selectedPages.value.length === preview.value.pages.length))
const currentStepMeta = computed(() => wizardStepMeta[step.value - 1] ?? wizardStepMeta[0])
const currentStepReady = computed(() => {
  if (step.value === 1) return sourceReady.value
  if (step.value === 2) return Boolean(selectedTemplate.value)
  if (step.value === 4) return !batchTooLarge.value
  return true
})

const availableTemplates = computed(() => {
  const kind = sourceKind.value === 'favorites' ? 'favorites' : sourceKind.value
  return visibleTemplates.value.filter((template) => template.sources.includes(kind))
})
const engineAvailable = computed(() => engineTemplates(availableTemplates.value))
const legacyAvailable = computed(() => legacyTemplates(availableTemplates.value))
const legacySelected = computed(() => legacyAvailable.value.some((item) => item.id === templateId.value))
const sourceLabel = computed(() => ({ text: '粘贴文稿', file: '本地音视频', bili: 'B站链接', favorites: 'B站收藏' })[sourceKind.value] ?? sourceKind.value)
const sourceReady = computed(() => {
  if (sourceKind.value === 'bili') {
    return Boolean(preview.value && biliUrl.value.trim() && (preview.value.pages.length === 0 || selectedPages.value.length > 0))
  }
  if (sourceKind.value === 'favorites') return selectedFavIds.value.length > 0
  if (sourceKind.value === 'file') return Boolean(filePath.value)
  if (sourceKind.value === 'text') return text.value.trim().length > 0
  return false
})
const stepHint = computed(() => {
  if (step.value === 2) return '模式只换配方、上下文和产物；运行时和循环不变。'
  if (step.value === 3) return '这些参数会写进本次任务。'
  if (step.value === 4) return '开始后可以取消；失败会保留步骤日志。'
  if (sourceKind.value === 'bili') {
    if (biliLoading.value) return '正在解析链接…'
    if (biliError.value) return '解析失败；修正链接或点「重试解析」。'
    if (!biliUrl.value.trim()) return '粘贴 BV / av / b23 链接后下一步。'
    if (!looksLikeBili(biliUrl.value)) return '链接格式不对；支持 BV、av、b23.tv 或 bilibili.com/video。'
    if (!preview.value) return '等待解析…'
    if (preview.value.pages.length > 0 && !selectedPages.value.length) return '至少选择一个分P。'
    return '已解析；可以下一步。'
  }
  if (sourceKind.value === 'favorites') {
    if (!production.account) return '先扫码登录 B 站；公开链接不需要登录。'
    if (favLoading.value) return '正在读取收藏夹…'
    if (!selectedFavIds.value.length) return '选择一个收藏夹，勾选至少一个视频后下一步。'
    return `已选 ${selectedFavIds.value.length} 个视频；可以下一步。`
  }
  if (sourceKind.value === 'file') {
    return filePath.value ? '已选择文件；可以下一步。' : '先选择本地音视频文件。'
  }
  return text.value.trim() ? `已输入 ${text.value.trim().length} 字；可以下一步。` : '粘贴文稿后下一步。'
})

function reset(): void {
  step.value = 1
  sourceKind.value = props.initialSource || 'bili'
  const preferredTemplate = props.initialTemplate || production.settings?.defaultTemplate || ''
  templateId.value = preferredTemplateId(availableTemplates.value, preferredTemplate)
  biliUrl.value = props.initialUrl?.trim() ?? ''
  preview.value = null
  selectedPages.value = []
  biliError.value = ''
  biliLoading.value = false
  favFolders.value = []
  favVideos.value = []
  selectedFavIds.value = []
  favFolderId.value = 0
  favPage.value = 0
  favHasMore.value = false
  favTotal.value = 0
  favError.value = ''
  favLoadStage.value = ''
  filePath.value = ''
  text.value = ''
  title.value = ''
  titleAuto.value = false
  window.clearTimeout(parseTimer)
  parseSeq += 1
  const preferredPrompt = production.settings?.defaultPrompt || ''
  const chosenPrompt = promptChoices.value.includes(preferredPrompt)
    ? preferredPrompt
    : (promptChoices.value[0] ?? '速览版')
  prompt.value = chosenPrompt
  enginePrompt.value = chosenPrompt
  split.value = true
  exportMarkdown.value = false
  chapter.value = 'medium'
  maxChapters.value = 20
  traceMax.value = 5
  traceClaims.value = 10
  drillCount.value = 6
  mindDepth.value = 3
  noteMode.value = 'analysis'
  screenVision.value = false
  extraTermsText.value = ''
  sourceNotesText.value = ''
  const preferredSkill = production.settings?.visualSkill || ''
  visualSkill.value = visualSkills.value.some((item) => item.id === preferredSkill && item.ready) ? preferredSkill : ''
  styleA.value = '成文版'
  styleB.value = '速览版'
  destination.value = 'folder'
  destinationFolder.value = '待整理'
  void loadVaultFolders()
  starting.value = false
  error.value = ''
  conflictOpen.value = false
  conflicts.value = []
  pendingRequests.value = []
  pendingConflictIndexes.value = []
  if (biliUrl.value) scheduleBiliParse()
}

function close(): void {
  if (starting.value) return
  emit('close')
}

function focusInitialControl(): void {
  const root = dialogRef.value
  if (!root) return
  const target = root.querySelector<HTMLElement>(
    'input.prod-input, textarea.prod-textarea, .prod-source-panel button, .prod-source-panel [role="button"]',
  )
  ;(target ?? root).focus()
}

function onWindowKeydown(event: KeyboardEvent): void {
  if (!props.open || event.key !== 'Escape' || starting.value) return
  event.preventDefault()
  close()
}

function onDialogKeydown(event: KeyboardEvent): void {
  if (event.key !== 'Tab') return
  const root = dialogRef.value
  if (!root) return
  const focusables = [...root.querySelectorAll<HTMLElement>(
    'button:not([disabled]), input:not([disabled]), textarea:not([disabled]), select:not([disabled]), [tabindex]:not([tabindex="-1"])',
  )].filter((el) => el.offsetParent !== null)
  const first = focusables[0]
  const last = focusables[focusables.length - 1]
  if (!first || !last) return
  if (event.shiftKey && document.activeElement === first) {
    event.preventDefault()
    last.focus()
  } else if (!event.shiftKey && document.activeElement === last) {
    event.preventDefault()
    first.focus()
  }
}

function chooseSource(kind: string): void {
  const changed = kind !== sourceKind.value
  sourceKind.value = kind
  error.value = ''
  if (changed && titleAuto.value) {
    title.value = ''
    titleAuto.value = false
  }
  if (changed && kind === 'bili' && !title.value.trim() && preview.value) {
    title.value = preview.value.title
    titleAuto.value = true
  }
  if (changed && kind !== 'bili') {
    window.clearTimeout(parseTimer)
    parseSeq += 1
    biliLoading.value = false
  }
  if (changed && kind === 'bili' && biliUrl.value.trim() && !preview.value) {
    scheduleBiliParse()
  }
  if (!availableTemplates.value.some((item) => item.id === templateId.value)) {
    templateId.value = preferredTemplateId(availableTemplates.value, '')
  }
  if (kind === 'favorites' && production.account) void loadFolders()
}

async function loadFolders(): Promise<void> {
  favLoadStage.value = 'folders'
  favLoading.value = true
  favError.value = ''
  try {
    favFolders.value = await api.productionBiliFavorites()
    if (favFolders.value.length > 0 && favFolderId.value === 0) {
      await chooseFolder(favFolders.value[0]!.id)
    }
  } catch (cause) {
    favError.value = api.errorText(cause)
  } finally {
    favLoading.value = false
    favLoadStage.value = ''
  }
}

function appendFavVideos(items: BiliVideoRef[]): void {
  for (const video of items) {
    if (!favVideos.value.some((item) => item.bvid === video.bvid)) favVideos.value.push(video)
  }
}

async function loadFolderInitial(id: number): Promise<void> {
  const folderChanged = favFolderId.value !== id
  favFolderId.value = id
  favLoadStage.value = 'videos'
  favLoading.value = true
  favError.value = ''
  if (folderChanged) {
    favVideos.value = []
    selectedFavIds.value = []
  }
  favPage.value = 0
  favHasMore.value = false
  favTotal.value = 0
  const pendingItems: BiliVideoRef[] = []
  try {
    for (let page = 1; page <= 5; page += 1) {
      const result = await api.productionBiliFolderVideos(id, page)
      for (const video of result.items) {
        if (!pendingItems.some((item) => item.bvid === video.bvid)) pendingItems.push(video)
      }
      favPage.value = result.page
      favHasMore.value = result.hasMore
      favTotal.value = result.total
      if (!result.hasMore || result.items.length === 0) break
    }
    favVideos.value = pendingItems
  } catch (cause) {
    if (pendingItems.length) favVideos.value = pendingItems
    favError.value = api.errorText(cause)
  } finally {
    favLoading.value = false
    favLoadStage.value = ''
  }
}

async function chooseFolder(id: number): Promise<void> {
  await loadFolderInitial(id)
}

async function loadMoreFolder(): Promise<void> {
  if (favLoading.value || !favHasMore.value || favFolderId.value <= 0) return
  favLoadStage.value = 'videos'
  favLoading.value = true
  favError.value = ''
  try {
    const result = await api.productionBiliFolderVideos(favFolderId.value, favPage.value + 1)
    appendFavVideos(result.items)
    favPage.value = result.page
    favHasMore.value = result.hasMore
    favTotal.value = result.total
  } catch (cause) {
    favError.value = api.errorText(cause)
  } finally {
    favLoading.value = false
    favLoadStage.value = ''
  }
}

async function loadWatchLater(): Promise<void> {
  favFolderId.value = -1
  favLoadStage.value = 'videos'
  favLoading.value = true
  favError.value = ''
  selectedFavIds.value = []
  favVideos.value = []
  favPage.value = 0
  favHasMore.value = false
  favTotal.value = 0
  try {
    favVideos.value = await api.productionBiliWatchLater()
    favTotal.value = favVideos.value.length
  } catch (cause) {
    favVideos.value = []
    favError.value = api.errorText(cause)
  } finally {
    favLoading.value = false
    favLoadStage.value = ''
  }
}

async function loadHistory(): Promise<void> {
  favFolderId.value = -2
  favLoadStage.value = 'videos'
  favLoading.value = true
  favError.value = ''
  selectedFavIds.value = []
  favVideos.value = []
  favPage.value = 0
  favHasMore.value = false
  favTotal.value = 0
  try {
    favVideos.value = await api.productionBiliHistory()
    favTotal.value = favVideos.value.length
  } catch (cause) {
    favVideos.value = []
    favError.value = api.errorText(cause)
  } finally {
    favLoading.value = false
    favLoadStage.value = ''
  }
}

function toggleFav(bvid: string): void {
  const index = selectedFavIds.value.indexOf(bvid)
  if (index >= 0) selectedFavIds.value.splice(index, 1)
  else selectedFavIds.value.push(bvid)
}

function selectAllFav(select: boolean): void {
  selectedFavIds.value = select ? favVideos.value.map((video) => video.bvid) : []
}

function selectAllPages(select: boolean): void {
  selectedPages.value = select && preview.value ? preview.value.pages.map((page) => page.page) : []
}

function invertPages(): void {
  if (!preview.value) return
  selectedPages.value = preview.value.pages
    .map((page) => page.page)
    .filter((page) => !selectedPages.value.includes(page))
}

function looksLikeBili(value: string): boolean {
  const text = value.trim()
  return /BV[0-9A-Za-z]{10}/.test(text)
    || /(?:^|[^a-z0-9])av\d+/i.test(text)
    || /b23\.tv/i.test(text)
    || /bilibili\.com\/video/i.test(text)
}

function clearBiliPreview(clearAutoTitle = true): void {
  parseSeq += 1
  window.clearTimeout(parseTimer)
  biliLoading.value = false
  preview.value = null
  selectedPages.value = []
  biliError.value = ''
  if (clearAutoTitle && titleAuto.value) {
    title.value = ''
    titleAuto.value = false
  }
}

async function parseBili(input: string): Promise<void> {
  const value = input.trim()
  if (!value) return
  const seq = ++parseSeq
  biliLoading.value = true
  biliError.value = ''
  let timeoutId: number | undefined
  try {
    const timeout = new Promise<never>((_, reject) => {
      timeoutId = window.setTimeout(() => reject(new Error('解析超时，请检查网络后重试')), 15000)
    })
    const parsed = await Promise.race([api.productionBiliPreview(value), timeout])
    if (seq !== parseSeq || biliUrl.value.trim() !== value) return
    preview.value = parsed
    selectedPages.value = parsed.pages.map((page) => page.page)
    if (!title.value.trim() || titleAuto.value) {
      title.value = parsed.title
      titleAuto.value = true
    }
    if (!templateId.value || !availableTemplates.value.some((item) => item.id === templateId.value)) {
      templateId.value = preferredTemplateId(availableTemplates.value, '')
    }
  } catch (cause) {
    if (seq !== parseSeq || biliUrl.value.trim() !== value) return
    preview.value = null
    biliError.value = api.errorText(cause)
  } finally {
    if (timeoutId) window.clearTimeout(timeoutId)
    if (seq === parseSeq && biliUrl.value.trim() === value) biliLoading.value = false
  }
}

function scheduleBiliParse(): void {
  window.clearTimeout(parseTimer)
  preview.value = null
  selectedPages.value = []
  biliError.value = ''
  biliLoading.value = false
  if (titleAuto.value) {
    title.value = ''
    titleAuto.value = false
  }
  if (!biliUrl.value.trim()) {
    clearBiliPreview()
    return
  }
  if (!looksLikeBili(biliUrl.value)) {
    parseSeq += 1
    return
  }
  const value = biliUrl.value
  parseTimer = window.setTimeout(() => void parseBili(value), 520)
}

function onTitleInput(): void {
  titleAuto.value = false
}

async function chooseFile(): Promise<void> {
  const selected = await api.chooseMediaFile()
  if (selected) {
    filePath.value = selected
    if (!title.value.trim()) {
      title.value = selected.split(/[\\/]/).pop()?.replace(/\.[^.]+$/, '') ?? ''
    }
  }
}

function togglePage(page: number): void {
  const index = selectedPages.value.indexOf(page)
  if (index >= 0) selectedPages.value.splice(index, 1)
  else selectedPages.value.push(page)
}

function nextStep(): void {
  error.value = ''
  if (step.value === 1 && !sourceReady.value) {
    error.value = stepHint.value
    return
  }
  if (step.value === 2 && !selectedTemplate.value) {
    error.value = '先选择一个引擎模式'
    return
  }
  if (step.value === 2 && !availableTemplates.value.some((item) => item.id === templateId.value)) {
    templateId.value = preferredTemplateId(availableTemplates.value, '')
  }
  step.value = Math.min(4, step.value + 1)
}

function prevStep(): void {
  error.value = ''
  step.value = Math.max(1, step.value - 1)
}

function buildSource(): ProductionSource {
  if (sourceKind.value === 'favorites') {
    return {
      kind: 'favorites',
      text: '',
      path: '',
      url: '',
      videos: favVideos.value.filter((video) => selectedFavIds.value.includes(video.bvid)),
      pages: [],
    }
  }
  if (sourceKind.value === 'bili') {
    return {
      kind: 'bili',
      text: '',
      path: '',
      url: biliUrl.value.trim(),
      videos: [],
      pages: selectedPages.value,
    }
  }
  if (sourceKind.value === 'file') {
    return { kind: 'file', text: '', path: filePath.value, url: '', videos: [], pages: [] }
  }
  return { kind: 'text', text: text.value, path: '', url: '', videos: [], pages: [] }
}

function displayTitle(): string {
  if (title.value.trim()) return title.value.trim()
  if (sourceKind.value === 'bili' && preview.value) return preview.value.title
  if (sourceKind.value === 'favorites') {
    if (selectedFavIds.value.length === 1) {
      return favVideos.value.find((video) => video.bvid === selectedFavIds.value[0])?.title ?? 'B站收藏'
    }
    return `B站收藏 · ${selectedFavIds.value.length} 个视频`
  }
  if (sourceKind.value === 'file') return filePath.value.split(/[\\/]/).pop()?.replace(/\.[^.]+$/, '') ?? '本地音视频'
  return '粘贴文稿'
}

async function submitRequests(requests: ProductionStartRequest[]): Promise<void> {
  if (requests.length === 1) {
    await startProduction(requests[0])
  } else {
    await startProductionBatch(requests)
  }
  emit('started')
}

async function start(): Promise<void> {
  if (!sourceReady.value || !selectedTemplate.value) return
  if (batchTooLarge.value) {
    error.value = '一次最多选择 10 个视频；请先取消一部分，再开始制作'
    return
  }
  starting.value = true
  error.value = ''
  const engineBrief = [
    enginePromptEntry.value?.system?.trim() ?? '',
    noteTask.value.trim(),
  ].filter(Boolean).join('\n\n')
  const options = {
    prompt: isTechNote.value ? '技术笔记' : (templateId.value === 'ai-note' ? enginePrompt.value : prompt.value),
    tags: [],
    fields: [],
    split: split.value,
    exportMarkdown: exportMarkdown.value,
    chapter: chapter.value,
    maxChapters: maxChapters.value,
    traceProvider: production.settings?.searchProvider ?? 'deepseek',
    traceMax: traceMax.value,
    traceClaims: Math.max(3, Math.min(20, Number(traceClaims.value) || 10)),
    drillCount: drillCount.value,
    mindDepth: mindDepth.value,
    styles: isTechNote.value ? ['技术笔记'] : [styleA.value, styleB.value],
    destination: destination.value,
    folder: destination.value === 'folder' ? destinationFolder.value : '',
    noteTask: templateId.value === 'ai-note' ? engineBrief : '',
    noteMode: supportsOperation.value ? noteMode.value : 'analysis',
    extraTerms: extraTermsText.value
      .split(/\r?\n/)
      .map((item) => item.trim())
      .filter(Boolean),
    sourceNotes: sourceNotesText.value.trim(),
    screenReader: isTechNote.value ? (sourceKind.value === 'text' ? 'off' : 'vision') : (supportsScreen.value && screenVision.value ? 'vision' : 'off'),
    visualSkill: templateId.value === 'ai-note' || templateId.value === 'tech-note' ? visualSkill.value : '',
  }
  try {
    const requests: ProductionStartRequest[] = splitByVideo.value
      ? selectedVideos.value.map((video) => ({
          templateId: templateId.value,
          title: video.title,
          source: {
            kind: 'bili',
            text: '',
            path: '',
            url: `https://www.bilibili.com/video/${video.bvid}`,
            videos: [video],
            pages: [],
          },
          options,
        }))
      : [{
          templateId: templateId.value,
          title: displayTitle(),
          source: buildSource(),
          options,
        }]
    const found: Array<{ index: number; info: ProductionConflict }> = []
    for (let index = 0; index < requests.length; index += 1) {
      const conflict = await api.productionConflictCheck(requests[index])
      if (conflict) found.push({ index, info: conflict })
    }
    if (found.length) {
      pendingRequests.value = requests
      pendingConflictIndexes.value = found.map((item) => item.index)
      conflicts.value = found.map((item) => item.info)
      conflictOpen.value = true
      return
    }
    await submitRequests(requests)
  } catch (cause) {
    error.value = api.errorText(cause)
  } finally {
    starting.value = false
  }
}

async function applyConflictAction(action: 'keep_both' | 'overwrite' | 'cancel'): Promise<void> {
  if (action === 'cancel') {
    conflictOpen.value = false
    return
  }
  const indexes = new Set(pendingConflictIndexes.value)
  const requests = pendingRequests.value.map((request, index) => (
    indexes.has(index)
      ? { ...request, options: { ...request.options, conflictAction: action } }
      : request
  ))
  conflictOpen.value = false
  starting.value = true
  error.value = ''
  try {
    await submitRequests(requests)
  } catch (cause) {
    error.value = api.errorText(cause)
  } finally {
    starting.value = false
  }
}

watch(
  () => biliUrl.value,
  () => scheduleBiliParse(),
)

watch(
  () => props.open,
  async (open) => {
    if (open) {
      lastFocus = document.activeElement instanceof HTMLElement ? document.activeElement : null
      reset()
      void api.productionVisualSkills()
        .then((items) => {
          visualSkills.value = items
          const preferredSkill = production.settings?.visualSkill || ''
          if (!visualSkill.value && items.some((item) => item.id === preferredSkill && item.ready)) visualSkill.value = preferredSkill
        })
        .catch(() => { visualSkills.value = [] })
      if (!production.loaded) void loadProduction()
      if (sourceKind.value === 'favorites' && production.account) void loadFolders()
      await nextTick()
      focusInitialControl()
    } else {
      lastFocus?.focus()
      lastFocus = null
    }
  },
  { immediate: true },
)

watch(
  () => production.account,
  (account) => {
    if (account && sourceKind.value === 'favorites') void loadFolders()
  },
)

watch(step, async (value) => {
  await nextTick()
  if (value === 3 && !vaultFolders.value.length) void loadVaultFolders()
  if (value === 1) {
    focusInitialControl()
    return
  }
  const root = dialogRef.value
  if (!root) return
  if (value === 4) {
    root.focus()
    return
  }
  const body = root.querySelector<HTMLElement>('.prod-wizard-body')
  const selected = value === 2
    ? Array.from(body?.querySelectorAll<HTMLElement>('.prod-wizard-template.is-selected') ?? []).find((item) => item.offsetParent !== null)
    : null
  const target = selected ?? body?.querySelector<HTMLElement>('input:not([disabled]), textarea:not([disabled]), button:not([disabled])')
  ;(target ?? body ?? root).focus()
})

watch(availableTemplates, (list) => {
  if (list.length && !list.some((item) => item.id === templateId.value)) {
    templateId.value = preferredTemplateId(list, '')
  }
})

onMounted(() => {
  if (!production.loaded) void loadProduction()
  void api.productionVisualSkills().then((items) => { visualSkills.value = items }).catch(() => { visualSkills.value = [] })
  window.addEventListener('keydown', onWindowKeydown)
})

onBeforeUnmount(() => {
  window.clearTimeout(parseTimer)
  window.removeEventListener('keydown', onWindowKeydown)
})
</script>

<template>
  <div v-if="open" class="prod-overlay" @click.self="close">
    <div ref="dialogRef" class="prod-dialog prod-wizard" role="dialog" aria-modal="true" aria-labelledby="prodWizardTitle" tabindex="-1" @keydown="onDialogKeydown">
      <header class="prod-dialog-head">
        <div class="prod-wizard-heading">
          <div class="prod-eyebrow">制作 / 新建</div>
          <div class="prod-wizard-titleline">
            <h2 id="prodWizardTitle">新建制作</h2>
            <span>第 {{ step }} / 4 步</span>
          </div>
        </div>
        <button type="button" class="prod-icon-btn" aria-label="关闭" @click="close">
          <X :size="15" />
        </button>
      </header>

      <div class="prod-wizard-steps">
        <button
          v-for="(label, index) in wizardStepLabels"
          :key="label"
          type="button"
          class="prod-wizard-step"
          :class="{ 'is-active': step === index + 1, 'is-done': step > index + 1 }"
          :aria-current="step === index + 1 ? 'step' : undefined"
          :disabled="step <= index + 1"
          @click="step = index + 1"
        >
          <i>{{ step > index + 1 ? '✓' : index + 1 }}</i>
          <span class="prod-wizard-step-copy">
            <b>{{ label }}</b>
            <small>{{ wizardStepSubLabels[index] }}</small>
          </span>
        </button>
      </div>

      <div class="prod-wizard-body" :class="{ 'is-source-step': step === 1 }">
        <div :key="`stage-${step}`" class="prod-wizard-stage-head">
          <span>{{ String(step).padStart(2, '0') }}</span>
          <div>
            <h3>{{ currentStepMeta.title }}</h3>
            <p>{{ currentStepMeta.description }}</p>
          </div>
        </div>

        <template v-if="step === 1">
          <div class="prod-source-workspace">
            <div class="prod-source-picker" aria-label="素材来源">
              <button type="button" class="prod-source-option" :class="{ 'is-selected': sourceKind === 'bili' }" :aria-pressed="sourceKind === 'bili'" @click="chooseSource('bili')">
                <span class="prod-source-option-icon"><Link2 :size="17" /></span>
                <span class="prod-source-option-copy"><b>B站链接</b><small>自动解析公开视频</small></span>
                <span class="prod-source-option-state" aria-hidden="true"><Check :size="12" /></span>
              </button>
              <button type="button" class="prod-source-option" :class="{ 'is-selected': sourceKind === 'favorites' }" :aria-pressed="sourceKind === 'favorites'" @click="chooseSource('favorites')">
                <span class="prod-source-option-icon"><Star :size="17" /></span>
                <span class="prod-source-option-copy"><b>B站收藏</b><small>从收藏夹批量选择</small></span>
                <span class="prod-source-option-state" aria-hidden="true"><Check :size="12" /></span>
              </button>
              <button type="button" class="prod-source-option" :class="{ 'is-selected': sourceKind === 'file' }" :aria-pressed="sourceKind === 'file'" @click="chooseSource('file')">
                <span class="prod-source-option-icon"><FileAudio :size="17" /></span>
                <span class="prod-source-option-copy"><b>本地音视频</b><small>文件留在本机处理</small></span>
                <span class="prod-source-option-state" aria-hidden="true"><Check :size="12" /></span>
              </button>
              <button type="button" class="prod-source-option" :class="{ 'is-selected': sourceKind === 'text' }" :aria-pressed="sourceKind === 'text'" @click="chooseSource('text')">
                <span class="prod-source-option-icon"><FileText :size="17" /></span>
                <span class="prod-source-option-copy"><b>粘贴文稿</b><small>跳过转写直接成稿</small></span>
                <span class="prod-source-option-state" aria-hidden="true"><Check :size="12" /></span>
              </button>
            </div>

            <div :key="sourceKind" class="prod-source-panel">
            <template v-if="sourceKind === 'bili'">
              <h3>粘贴 B 站链接</h3>
              <p>支持 BV / av / b23.tv；粘贴后自动解析，只读取公开信息，不下载视频。</p>
              <div class="prod-url-row">
                <input v-model="biliUrl" class="prod-input" placeholder="粘贴链接" />
                <span v-if="biliLoading" class="prod-parse-loading"><LoaderCircle :size="13" class="prod-spin" />解析中</span>
              </div>
              <p v-if="biliUrl.trim() && !looksLikeBili(biliUrl) && !biliLoading" class="prod-warning-line">看起来不是 B 站视频链接；支持 BV、av、b23.tv 或 bilibili.com/video 链接。</p>
              <div v-if="biliError" class="prod-login-inline is-spaced">
                <span>{{ biliError }}</span>
                <button type="button" class="prod-btn is-small" :disabled="biliLoading" @click="parseBili(biliUrl)">重试解析</button>
              </div>
              <div v-if="preview" class="prod-parsed">
                <img v-if="preview.cover" class="prod-parsed-cover" :src="mediaUrl(preview.cover)" alt="" referrerpolicy="no-referrer" loading="lazy" />
                <span v-else class="prod-parsed-thumb">B站</span>
                <span class="prod-parsed-copy">
                  <b>{{ preview.title }}</b>
                  <span>{{ preview.author }} · {{ preview.pages.length > 1 ? `${preview.pages.length} 个分P` : '公开视频' }}</span>
                </span>
                <span class="prod-badge is-blue">已解析</span>
              </div>
              <div v-if="preview && preview.pages.length > 1" class="prod-option-section">
                <h4>选择分P</h4>
                <div class="prod-folder-row">
                  <button
                    v-for="page in preview.pages"
                    :key="page.cid"
                    type="button"
                    class="prod-folder-chip"
                    :class="{ 'is-active': selectedPages.includes(page.page) }"
                    @click="togglePage(page.page)"
                  >
                    P{{ page.page }} · {{ page.part }}
                  </button>
                </div>
                <div class="prod-inline-actions">
                  <button type="button" class="prod-btn is-small" @click="selectAllPages(!allPagesSelected)">{{ allPagesSelected ? '取消全选' : '全选' }}</button>
                  <button type="button" class="prod-btn is-small" @click="invertPages">反选</button>
                  <button type="button" class="prod-btn is-small" @click="selectAllPages(false)">清空</button>
                  <span class="prod-wizard-hint">已选 {{ selectedPages.length }} / {{ preview.pages.length }} 个分P</span>
                </div>
              </div>
            </template>

            <template v-else-if="sourceKind === 'favorites'">
              <template v-if="!production.account">
                <div class="prod-login-inline">
                  <span>收藏夹需要先登录 B 站。公开链接不受影响。</span>
                  <button type="button" class="prod-btn" @click="emit('login')">扫码登录</button>
                </div>
              </template>
              <template v-else>
                <h3>{{ favFolderId === -1 ? '稍后再看' : favFolderId === -2 ? '观看历史' : '从 B 站收藏选择' }}</h3>
                <p>已登录「{{ production.account.name }}」。勾选 1 个或多个视频；每个视频会生成一篇独立笔记（系列综述除外）。</p>
                <div class="prod-favorites-folders" :class="{ 'is-loading': favLoadStage === 'folders' }">
                  <button
                    v-for="folder in favFolders"
                    :key="folder.id"
                    type="button"
                    class="prod-folder-chip"
                    :class="{ 'is-active': favFolderId === folder.id }"
                    @click="chooseFolder(folder.id)"
                  >
                    {{ folder.title }} · {{ folder.count }}
                  </button>
                  <button type="button" class="prod-folder-chip" :class="{ 'is-active': favFolderId === -1 }" @click="loadWatchLater">稍后再看</button>
                  <button type="button" class="prod-folder-chip" :class="{ 'is-active': favFolderId === -2 }" @click="loadHistory">观看历史</button>
                  <span v-if="!favFolders.length && favLoadStage === 'folders'" v-for="item in 4" :key="`folder-skeleton-${item}`" class="prod-folder-skeleton" aria-hidden="true" />
                  <span v-if="!favFolders.length && favLoadStage === 'folders'" class="prod-sr-only" role="status">正在读取收藏夹</span>
                </div>
                <div v-if="favVideos.length" class="prod-inline-actions is-spaced" :class="{ 'is-disabled': favLoading }" :aria-busy="favLoading">
                  <button type="button" class="prod-btn is-small" @click="selectAllFav(!allFavSelected)">{{ allFavSelected ? '取消全选' : '全选已加载' }}</button>
                  <button type="button" class="prod-btn is-small" @click="selectAllFav(false)">清空</button>
                  <span class="prod-wizard-hint">已选 {{ selectedFavIds.length }} 个<span v-if="favLoading"> · 正在读取后几页</span></span>
                </div>
                <p v-if="favError" class="prod-error">{{ favError }}</p>
                <div v-if="favLoadStage === 'videos' && !favVideos.length" class="prod-video-list is-loading" aria-busy="true">
                  <div v-for="item in 5" :key="`video-skeleton-${item}`" class="prod-video-skeleton" aria-hidden="true">
                    <span />
                    <i />
                    <span><b /><small /></span>
                    <em />
                  </div>
                  <span class="prod-sr-only" role="status">正在读取视频</span>
                </div>
                <div v-else-if="favVideos.length" class="prod-video-list" :class="{ 'is-refreshing': favLoading }" :aria-busy="favLoading">
                  <label v-for="video in favVideos" :key="video.bvid" class="prod-video-row">
                    <input type="checkbox" :checked="selectedFavIds.includes(video.bvid)" @change="toggleFav(video.bvid)" />
                    <img v-if="video.cover" class="prod-video-cover" :src="mediaUrl(video.cover)" alt="" referrerpolicy="no-referrer" loading="lazy" />
                    <span>
                      <b class="prod-video-title">{{ video.title }}</b>
                      <br /><small>{{ video.author }} · {{ video.duration }}s</small>
                    </span>
                    <small>{{ video.bvid }}</small>
                  </label>
                </div>
                <div v-if="favHasMore" class="prod-inline-actions">
                  <button type="button" class="prod-btn is-small" :disabled="favLoading" @click="loadMoreFolder">
                    {{ favLoading ? '正在加载后几页…' : `加载更多（已显示 ${favVideos.length} / ${favTotal || '…'}）` }}
                  </button>
                </div>
                <p v-else-if="favVideos.length" class="prod-wizard-hint">已显示 {{ favVideos.length }} 条</p>
                <div v-if="favLoadStage !== 'videos' && !favLoading && !favVideos.length && !favError" class="prod-wizard-hint">这个收藏夹没有视频。</div>
              </template>
            </template>

            <template v-else-if="sourceKind === 'file'">
              <h3>选择本地音视频</h3>
              <p>mp4 / m4a / mp3 / mov / webm。需要本机 ffmpeg 提取音频。</p>
              <div class="prod-file-box" :class="{ 'is-selected': filePath }" role="button" tabindex="0" @click="chooseFile" @keydown.enter.prevent="chooseFile" @keydown.space.prevent="chooseFile">
                <strong>{{ filePath ? filePath.split(/[\\\\/]/).pop() : '点击选择文件' }}</strong>
                <span>{{ filePath ? '已选择 · 将在本机提取音频' : '不上传服务器' }}</span>
              </div>
            </template>

            <template v-else>
              <h3>粘贴已有文稿</h3>
              <p>适合已有转写稿、文章、会议记录；不经过转写，直接交给引擎。</p>
              <textarea v-model="text" class="prod-textarea" placeholder="把文稿粘贴到这里…" />
              <div class="prod-inline-actions">
                <button type="button" class="prod-btn is-small" @click="text = '这是一份示例文稿。\n\n## 要点\n\n- 制度设计决定了扩面的天花板。\n- 分配问题比总量问题更值得看。\n- 生产力与商品服务供给才是长期变量。'">填入示例文稿</button>
                <span class="prod-wizard-hint">{{ text.trim().length }} 字</span>
              </div>
            </template>
            </div>
          </div>
        </template>

        <template v-else-if="step === 2">
          <div v-if="!availableTemplates.length" class="prod-wizard-empty">当前来源没有可用模式。</div>
          <template v-else>
            <div v-if="engineAvailable.length" class="prod-wizard-group">
              <div class="prod-wizard-group-head">
                <b>引擎模式</b>
                <span>{{ engineAvailable.length }} 个 · 走 Agent 循环</span>
              </div>
              <div class="prod-wizard-template-grid">
                <button
                  v-for="template in engineAvailable"
                  :key="template.id"
                  type="button"
                  class="prod-wizard-template is-engine"
                  :class="{ 'is-selected': templateId === template.id }"
                  :aria-pressed="templateId === template.id"
                  @click="templateId = template.id"
                >
                  <span class="prod-wizard-template-top">
                    <span class="prod-wizard-template-icon"><BookOpen :size="16" /></span>
                    <span class="prod-wizard-template-copy">
                      <b>{{ template.name }}</b>
                      <small>Agent 循环 · 整篇成稿</small>
                    </span>
                    <span class="prod-badge is-blue">{{ template.id === production.settings?.defaultTemplate ? '默认' : '引擎' }}</span>
                  </span>
                  <p>{{ template.description }}</p>
                  <span class="prod-pipeline">
                    <span v-for="item in pipelineFor(template, sourceKind)" :key="item">{{ item }}</span>
                  </span>
                </button>
              </div>
            </div>
            <p v-if="legacySelected" class="prod-wizard-legacy-note">当前选中的是旧式流水线「{{ selectedTemplate?.name }}」；展开下方可切换为引擎模式。</p>
            <details v-if="legacyAvailable.length" class="prod-wizard-legacy">
              <summary>旧式流水线 · {{ legacyAvailable.length }} 个 · 单次生成，不走 Agent 循环</summary>
              <div class="prod-wizard-template-grid">
                <button
                  v-for="template in legacyAvailable"
                  :key="template.id"
                  type="button"
                  class="prod-wizard-template"
                  :class="{ 'is-selected': templateId === template.id }"
                  :aria-pressed="templateId === template.id"
                  @click="templateId = template.id"
                >
                  <span class="prod-wizard-template-top">
                    <span class="prod-wizard-template-icon"><BookOpen :size="16" /></span>
                    <span class="prod-wizard-template-copy">
                      <b>{{ template.name }}</b>
                      <small>旧式流水线 · 单次生成</small>
                    </span>
                    <span class="prod-badge" :class="{ 'is-blue': template.badge === '基础', 'is-gold': template.badge === '垂直' }">{{ template.badge }}</span>
                  </span>
                  <p>{{ template.description }}</p>
                  <span class="prod-pipeline">
                    <span v-for="item in pipelineFor(template, sourceKind)" :key="item">{{ item }}</span>
                  </span>
                </button>
              </div>
            </details>
          </template>
          <div v-if="supportsOperation" class="prod-option-section">
            <h4>笔记形态</h4>
            <div class="prod-destination">
              <label class="prod-destination-option" :class="{ 'is-active': noteMode === 'analysis' }">
                <input v-model="noteMode" type="radio" value="analysis" />
                <span>
                  <b>分析稿</b>
                  <small>结论、论证、限定、反例；历史 / 时事 / 评论默认。</small>
                </span>
              </label>
              <label class="prod-destination-option" :class="{ 'is-active': noteMode === 'operation' }">
                <input v-model="noteMode" type="radio" value="operation" />
                <span>
                  <b>操作稿</b>
                  <small>前提、编号步骤、命令 / 链接、验证与风险；服务/工具教程用。</small>
                </span>
              </label>
            </div>
            <p class="prod-wizard-hint is-spaced">操作稿不会自动执行命令；没有画面识别或链接时会明确写“素材缺失”。</p>
            <p v-if="operationHint" class="prod-wizard-hint is-tight-spaced">
              标题/简介看起来像操作类内容，建议选「操作稿」。
              <button type="button" class="prod-inline-link" @click="noteMode = 'operation'">改用操作稿</button>
            </p>
            <label v-if="supportsScreen" class="prod-check-row is-spaced">
              <input v-model="screenVision" type="checkbox" />
              读取画面 OCR（本机场景检测 + OCR；失败自动回退，耗时会变长）
            </label>
          </div>
        </template>

        <template v-else-if="step === 3">
          <div class="prod-options-grid prod-options-primary">
            <label class="prod-field is-wide">
              <span>笔记标题</span>
              <input v-model="title" class="prod-input" :placeholder="displayTitle()" @input="onTitleInput" />
            </label>
            <label v-if="selectedTemplate?.id !== 'ai-note' && !isOperation && !isTechNote" class="prod-field">
              <span>写作配方</span>
              <select v-model="prompt" class="prod-select">
                <option v-for="name in promptChoices" :key="name" :value="name">{{ name }}</option>
              </select>
            </label>
            <div v-else-if="isTechNote" class="prod-field is-wide">
              <span>写作要求</span>
              <p class="prod-wizard-hint">技术写作要求由技术模式提供，不替换 system。{{ sourceKind === 'text' ? '文本来源跳过画面识别，只做术语校正。' : '链路：转写 → 画面识别 → 术语校正 → 技术成文。' }}</p>
            </div>
            <div v-else-if="isOperation" class="prod-field is-wide">
              <span>写作要求</span>
              <p class="prod-wizard-hint">操作稿使用内置结构：前提 → 步骤 → 验证 → 风险 → 未验证 → 素材缺失 → 来源。</p>
            </div>
            <div v-else class="prod-field">
              <span>写作方式</span>
              <p class="prod-wizard-hint">Rust Agent 循环 · 引擎读素材、决定段落、写整篇；可在下面选主配方、补充额外要求</p>
            </div>
          </div>

          <div v-if="selectedTemplate?.id === 'ai-note'" class="prod-option-section">
            <h4>写作配方</h4>
            <label class="prod-field"><span>主配方</span>
              <select v-model="enginePrompt" class="prod-select">
                <option v-for="name in promptChoices" :key="name" :value="name">{{ name }}{{ visiblePrompts.some((item) => item.name === name) ? '' : '（已隐藏）' }}</option>
              </select>
            </label>
            <label class="prod-field is-spaced"><span>额外要求（可选）</span>
              <textarea
                v-model="noteTask"
                class="prod-input prod-textarea is-fixed"
                rows="3"
                placeholder="例如：只保留可验证的数字；技术名词保留英文。留空则只用主配方。"
              />
            </label>
            <p class="prod-wizard-hint">主配方来自「设置 → 默认写作配方」，只进入 user 消息；额外要求追加在后面。system 始终是 ZCode Agent 基座 + 输出契约。</p>
          </div>

          <div v-if="selectedTemplate?.id === 'ai-note' || isTechNote" class="prod-option-section">
            <h4>视觉 Skill（配图）</h4>
            <label class="prod-field is-wide">
              <span>本次配图方案</span>
              <select v-model="visualSkill" class="prod-select">
                <option value="">沿用默认（{{ defaultVisualSkillLabel }}）</option>
                <option v-for="skill in visualSkillsReady" :key="skill.id" :value="skill.id">
                  {{ skill.name }} · {{ skill.runtime }}
                </option>
              </select>
            </label>
            <p class="prod-wizard-hint">只作用于本次任务。选中的 Skill 在独立工作区运行，可输出自己的 HTML / SVG / 图片；失败会明确记为 Skill 失败并保留正文，不会静默换成旧版式。</p>
          </div>

          <div v-if="selectedTemplate?.id === 'long-note'" class="prod-option-section">
            <h4>分章参数</h4>
            <div class="prod-options-grid">
              <label class="prod-field"><span>切分粒度</span>
                <select v-model="chapter" class="prod-select">
                  <option value="coarse">粗（少章节）</option>
                  <option value="medium">中（推荐）</option>
                  <option value="fine">细（多章节）</option>
                </select>
              </label>
              <label class="prod-field"><span>最多章节</span><input v-model.number="maxChapters" type="number" min="2" max="60" class="prod-input" /></label>
            </div>
          </div>
          <div v-if="selectedTemplate?.id === 'multi-style' || selectedTemplate?.id === 'multi-branch'" class="prod-option-section">
            <h4>两套配方</h4>
            <div class="prod-options-grid">
              <label class="prod-field"><span>配方 A</span><select v-model="styleA" class="prod-select"><option v-for="name in promptChoices" :key="name">{{ name }}</option></select></label>
              <label class="prod-field"><span>配方 B</span><select v-model="styleB" class="prod-select"><option v-for="name in promptChoices" :key="name">{{ name }}</option></select></label>
            </div>
          </div>
          <div v-if="selectedTemplate?.id === 'trace'" class="prod-option-section">
            <h4>溯源参数</h4>
            <div class="prod-options-grid">
              <label class="prod-field"><span>每条主张最多来源</span><input v-model.number="traceMax" type="number" min="1" max="10" class="prod-input" /></label>
              <label class="prod-field"><span>最多核查主张</span><input v-model.number="traceClaims" type="number" min="3" max="20" class="prod-input" /></label>
            </div>
          </div>
          <div v-if="selectedTemplate?.id === 'drill'" class="prod-option-section">
            <h4>练习参数</h4>
            <div class="prod-options-grid">
              <label class="prod-field"><span>题目数量</span><input v-model.number="drillCount" type="number" min="3" max="20" class="prod-input" /></label>
            </div>
          </div>
          <div v-if="selectedTemplate?.id === 'mindmap'" class="prod-option-section">
            <h4>导图参数</h4>
            <div class="prod-options-grid">
              <label class="prod-field"><span>展开层级</span>
                <select v-model.number="mindDepth" class="prod-select"><option :value="2">2 层</option><option :value="3">3 层</option><option :value="4">4 层</option></select>
              </label>
            </div>
          </div>
          <div v-if="isOperation" class="prod-option-section">
            <h4>操作稿补充</h4>
            <label class="prod-field is-wide">
              <span>补充术语（每行 <code>标准写法|识别别名</code>，可选）</span>
              <textarea
                v-model="extraTermsText"
                class="prod-input prod-textarea is-fixed"
                rows="3"
                placeholder="例如：Claude Code UI|Cloud C O I&#10;Workspace|Workplace"
              />
            </label>
            <label class="prod-field is-wide is-spaced">
              <span>补充链接 / 命令 / 界面文案（可选）</span>
              <textarea
                v-model="sourceNotesText"
                class="prod-input prod-textarea is-fixed"
                rows="4"
                placeholder="把视频简介或画面里的仓库地址、安装命令、按钮文案贴进来；会标成“用户补充”，不会被当成视频原话。"
              />
            </label>
            <p class="prod-wizard-hint">没有画面 OCR 时，补充这些比让模型猜更可靠；不会执行任何命令。</p>
          </div>
          <div class="prod-option-section">
            <h4>入库位置</h4>
            <div class="prod-destination">
              <label class="prod-destination-option" :class="{ 'is-active': destination === 'auto' }">
                <input v-model="destination" type="radio" value="auto" />
                <span>
                  <b>自动归类</b>
                  <small>模型从已有文件夹里选；没把握时放回「待整理」。</small>
                </span>
              </label>
              <label class="prod-destination-option" :class="{ 'is-active': destination === 'folder' }">
                <input v-model="destination" type="radio" value="folder" />
                <span>
                  <b>指定位置</b>
                  <small>选择笔记库里的一个文件夹。</small>
                </span>
              </label>
            </div>
            <label v-if="destination === 'folder'" class="prod-field is-spaced">
              <span>文件夹</span>
              <select v-model="destinationFolder" class="prod-select">
                <option v-for="item in folderChoices" :key="item" :value="item">{{ item }}</option>
              </select>
            </label>
            <p class="prod-wizard-hint is-spaced">完成后自动保存到笔记库；需要单独留存时，在任务结果页点「导出 Markdown」。</p>
          </div>
        </template>

        <template v-else>
          <div class="prod-review-banner">
            <span class="prod-review-mark"><Check :size="16" /></span>
            <span class="prod-review-copy">
              <small>本次制作</small>
              <b>{{ splitByVideo ? `${selectedVideos.length} 个独立任务` : selectedTemplate?.name }}</b>
              <span>{{ selectedTemplate ? pipelineFor(selectedTemplate, sourceKind).join(' → ') : '等待选择模式' }}</span>
            </span>
            <span class="prod-review-ready">配置已整理</span>
          </div>
          <dl class="prod-summary">
            <div class="prod-summary-row"><dt>来源</dt><dd>{{ splitByVideo ? `每个视频一篇 · ${selectedVideos.length} 个视频` : sourceLabel + ' · ' + (sourceKind === 'bili' ? preview?.title || biliUrl : sourceKind === 'favorites' ? `${selectedFavIds.length} 个视频${selectedFavIds.length > 1 ? '（合并为一篇）' : ''}` : sourceKind === 'file' ? filePath : `${text.trim().length} 字`) }}</dd></div>
            <div class="prod-summary-row"><dt>模式</dt><dd>{{ selectedTemplate?.name }} · {{ selectedTemplate ? pipelineFor(selectedTemplate, sourceKind).join(' → ') : '' }}</dd></div>
            <div class="prod-summary-row"><dt>形态</dt><dd>{{ isOperation ? '操作稿 · 前提/步骤/验证/风险' : '分析稿 · 结论/论证/限定' }}</dd></div>
            <div class="prod-summary-row"><dt>标题</dt><dd>{{ splitByVideo ? '每个视频使用自己的标题' : displayTitle() }}</dd></div>
            <div class="prod-summary-row"><dt>配方</dt><dd>{{ selectedTemplate?.id === 'ai-note' ? (enginePrompt || '内置写作要求') + (noteTask.trim() ? ' + 额外要求' : '') : isTechNote ? '技术写作要求（内置）' : isOperation ? '操作稿（内置结构）' : prompt }}</dd></div>
            <div v-if="selectedTemplate?.id === 'ai-note' || isTechNote" class="prod-summary-row"><dt>配图</dt><dd>{{ visualSkill ? (visualSkills.find((item) => item.id === visualSkill)?.name || visualSkill) : `默认 · ${defaultVisualSkillLabel}` }}</dd></div>
            <div class="prod-summary-row"><dt>打标</dt><dd>自动：按内容类型打 2–4 个领域/主题标签</dd></div>
            <div class="prod-summary-row"><dt>入库</dt><dd>{{ destination === 'auto' ? '自动归类（模型从已有文件夹选择）' : destinationFolder }}</dd></div>
            <div class="prod-summary-row"><dt>输出</dt><dd>{{ splitByVideo ? `创建 ${selectedVideos.length} 个任务，每个视频一篇笔记` : '保存到笔记库' }}</dd></div>
          </dl>
          <p v-if="batchTooLarge" class="prod-warning-line">一次最多选择 10 个视频；请回上一步取消一部分。</p>
          <p v-if="error" class="prod-error is-spaced">{{ error }}</p>
        </template>
      </div>

      <footer class="prod-wizard-foot">
        <div class="prod-wizard-foot-status" :class="{ 'is-ready': currentStepReady }">
          <i />
          <span>{{ stepHint }}</span>
        </div>
        <div class="prod-wizard-foot-actions">
          <button type="button" class="prod-btn is-quiet" :disabled="starting" @click="close">取消</button>
          <button v-if="step > 1" type="button" class="prod-btn" :disabled="starting" @click="prevStep">
            <ChevronLeft :size="13" /> 上一步
          </button>
          <button v-if="step < 4" type="button" class="prod-btn is-primary" :title="stepHint" :disabled="starting || (step === 1 && !sourceReady) || (step === 2 && !selectedTemplate)" @click="nextStep">
            下一步 <ChevronRight :size="13" />
          </button>
          <button v-else type="button" class="prod-btn is-primary" :disabled="starting || batchTooLarge" @click="start">
            <LoaderCircle v-if="starting" :size="13" class="prod-spin" />
            {{ starting ? '正在创建…' : '开始制作' }}
          </button>
        </div>
      </footer>
    </div>
    <ProductionConflictDialog :open="conflictOpen" :conflicts="conflicts" @choose="applyConflictAction" />
  </div>
</template>

<style scoped src="../../styles/production-wizard.css"></style>
