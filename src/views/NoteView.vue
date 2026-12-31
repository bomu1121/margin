<script setup lang="ts">
import { computed, nextTick, onBeforeUnmount, onMounted, reactive, ref, watch } from 'vue'
import { useRoute, useRouter } from 'vue-router'

import { writeText } from '@tauri-apps/plugin-clipboard-manager'
import { ArrowUpRight, BookOpen, Check, ChevronDown, ChevronRight, Copy, Crosshair, ExternalLink, GitBranch, Globe, GripVertical, Highlighter, History, Info, Link2, List, LoaderCircle, MessageCircle, MessageSquareText, Pencil, Play, Plus, Quote, RectangleHorizontal, RectangleVertical, RotateCcw, Sparkles, Trash2, Underline, Volume2, VolumeX, X } from 'lucide-vue-next'

import AnnotationBody from '../components/AnnotationBody.vue'
import AnnotationCard from '../components/AnnotationCard.vue'
import AnnotationComposer from '../components/AnnotationComposer.vue'
import BrowserPanel from '../components/BrowserPanel.vue'
import MapPanelLauncher from '../components/MapPanelLauncher.vue'
import NoteExpandPanel from '../components/NoteExpandPanel.vue'
import NoteBlock from '../components/NoteBlock.vue'
import NoteChatPanel from '../components/NoteChatPanel.vue'
import PluginCommandButton from '../components/PluginCommandButton.vue'
import ProductionConflictDialog from '../components/production/ProductionConflictDialog.vue'
import RelationGraph from '../components/RelationGraph.vue'
import * as api from '../lib/api'
import { normalizePluginBrowserUrl, PLUGIN_BROWSER_OPEN_EVENT } from '../lib/browserOpen'
import { toSimplified } from '../lib/t2s'
import { parseNote, stripFrontMatter, stripLeadingH1, type Block, type ParsedNote } from '../lib/markdown'
import { hydrateNoteAssets } from '../lib/noteAssets'
import { buildHtmlNoteDoc, isHtmlNote, postHtmlNoteTheme } from '../lib/htmlNote'
import { applyLayoutFrameTheme, buildLayoutNoteDoc } from '../lib/noteLayout'
import { buildQuickBiliRequest, looksLikeBiliLink } from '../lib/production'
import { ENGINE_PRESETS, isEngineTemplate, promptByName } from '../lib/productionEngine'
import type { EngineTemplateId } from '../lib/productionEngine'
import { onThemeChange } from '../lib/theme'
import { canOpenHistoricalMap, extractMapPoints, type MapPoint } from '../lib/mapText'
import { mapLinks, openMapPoint, setMapLinks } from '../stores/mapLinks'
import { planAnchorRelocations } from '../lib/annotationAnchor'
import { ANNOTATION_COLORS, ANNOTATION_STYLES, annotationColorLabel, annotationKindLabel, annotationStyleLabel, normalizeAnnotationColor, normalizeAnnotationStyle, type AnnotationStyle } from '../lib/annotationStyle'
import { isVibeFatherModuleNote, isVibeFatherUrl, toVibeFatherConceptCard, type VibeFatherConceptCard } from '../lib/vibefather'
import type { Annotation, AnnotationSegment, ChatCitation, ExpandSeed, Fact, NoteCitation, NoteDetail, NoteLayoutPayload, ProductionConflict, ProductionDuplicateNote, ProductionJob, ProductionStartRequest, ProductionVersion, VisualSkillInfo } from '../types'
import { factHasEvidence, factRailState, factSourceSummary, factStatusClass, factStatusKey } from '../lib/facts'
import { confirmAction } from '../stores/confirm'
import { library, refreshNotes } from '../stores/library'
import { cancelProduction, loadProduction, production, productionUi, startProduction } from '../stores/production'

// Cold-start measurement: first time a note has actually painted, tell Rust.
// This is a diagnostic only; a missing command must never block the page.
let readyReported = false

const route = useRoute()
const router = useRouter()

const detail = ref<NoteDetail | null>(null)
const parsed = ref<ParsedNote | null>(null)
interface VersionPreview {
  version: ProductionVersion
  body: string
  parsed: ParsedNote
}
interface RailVersion extends ProductionVersion {
  live?: boolean
}
interface LoadedVersions {
  list: ProductionVersion[]
  duplicates: ProductionDuplicateNote[]
  error: string
}
const CURRENT_VERSION_ID = 'current-note'
const noteVersions = ref<ProductionVersion[]>([])
const selectedVersionId = ref(CURRENT_VERSION_ID)
const versionPreview = ref<VersionPreview | null>(null)
let versionSelectSeq = 0
const versionsError = ref('')
const versionBodyLoading = ref(false)
const versionNoteDraft = ref('')
const versionNoteSaving = ref(false)
const versionNoteSaved = ref(false)
const duplicateNotes = ref<ProductionDuplicateNote[]>([])
const consolidatingVersions = ref(false)
const quickResetBusy = ref(false)
const quickResetError = ref('')
const quickResetEngine = ref<EngineTemplateId>('ai-note')
const quickResetVisualSkill = ref('')
const quickResetVisualSkills = ref<VisualSkillInfo[]>([])
const quickResetVisualSkillsBusy = ref(false)
const quickResetVisualMode = ref<'' | 'layout' | 'legacy'>('')
const visualRerunBusy = ref(false)
const visualRerunError = ref('')
const visualRerunNotice = ref('')
const showLayoutView = ref(false)
const noteLayout = ref<NoteLayoutPayload | null>(null)
const layoutFrame = ref<HTMLIFrameElement | null>(null)
const layoutFrameDoc = ref('')
const layoutViewBeforeVersion = ref(false)
const expandSeed = ref<ExpandSeed | null>(null)
const noteJobOutcome = ref<'' | 'success' | 'error'>('')
const quickResetConflict = ref<ProductionConflict | null>(null)
const quickResetPending = ref<{ request: ProductionStartRequest; seq: number } | null>(null)
const noteJobBusy = ref(false)
let quickResetSeq = 0
let quickResetEngineTouched = false
let quickResetVisualSkillTouched = false
let quickResetVisualSkillsLoaded = false
let observedNoteJobId = ''
let noteJobOutcomeTimer = 0
const consolidateMessage = ref('')
const consolidateError = ref('')
const annotations = ref<Annotation[]>([])
const facts = ref<Fact[]>([])
const factLocateError = ref('')
const traceTaskId = ref('')
const traceJob = ref<ProductionJob | null>(null)
const traceStarting = ref(false)
const traceError = ref('')
const traceNotice = ref('')
let tracePollTimer = 0
const loading = ref(false)
const error = ref('')
const pendingSegments = ref<AnnotationSegment[]>([])
const pendingQuote = ref('')
const pendingBlockId = ref('')
const pendingColor = ref('gold')
const pendingStyle = ref<AnnotationStyle>('underline')
const pendingBody = ref('')
const pendingSavedId = ref('')
const pendingForceSave = ref(false)
const annotationSaveState = ref<'idle' | 'saving' | 'saved' | 'error'>('idle')
let annotationSaveTimer = 0
let annotationSaveQueue: Promise<boolean> = Promise.resolve(true)
const editingAnnotationId = ref('')
const editingQuote = ref('')
const editingBody = ref('')
const editingColor = ref('gold')
const editingStyle = ref<AnnotationStyle>('underline')
const activeAnnotationId = ref('')
const viewerAnnotationId = ref('')
const viewerAnchor = ref<{ left: number; right: number; top: number; bottom: number; width: number } | null>(null)
const viewerEl = ref<HTMLElement | null>(null)
const viewerMeasured = ref({ width: 0, height: 0 })
const viewerConfirmDelete = ref(false)
let viewerConfirmTimer = 0
const locatedAnnotationId = ref('')
let locatedAnnotationTimer = 0
type RailAnnoFilter = 'all' | 'note' | 'mark'
const railAnnoFilter = ref<RailAnnoFilter>('all')
const toolMenuOpen = ref(false)
let suppressDocClickUntil = 0
type RailTab = 'facts' | 'citations' | 'notes' | 'links' | 'browser' | 'expand' | 'info' | 'toc' | 'chat'
const railTab = ref<RailTab>('notes')
const browserUrl = ref('')
const noteCitations = ref<NoteCitation[]>([])
const citeRunning = ref(false)
const citeError = ref('')
const factFilter = ref<'all' | 'attention'>('all')
const RAIL_MIN = 320
const RAIL_MAX = 560
const viewportWidth = ref(window.innerWidth)
const railBody = ref<HTMLElement | null>(null)
const railAnnoScroll = ref<HTMLElement | null>(null)
const chatPanelRef = ref<InstanceType<typeof NoteChatPanel> | null>(null)
function railMaxWidth(): number {
  return RAIL_MAX
}
function storedRailNumber(): number {
  const value = Number(window.localStorage.getItem('yebian.rail.width.v4'))
  const fallback = 400
  return Number.isFinite(value) && value >= RAIL_MIN && value <= RAIL_MAX ? value : fallback
}
const railPreferredWidth = ref(storedRailNumber())
const railWidth = computed(() => Math.min(railPreferredWidth.value, railMaxWidth()))
// The rail always starts closed. Readers open it explicitly, and opening
// another note closes it again so the reading column remains the default focus.
const railCollapsed = ref(true)
let railNoteId = ''
// Navigating inside the expansion tree should keep the rail open so the tree
// and lineage stay in view; ordinary note links keep the existing collapse.
let keepRailOnNextNote = false
// Codex switches its trailing panel to an overlay before the reading column
// drops below 352px. The file tree stays put; the panel floats above the page.
const isRailOverlay = computed(() => viewportWidth.value <= 1080)
const railAvailable = computed(() => viewportWidth.value > 760 && !railCollapsed.value)

function broadcastRailState(): void {
  window.dispatchEvent(new CustomEvent('yb-rail-state', { detail: { open: !railCollapsed.value } }))
}

watch(railCollapsed, () => broadcastRailState())

const videoOpen = ref(false)
const videoPortrait = ref(false)
const VIDEO_RECT_KEY = 'yebian.video.rect.v1'
const VIDEO_CHROME = 80
const VIDEO_VOLUME_KEY = 'yebian.video.appVolume.v1'
interface VideoRect {
  x: number
  y: number
  w: number
  h: number
}
interface StoredVideoRect extends VideoRect {
  chrome?: number
}
const videoRect = ref<VideoRect | null>(null)
const storedVideoVolumeRaw = window.localStorage.getItem(VIDEO_VOLUME_KEY)
const storedVideoVolume = storedVideoVolumeRaw === null ? null : Number(storedVideoVolumeRaw)
const videoAppVolume = ref(
  storedVideoVolume !== null && Number.isFinite(storedVideoVolume)
    ? Math.min(100, Math.max(0, storedVideoVolume))
    : 100,
)
const videoLastAudible = ref(videoAppVolume.value > 0 ? videoAppVolume.value : 100)
const videoMuted = computed(() => videoAppVolume.value <= 0)
let videoVolumeTimer = 0
const floatingAnno = ref(false)
const floatingAnnoId = ref('')
const floatingStage = ref<'toolbar' | 'composer' | ''>('')
const floatingAnchor = ref<{ left: number; right: number; top: number; bottom: number; width: number } | null>(null)
const floatingEl = ref<HTMLElement | null>(null)
const floatingMeasured = ref({ stage: '', width: 0, height: 0 })
let floatingFrame = 0
let floatingObserver: ResizeObserver | null = null
let selectionCaptureSeq = 0
const railResizing = ref(false)
const railAnimating = ref(false)
const railStyle = computed(() => ({ '--rail-width': `${railWidth.value}px` }))
let railStartX = 0
let railStartWidth = 0
let railAnimTarget: boolean | null = null
let railAnimTimer: number | undefined
let railAnimToken = 0
const docScroll = ref<HTMLElement | null>(null)
const relocating = ref(false)
const relocateNotice = ref('')
const relocateError = ref('')
const orphanDeleteId = ref('')
let orphanDeleteTimer = 0

function armOrphanDelete(id: string): void {
  orphanDeleteId.value = id
  window.clearTimeout(orphanDeleteTimer)
  orphanDeleteTimer = window.setTimeout(() => {
    orphanDeleteId.value = ''
  }, 4000)
}

function cancelOrphanDelete(): void {
  window.clearTimeout(orphanDeleteTimer)
  orphanDeleteId.value = ''
}

function confirmOrphanDelete(id: string): void {
  window.clearTimeout(orphanDeleteTimer)
  orphanDeleteId.value = ''
  void removeAnnotation(id)
}

const note = computed(() => detail.value?.meta)
const htmlNote = computed(() => isHtmlNote(note.value))
const htmlFrame = ref<HTMLIFrameElement | null>(null)
const htmlFrameDoc = ref('')
const htmlFrameReady = ref(false)
let htmlFrameLoadWaiters: Array<() => void> = []
let loadSeq = 0
let stopHtmlTheme: (() => void) | undefined

function syncHtmlNoteTheme(): void {
  postHtmlNoteTheme(htmlFrame.value)
}

function buildHtmlFrameDoc(body: string | null | undefined): string {
  return body ? buildHtmlNoteDoc(body) : ''
}

function onHtmlFrameLoad(): void {
  htmlFrameReady.value = Boolean(htmlFrameDoc.value)
  syncHtmlNoteTheme()
  const waiters = htmlFrameLoadWaiters
  htmlFrameLoadWaiters = []
  for (const resolve of waiters) resolve()
}

function waitForHtmlFrameLoad(): Promise<void> {
  return new Promise((resolve) => {
    let settled = false
    let timer = 0
    const finish = (): void => {
      if (settled) return
      settled = true
      window.clearTimeout(timer)
      htmlFrameLoadWaiters = htmlFrameLoadWaiters.filter((item) => item !== finish)
      resolve()
    }
    timer = window.setTimeout(finish, 1500)
    htmlFrameLoadWaiters.push(finish)
  })
}

async function preloadHtmlFrame(doc: string): Promise<void> {
  if (htmlFrameReady.value && htmlFrameDoc.value === doc) return
  htmlFrameDoc.value = doc
  htmlFrameReady.value = false
  await waitForHtmlFrameLoad()
}

function switchToMarkdownView(): void {
  showLayoutView.value = false
  void nextTick(() => {
    paintHighlights()
  })
}

function switchToLayoutView(): void {
  if (!noteLayout.value || !layoutFrameDoc.value) return
  showLayoutView.value = true
  void nextTick(() => applyLayoutFrameTheme(layoutFrame.value))
}

function onLayoutFrameClick(event: MouseEvent): void {
  const link = (event.target as Element | null)?.closest<HTMLAnchorElement>('a[href]')
  if (!link) return
  const href = (link.getAttribute('href') ?? '').trim()
  if (!href) {
    event.preventDefault()
    return
  }
  if (href.startsWith('#')) return
  event.preventDefault()
  if (isVibeFatherNote.value && isVibeFatherUrl(href)) return
  if (/^https?:\/\//i.test(href) || /^mailto:/i.test(href)) {
    void api.openExternalUrl(href)
  }
}

function bindLayoutFrameLinks(): void {
  const doc = layoutFrame.value?.contentDocument
  const root = doc?.documentElement
  if (!doc || !root || root.dataset.ybLayoutBound === '1') return
  root.dataset.ybLayoutBound = '1'
  doc.addEventListener('click', onLayoutFrameClick)
}

function onLayoutFrameLoad(): void {
  applyLayoutFrameTheme(layoutFrame.value)
  bindLayoutFrameLinks()
}

const historyNote = computed(() => {
  const meta = note.value
  return meta ? canOpenHistoricalMap(meta) : false
})
const artifact = computed(() => detail.value?.artifact ?? null)
const isVibeFatherNote = computed(() => isVibeFatherModuleNote(note.value))
const vfHeaderMeta = computed(() => {
  if (!isVibeFatherNote.value) return { title: '', kicker: '' }
  const body = versionPreview.value?.body ?? detail.value?.body ?? ''
  return {
    title: body.match(/<!--\s*vf-title:\s*(.+?)\s*-->/)?.[1]?.trim() || '',
    kicker: body.match(/<!--\s*vf-kicker:\s*(.+?)\s*-->/)?.[1]?.trim() || '',
  }
})
const displayNoteTitle = computed(() => vfHeaderMeta.value.title || note.value?.title || '')
const vfNoteKicker = computed(() => vfHeaderMeta.value.kicker)
// VibeFather notes keep `原始链接` only as a provenance label. Never expose or
// launch vibefather.ai from their reader surface.
const noteSourceUrl = computed(() => {
  const url = artifact.value?.source?.url?.trim() ?? ''
  if (!url) return ''
  if (isVibeFatherNote.value && isVibeFatherUrl(url)) return ''
  return url
})
// Reading-list ids can be path-derived when two files share the same front
// matter id; generated revisions and manual snapshots are stored under the
// stable front-matter id. Always use the artifact id for production records.
const productionNoteId = computed(() => detail.value?.artifact?.noteId?.trim() || note.value?.id || '')
function jobTargetsNote(job: ProductionJob): boolean {
  const meta = note.value
  if (!meta) return false
  // A rerun started from this note carries its exact path. When duplicate
  // copies share the same front-matter id, the path is the only safe match.
  if (job.noteRelPath) return job.noteRelPath === meta.relPath
  return job.noteId === meta.id
}
const noteActiveJob = computed<ProductionJob | null>(() => {
  if (!note.value?.id) return null
  const jobs = production.jobs.filter((job) => jobTargetsNote(job) && (job.status === 'queued' || job.status === 'running'))
  return jobs.find((job) => job.status === 'running') ?? jobs.find((job) => job.status === 'queued') ?? null
})
const activeGeneratedVersion = computed(() =>
  noteVersions.value.find((version) => version.isActive) ?? null,
)
const currentVersionRow = computed<RailVersion | null>(() => {
  const meta = note.value
  if (!artifact.value || !meta) return null
  const active = activeGeneratedVersion.value
  return {
    id: CURRENT_VERSION_ID,
    kind: 'current',
    label: '当前正文',
    isCurrent: true,
    isActive: true,
    reason: '当前正在阅读',
    note: '',
    revision: active?.revision ?? artifact.value.revision ?? null,
    chars: meta.chars,
    bytes: 0,
    createdAt: meta.mtime,
    live: true,
  }
})
const versionRows = computed<RailVersion[]>(() => {
  const current = currentVersionRow.value
  if (!current) return []
  return [current, ...noteVersions.value]
})
const selectedVersion = computed(() =>
  versionRows.value.find((version) => version.id === selectedVersionId.value) ?? null,
)
const previewVersion = computed<ProductionVersion | null>(() => {
  if (versionBodyLoading.value && selectedVersion.value && !selectedVersion.value.live) {
    return selectedVersion.value
  }
  return versionPreview.value?.version ?? null
})
const displayParsed = computed(() => versionPreview.value?.parsed ?? parsed.value)
const isNativeMarkdown = computed(() => Boolean(displayParsed.value?.native) && !isVibeFatherNote.value)
const VF_RELATED_HEADING = '顺便把这些关联概念也搞明白'
const vfRelatedCards = computed<VibeFatherConceptCard[]>(() => {
  if (!isVibeFatherNote.value) return []
  const section = displayParsed.value?.sections.find((item) => item.heading === VF_RELATED_HEADING)
  if (!section) return []
  const ids: string[] = []
  for (const block of section.blocks) {
    for (const match of block.html.matchAll(/href="#\/note\/([^"]+)"/g)) {
      const id = decodeURIComponent(match[1])
      if (!ids.includes(id)) ids.push(id)
    }
  }
  if (!ids.length) return []
  const notesById = new Map(library.notes.map((item) => [item.id, item]))
  const cards: VibeFatherConceptCard[] = []
  for (const id of ids) {
    const meta = notesById.get(id)
    if (!meta) continue
    const card = toVibeFatherConceptCard(meta)
    if (card) cards.push(card)
  }
  return cards
})

watch(
  [displayParsed, () => note.value?.relPath, htmlNote],
  ([value, relPath]) => {
    if (!value || !relPath || htmlNote.value) return
    const root = document.querySelector<HTMLElement>('.doc-main')
    if (root) void hydrateNoteAssets(root, relPath)
  },
  { flush: 'post' },
)

function clearMapTokens(): void {
  const root = document.querySelector<HTMLElement>('.doc-main')
  if (!root) return
  for (const token of root.querySelectorAll<HTMLElement>('.note-map-token')) {
    const parent = token.parentNode
    token.replaceWith(document.createTextNode(token.textContent || ''))
    parent?.normalize()
  }
}

function applyMapTokens(): void {
  clearMapTokens()
  if (!mapLinks.enabled || !detail.value) return
  const root = document.querySelector<HTMLElement>('.doc-main')
  if (!root) return
  const labels = new Map<string, MapPoint>()
  for (const point of mapLinks.points) {
    for (const label of [point.label, point.place]) {
      if (label && label.length >= 2 && !labels.has(label)) labels.set(label, point)
    }
  }
  if (!labels.size) return
  const pattern = [...labels.keys()]
    .sort((left, right) => right.length - left.length)
    .map((label) => label.replace(/[.*+?^${}()|[\]\\]/g, '\\$&'))
    .join('|')
  const matcher = new RegExp(`(${pattern})`, 'g')

  const walker = document.createTreeWalker(root, NodeFilter.SHOW_TEXT, {
    acceptNode(node) {
      const parent = node.parentElement
      if (!parent || !node.nodeValue?.trim()) return NodeFilter.FILTER_REJECT
      if (parent.closest('a, button, code, pre, textarea, .note-map-token, .note-title-row')) {
        return NodeFilter.FILTER_REJECT
      }
      return NodeFilter.FILTER_ACCEPT
    },
  })
  const nodes: Text[] = []
  while (walker.nextNode()) nodes.push(walker.currentNode as Text)

  for (const node of nodes) {
    const text = node.nodeValue || ''
    const matches = [...text.matchAll(matcher)]
    if (!matches.length) continue
    const fragment = document.createDocumentFragment()
    let offset = 0
    for (const match of matches) {
      const index = match.index ?? 0
      const label = match[0]
      const point = labels.get(label)
      if (!point) continue
      if (index > offset) fragment.append(text.slice(offset, index))
      const token = document.createElement('span')
      token.className = 'note-map-token'
      token.textContent = label
      token.setAttribute('role', 'button')
      token.setAttribute('tabindex', '0')
      token.title = `打开地图：${point.place || point.label}`
      token.addEventListener('click', (event) => {
        event.stopPropagation()
        openMapPoint(point)
      })
      token.addEventListener('keydown', (event) => {
        if (event.key === 'Enter' || event.key === ' ') {
          event.preventDefault()
          openMapPoint(point)
        }
      })
      fragment.append(token)
      offset = index + label.length
    }
    if (offset < text.length) fragment.append(text.slice(offset))
    node.replaceWith(fragment)
  }
}

function syncMapPoints(): void {
  const current = detail.value
  if (!current) return
  const meta = current.meta
  const text = [
    meta.title,
    ...(meta.events || []),
    ...(meta.periods || []),
    current.body,
  ].join('\n')
  setMapLinks(meta.id, extractMapPoints(text))
}

watch(
  detail,
  () => {
    void nextTick(() => {
      syncMapPoints()
      applyMapTokens()
    })
  },
  { flush: 'post' },
)

watch(
  () => mapLinks.enabled,
  () => void nextTick(applyMapTokens),
)
// Sources can come from an artifact sidecar (`kind: "bili"`) or from note
// front matter (`来源: "B站"`); the URL is the reliable signal for both.
const sourceIsBili = computed(() => {
  const source = artifact.value?.source
  if (!source) return false
  if (isVibeFatherNote.value && isVibeFatherUrl(source.url)) return false
  return /bilibili\.com|b23\.tv/i.test(noteSourceUrl.value) || /bili|B站/i.test(source.kind)
})
const sourceLinkLabel = computed(() => sourceIsBili.value ? '原视频' : '原文')
const quickResetUrl = computed(() => {
  const url = noteSourceUrl.value
  return looksLikeBiliLink(url) ? url : ''
})
const quickResetPromptName = computed(() => production.settings?.defaultPrompt?.trim() || '成稿 Agent')
const quickResetEngines = ENGINE_PRESETS
const quickResetVisualSkillOptions = computed(() => quickResetVisualSkills.value.filter((item) => item.ready))
const quickResetDefaultVisualSkill = computed(() => production.settings?.visualSkill?.trim() || '')
const quickResetDefaultVisualSkillLabel = computed(() => {
  const id = quickResetDefaultVisualSkill.value
  if (!id) return '原自动导演'
  return quickResetVisualSkills.value.find((item) => item.id === id)?.name || id
})
const quickResetDefaultVisualModeLabel = computed(() => {
  if (quickResetDefaultVisualSkill.value) return `旧视觉（${quickResetDefaultVisualSkillLabel.value}）`
  return production.settings?.visualLayout === true ? '整篇阅读版式' : '旧视觉导演'
})
const quickResetEffectiveVisualMode = computed<'layout' | 'legacy'>(() => {
  if (quickResetVisualMode.value === 'layout') return 'layout'
  if (quickResetVisualMode.value === 'legacy') return 'legacy'
  if (quickResetDefaultVisualSkill.value) return 'legacy'
  return production.settings?.visualLayout === true ? 'layout' : 'legacy'
})
const quickResetVisualSkillLabel = computed(() => {
  const id = quickResetVisualSkill.value
  if (!id) return `默认（${quickResetDefaultVisualSkillLabel.value}）`
  return quickResetVisualSkills.value.find((item) => item.id === id)?.name || id
})
const quickResetFullVisualLabel = computed(() => {
  if (quickResetVisualSkill.value || quickResetDefaultVisualSkill.value) {
    return quickResetVisualSkillLabel.value
  }
  return production.settings?.visualLayout === true ? '整篇阅读版式' : '旧视觉导演'
})
function engineTemplateId(value: string | undefined): EngineTemplateId | null {
  const id = value?.trim() ?? ''
  return isEngineTemplate(id) ? id : null
}
const quickResetDefaultEngine = computed<EngineTemplateId>(() => (
  engineTemplateId(artifact.value?.run?.projectName)
  ?? engineTemplateId(production.settings?.defaultTemplate)
  ?? 'ai-note'
))
const quickResetRunHint = computed(() => (
  `${quickResetEngine.value === 'tech-note'
    ? '技术笔记 · 转写 + 画面识别 + 术语校正 · 全部分P'
    : `AI 成稿 · ${quickResetPromptName.value} · 全部分P`} · 视觉：${quickResetFullVisualLabel.value}`
))
const quickResetErrorMessage = computed(() => {
  const raw = quickResetError.value
  // A CDN 403 is a transient Bilibili rejection, not an expired login. Say
  // that plainly instead of leaving the raw HTTP string in the reading rail.
  if (/403/.test(raw) && raw.includes('B站')) return 'B 站临时拒绝了音频下载（403），再试一次即可。'
  return raw
})
const biliVideo = computed<{ bvid: string; page: number } | null>(() => {
  const source = artifact.value?.source
  if (!source || !sourceIsBili.value) return null
  const bvid = noteSourceUrl.value.match(/BV[0-9A-Za-z]{10}/)?.[0]
  if (!bvid) return null
  const page = Number(noteSourceUrl.value.match(/[?&]p=(\d+)/)?.[1] ?? 1)
  return { bvid, page: Number.isInteger(page) && page > 0 ? page : 1 }
})
const videoEmbedUrl = computed(() => {
  const video = biliVideo.value
  if (!video) return ''
  // The desktop external player collapses to a control-less mobile frame when
  // the window is narrow/tall. The mobile player keeps a real seek slider at
  // those sizes; app volume is controlled by the dock below.
  const params = new URLSearchParams({
    bvid: video.bvid,
    page: String(video.page),
    t: '0',
    autoplay: '1',
    hideCoverInfo: '1',
    isOutside: 'true',
    high_quality: '1',
    danmaku: '0',
  })
  return `https://www.bilibili.com/blackboard/html5mobileplayer.html?${params.toString()}`
})
const videoStyle = computed(() => {
  const rect = videoRect.value
  if (!rect) return undefined
  return {
    left: `${rect.x}px`,
    top: `${rect.y}px`,
    width: `${rect.w}px`,
    height: `${rect.h}px`,
  }
})
const authorTag = computed(() => (note.value?.tags ?? []).find((tag) => /^(?:UP主|作者)[/／]/.test(tag)) ?? '')
const bylineAuthor = computed(() => authorTag.value.replace(/^(?:UP主|作者)[/／]\s*/, '').trim())
const videoDisplayTitle = computed(() => note.value?.title?.trim() || artifact.value?.title?.trim() || '原视频')
const videoAuthor = computed(() => bylineAuthor.value || artifact.value?.source?.author?.trim() || '')
const visibleTags = computed(() => (note.value?.tags ?? []).filter((tag) => tag !== authorTag.value))
function tagLabel(tag: string): string {
  return tag.includes('/') ? tag.split('/').pop() ?? tag : tag
}
// Prefixes are hidden in the note header; the visual style keeps the
// domain/topic distinction that the prefix used to carry.
function tagClass(tag: string): string {
  const prefix = tag.split('/')[0]
  if (prefix === '领域') return 'tag--domain'
  if (prefix === '主题') return 'tag--topic'
  return ''
}
function wikiKey(value: string): string {
  return value
    .replace(/\\"/g, '"')
    .replace(/[“”"‘’']/g, '')
    .replace(/\s+/g, '')
    .toLowerCase()
}

const wikiIndex = computed(() => {
  const map = new Map<string, { id: string; title: string }>()
  for (const item of library.notes) map.set(wikiKey(item.title), { id: item.id, title: item.title })
  return map
})

function resolveWiki(title: string): { id: string; title: string } | null {
  const direct = wikiIndex.value.get(wikiKey(title))
  if (direct) return direct
  const base = title.split('/').pop() ?? title
  return wikiIndex.value.get(wikiKey(base)) ?? null
}

const sourceTitle = computed(() => {
  const source = artifact.value?.title?.trim() ?? ''
  const current = note.value?.title?.trim() ?? ''
  const strip = (value: string) => value.replace(/[。.!！?？]+$/, '')
  return source && strip(source) !== strip(current) ? source : ''
})
const relativePath = computed(() => {
  const rel = note.value?.relPath ?? ''
  const index = rel.lastIndexOf('/')
  return index < 0
    ? { dir: '', name: rel }
    : { dir: rel.slice(0, index), name: rel.slice(index + 1) }
})
const pathCopied = ref(false)
let pathCopyTimer = 0
const blockOrder = computed(() => {
  const map: Record<string, number> = {}
  parsed.value?.allBlocks.forEach((block, index) => {
    map[block.id] = index
  })
  return map
})

const sortedAnnotations = computed(() =>
  [...annotations.value].sort((a, b) => {
    const byBlock = (blockOrder.value[a.blockId] ?? 99999) - (blockOrder.value[b.blockId] ?? 99999)
    if (byBlock) return byBlock
    return (a.segments[0]?.start ?? 0) - (b.segments[0]?.start ?? 0)
  }),
)

const orphans = computed(() =>
  sortedAnnotations.value.filter((anno) => blockOrder.value[anno.blockId] === undefined),
)

const validAnnotations = computed(() =>
  sortedAnnotations.value.filter((anno) => blockOrder.value[anno.blockId] !== undefined),
)

const railAnnoFilters = computed(() => {
  const items = validAnnotations.value
  const counts: Record<RailAnnoFilter, number> = {
    all: items.length,
    note: items.filter((anno) => anno.body.trim().length > 0).length,
    mark: items.filter((anno) => anno.body.trim().length === 0).length,
  }
  const labels: Array<[RailAnnoFilter, string]> = [
    ['all', '全部'],
    ['note', '批注'],
    ['mark', '划线'],
  ]
  return labels.map(([key, label]) => ({ key, label, count: counts[key] }))
})

const railAnnotations = computed(() => {
  const filter = railAnnoFilter.value
  return validAnnotations.value
    .map((annotation) => ({
      annotation,
      index: sortedAnnotations.value.findIndex((item) => item.id === annotation.id),
    }))
    .filter(({ annotation }) => {
      // Keep the row being edited visible even when its saved body has not
      // caught up with the filter yet (for example adding a first note).
      if (editingAnnotationId.value === annotation.id) return true
      if (filter === 'all') return true
      if (filter === 'note') return annotation.body.trim().length > 0
      return annotation.body.trim().length === 0
    })
})

const viewerAnnotation = computed(() =>
  annotations.value.find((anno) => anno.id === viewerAnnotationId.value) ?? null,
)
const viewerIndex = computed(() =>
  sortedAnnotations.value.findIndex((anno) => anno.id === viewerAnnotationId.value),
)
const viewerStyle = computed<{ left: string; top: string; width: string }>(() => {
  const anchor = viewerAnchor.value
  if (!anchor) return { left: '12px', top: '12px', width: '344px' }
  const width = Math.min(344, window.innerWidth - 24)
  const estimated = viewerMeasured.value.height || 164
  const left = Math.max(12, Math.min(anchor.left, window.innerWidth - width - 12))
  let top = anchor.bottom + 10
  if (top + estimated > window.innerHeight - 12) top = anchor.top - estimated - 10
  top = Math.max(12, Math.min(top, Math.max(12, window.innerHeight - estimated - 12)))
  return { left: `${Math.round(left)}px`, top: `${Math.round(top)}px`, width: `${Math.round(width)}px` }
})
function floatingBlockRight(): number | null {
  if (floatingStage.value === 'toolbar') {
    const selection = window.getSelection()
    if (!selection || !selection.rangeCount) return null
    const node = selection.getRangeAt(0).startContainer
    const element = node.nodeType === Node.TEXT_NODE ? node.parentElement : node as HTMLElement
    return element?.closest<HTMLElement>('[data-block]')?.getBoundingClientRect().right ?? null
  }
  const selector = floatingAnnoId.value
    ? `.anno-hl[data-anno="${CSS.escape(floatingAnnoId.value)}"]`
    : '.anno-pending-mark'
  return document.querySelector<HTMLElement>(selector)?.closest<HTMLElement>('[data-block]')?.getBoundingClientRect().right ?? null
}
const floatingStyle = computed<{ left: string; top: string; width: string } | undefined>(() => {
  const anchor = floatingAnchor.value
  if (!anchor) return undefined
  const docRect = docScroll.value?.getBoundingClientRect()
  const contentTop = Math.max(12, (docRect?.top ?? 0) + 8)
  const stage = floatingStage.value
  const measured = floatingMeasured.value.stage === stage ? floatingMeasured.value.height : 0
  const blockRight = Math.max(anchor.right, floatingBlockRight() ?? anchor.right)
  if (stage === 'toolbar') {
    const width = 292
    const docRight = docRect?.right ?? window.innerWidth - 12
    // Only use the right side when it is truly outside the reading column.
    // Placing the bar right of a short selection that sits mid-paragraph used
    // to cover the rest of the same line.
    if (blockRight + 12 + width <= docRight - 8) {
      return {
        left: `${Math.round(blockRight + 12)}px`,
        top: `${Math.round(Math.max(contentTop, Math.min(anchor.top - 7, window.innerHeight - 56)))}px`,
        width: `${width}px`,
      }
    }
    const left = Math.max(12, Math.min(anchor.left + anchor.width / 2 - width / 2, window.innerWidth - width - 12))
    const above = anchor.top - 52
    // Prefer above the first selected line; fall back below the last line when
    // the selection is near the app bar.
    const top = above >= contentTop
      ? above
      : Math.max(contentTop, Math.min(anchor.bottom + 8, window.innerHeight - 56))
    return { left: `${Math.round(left)}px`, top: `${Math.round(top)}px`, width: `${width}px` }
  }
  // Measure the rendered sheet; a fixed 360px estimate made short cards near
  // the bottom of the viewport drift away from the highlighted sentence.
  const estimated = measured || 236
  const rail = document.querySelector<HTMLElement>('.note-layout:not(.rail-collapsed) .rail')?.getBoundingClientRect()
  if (rail && rail.width >= 220) {
    const width = Math.min(360, rail.width - 16)
    const top = Math.max(
      rail.top + 8,
      Math.min(anchor.top - 8, rail.bottom - estimated - 12),
    )
    return {
      left: `${Math.round(rail.left + 8)}px`,
      top: `${Math.round(top)}px`,
      width: `${Math.round(width)}px`,
    }
  }
  const width = Math.min(360, window.innerWidth - 24)
  const rightSpace = window.innerWidth - blockRight - 12
  let left: number
  let top: number
  if (rightSpace >= width + 14) {
    // Enough true page margin outside the reading column: keep both the
    // selected line and the rest of its paragraph visible.
    left = blockRight + 14
    top = Math.max(contentTop, Math.min(anchor.top, window.innerHeight - estimated - 12))
  } else {
    // Narrow reading column: place the sheet below the selection, and above
    // it if the bottom would run off screen. Never cover the selected text.
    left = Math.max(12, Math.min(anchor.left, window.innerWidth - width - 12))
    top = anchor.bottom + 10
    if (top + estimated > window.innerHeight - 12) {
      top = Math.max(contentTop, anchor.top - estimated - 10)
    }
    top = Math.max(contentTop, Math.min(top, window.innerHeight - estimated - 12))
  }
  return { left: `${Math.round(left)}px`, top: `${Math.round(top)}px`, width: `${Math.round(width)}px` }
})

const verifiedFactCount = computed(() =>
  facts.value.filter((fact) => factHasEvidence(fact)).length,
)

const attentionFactCount = computed(() =>
  facts.value.filter((fact) => !factHasEvidence(fact)).length,
)

const railShowsDomain = computed(() => {
  const domains = new Set(facts.value.map((fact) => (fact.domain === 'history' ? 'history' : 'other')))
  return domains.size > 1
})

const railFacts = computed(() => {
  const priority: Record<string, number> = { disputed: 0, unsupported: 1, candidate: 2, verified: 3 }
  const source = factFilter.value === 'attention'
    ? facts.value.filter((fact) => !factHasEvidence(fact))
    : facts.value
  return [...source].sort((left, right) =>
    (priority[factStatusKey(left)] ?? 9) - (priority[factStatusKey(right)] ?? 9) || right.updatedAt - left.updatedAt,
  )
})

const traceRunning = computed(() => ['queued', 'running'].includes(traceJob.value?.status ?? ''))
const traceStatusText = computed(() => {
  const status = traceJob.value?.status ?? ''
  return ({
    queued: '排队中',
    running: '进行中',
    success: '已完成',
    error: '失败',
    cancelled: '已取消',
    interrupted: '已中断',
  } as Record<string, string>)[status] ?? status
})

const glossaryGroups = computed(() => {
  const source = displayParsed.value
  if (!source) return []
  const order: string[] = []
  const map = new Map<string, typeof source.glossary>()
  for (const item of source.glossary) {
    if (!map.has(item.cat)) {
      map.set(item.cat, [])
      order.push(item.cat)
    }
    map.get(item.cat)?.push(item)
  }
  return order.map((cat) => ({ cat, items: map.get(cat) ?? [] }))
})

function pad(value: number): string {
  return String(value).padStart(2, '0')
}

function formatTime(ms: number): string {
  const date = new Date(ms)
  return `${date.getMonth() + 1}-${date.getDate()} ${String(date.getHours()).padStart(2, '0')}:${String(
    date.getMinutes(),
  ).padStart(2, '0')}`
}

async function openArtifact(): Promise<void> {
  if (!artifact.value) return
  await loadProduction()
  const job = production.jobs.find((item) => item.noteId === artifact.value?.noteId)
  productionUi.taskId = job?.id ?? ''
  productionUi.view = job ? 'home' : 'home'
  void router.push('/studio')
}

function resetQuickReset(): void {
  quickResetSeq += 1
  quickResetEngineTouched = false
  quickResetVisualSkillTouched = false
  quickResetVisualMode.value = ''
  quickResetBusy.value = false
  visualRerunBusy.value = false
  visualRerunError.value = ''
  visualRerunNotice.value = ''
  noteJobBusy.value = false
  observedNoteJobId = ''
  noteJobOutcome.value = ''
  window.clearTimeout(noteJobOutcomeTimer)
  quickResetError.value = ''
  quickResetConflict.value = null
  quickResetPending.value = null
}

function dismissQuickResetError(): void {
  quickResetError.value = ''
  noteJobOutcome.value = ''
}

function dismissVisualRerunError(): void {
  visualRerunError.value = ''
}

function chooseQuickResetEngine(engine: EngineTemplateId): void {
  quickResetEngineTouched = true
  quickResetEngine.value = engine
}

async function loadQuickResetVisualSkills(force = false): Promise<void> {
  if (quickResetVisualSkillsBusy.value || (quickResetVisualSkillsLoaded && !force)) return
  quickResetVisualSkillsBusy.value = true
  try {
    quickResetVisualSkills.value = await api.productionVisualSkills()
    quickResetVisualSkillsLoaded = true
    if (!quickResetVisualSkillTouched) {
      const preferred = quickResetDefaultVisualSkill.value
      quickResetVisualSkill.value = quickResetVisualSkills.value.some((item) => item.id === preferred && item.ready) ? preferred : ''
    }
  } catch {
    quickResetVisualSkills.value = []
  } finally {
    quickResetVisualSkillsBusy.value = false
  }
}

function chooseQuickResetVisualSkill(skillId: string): void {
  quickResetVisualSkillTouched = true
  quickResetVisualSkill.value = skillId
}

function chooseQuickResetVisualMode(value: string): void {
  const next = value === 'layout' || value === 'legacy' ? value : ''
  quickResetVisualMode.value = next
  if (next === 'layout') {
    const preferred = quickResetDefaultVisualSkill.value
    quickResetVisualSkillTouched = false
    quickResetVisualSkill.value = quickResetVisualSkills.value.some((item) => item.id === preferred && item.ready)
      ? preferred
      : ''
  }
}

async function startVisualRerun(): Promise<void> {
  if (visualRerunBusy.value || !note.value) return
  const target = note.value
  visualRerunBusy.value = true
  visualRerunError.value = ''
  visualRerunNotice.value = ''
  try {
    const mode = quickResetVisualMode.value
    const result = await api.productionRerunVisual({
      noteId: productionNoteId.value || target.id,
      notePath: target.relPath,
      visualSkill: mode === 'layout' ? '' : quickResetVisualSkill.value,
      visualMode: mode === 'layout' ? 'layout' : mode === 'legacy' ? 'legacy' : '',
    })
    if (note.value?.id !== target.id) return
    await load(target.id)
    if (note.value?.id !== target.id) return
    const detail = result.changed
      ? `${result.detail} · 版本 v${result.revision}`
      : result.detail
    visualRerunNotice.value = result.warning.trim() ? `${detail} · ${result.warning.trim()}` : detail
    void refreshNotes()
  } catch (cause) {
    if (note.value?.id === target.id) visualRerunError.value = api.errorText(cause)
  } finally {
    visualRerunBusy.value = false
  }
}

async function runQuickReset(request: ProductionStartRequest, seq: number): Promise<void> {
  const job = await startProduction(request)
  if (seq !== quickResetSeq) return
  quickResetPending.value = null
  observedNoteJobId = job.id
}

function openNoteJob(): void {
  const job = noteActiveJob.value
  if (!job) return
  productionUi.taskId = job.id
  productionUi.view = 'home'
  void router.push('/studio')
}

const expandScrollMemory = new Map<string, number>()
let pendingExpandScroll: { id: string; top: number } | null = null

function rememberExpandScroll(): void {
  const id = note.value?.id
  if (!id) return
  const top = docScroll.value?.scrollTop ?? 0
  expandScrollMemory.set(id, top)
  if (expandScrollMemory.size > 40) {
    const oldest = expandScrollMemory.keys().next().value
    if (oldest) expandScrollMemory.delete(oldest)
  }
  pendingExpandScroll = { id, top }
}

async function waitForNoteReadable(id: string, fromId: string | undefined): Promise<boolean> {
  // A note written by the engine or created from the expand panel reaches the
  // index shortly after the command resolves. Wait briefly so navigation never
  // lands on "note not found".
  for (let attempt = 0; attempt < 20; attempt += 1) {
    if (note.value?.id !== fromId) return false
    try {
      const found = await api.getNote(id)
      if (found) return true
    } catch {
      // The next attempt may arrive after the index catches up.
    }
    await new Promise((resolve) => window.setTimeout(resolve, 200))
  }
  return true
}

async function openExpandedNote(id: string): Promise<void> {
  if (!id || id === note.value?.id) return
  const fromId = note.value?.id
  rememberExpandScroll()
  const readable = await waitForNoteReadable(id, fromId)
  if (!readable || note.value?.id !== fromId) return
  keepRailOnNextNote = true
  void router.push({ path: `/note/${id}` })
}

async function openExpandSource(payload: { id: string; quote: string }): Promise<void> {
  const id = payload?.id?.trim() ?? ''
  if (!id) return
  const quote = (payload.quote ?? '').replace(/\s+/g, '').slice(0, 80)
  if (id === note.value?.id) {
    if (quote) void nextTick(() => scrollToQuote(quote))
    return
  }
  const fromId = note.value?.id
  rememberExpandScroll()
  const readable = await waitForNoteReadable(id, fromId)
  if (!readable || note.value?.id !== fromId) return
  keepRailOnNextNote = true
  const nextQuery: Record<string, string> = { ...route.query } as Record<string, string>
  if (quote) nextQuery.cite = quote
  else delete nextQuery.cite
  void router.push({ path: `/note/${id}`, query: nextQuery })
}

function onExpandRemoved(fallbackId: string): void {
  if (fallbackId) {
    void openExpandedNote(fallbackId)
    return
  }
  const currentId = note.value?.id
  const next = library.notes.find((item) => item.id !== currentId)
  void router.push(next ? { path: `/note/${next.id}` } : { path: '/note' })
}

async function onExpandRenamed(payload: { id: string; title: string }): Promise<void> {
  if (!payload?.id || payload.id !== note.value?.id) return
  pendingExpandScroll = { id: payload.id, top: docScroll.value?.scrollTop ?? 0 }
  await load(payload.id)
}

async function stopNoteJob(): Promise<void> {
  const job = noteActiveJob.value
  if (!job || noteJobBusy.value) return
  const ok = await confirmAction({
    title: `停止「${job.title}」？`,
    detail: '尚未发布的步骤不会写回笔记。',
    confirmLabel: '停止任务',
    tone: 'danger',
  })
  if (!ok) return
  noteJobBusy.value = true
  quickResetError.value = ''
  try {
    await cancelProduction(job.id)
  } catch (cause) {
    quickResetError.value = api.errorText(cause)
  } finally {
    noteJobBusy.value = false
  }
}

async function startQuickReset(): Promise<void> {
  if (quickResetBusy.value) return
  const url = quickResetUrl.value
  if (!url) {
    quickResetError.value = '这篇笔记没有可用的 B 站来源链接。'
    return
  }
  const seq = ++quickResetSeq
  quickResetBusy.value = true
  quickResetError.value = ''
  noteJobOutcome.value = ''
  try {
    await loadProduction()
    const preview = await api.productionBiliPreview(url)
    if (seq !== quickResetSeq) return
    const promptName = production.settings?.defaultPrompt?.trim() || '成稿 Agent'
    const noteTask = promptByName(production.prompts, promptName)?.system?.trim() ?? ''
    const request = buildQuickBiliRequest(preview, url, {
      prompt: promptName,
      noteTask,
      searchProvider: production.settings?.searchProvider ?? 'deepseek',
      templateId: quickResetEngine.value,
      visualSkill: quickResetEngine.value === 'ai-note' || quickResetEngine.value === 'tech-note'
        ? (quickResetVisualMode.value === 'layout' ? '' : quickResetVisualSkill.value)
        : '',
    })
    const target = note.value
    if (target) {
      // Bind by exact file, not the index id: duplicate copies share front
      // matter but have different path-derived ids in the reading list.
      request.options.traceNotePath = target.relPath
    }
    const conflict = await api.productionConflictCheck(request)
    if (seq !== quickResetSeq) return
    if (conflict) {
      quickResetPending.value = { request, seq }
      quickResetConflict.value = conflict
      return
    }
    await runQuickReset(request, seq)
  } catch (cause) {
    if (seq === quickResetSeq) quickResetError.value = api.errorText(cause)
  } finally {
    if (seq === quickResetSeq) quickResetBusy.value = false
  }
}

async function applyQuickResetConflict(action: 'keep_both' | 'overwrite' | 'cancel'): Promise<void> {
  const pending = quickResetPending.value
  quickResetConflict.value = null
  quickResetPending.value = null
  if (action === 'cancel' || !pending) return
  const seq = pending.seq
  if (seq !== quickResetSeq) return
  quickResetBusy.value = true
  quickResetError.value = ''
  try {
    const request = {
      ...pending.request,
      options: { ...pending.request.options, conflictAction: action },
    }
    await runQuickReset(request, seq)
  } catch (cause) {
    if (seq === quickResetSeq) quickResetError.value = api.errorText(cause)
  } finally {
    if (seq === quickResetSeq) quickResetBusy.value = false
  }
}

function clampVideoRect(rect: VideoRect): VideoRect {
  const viewW = window.innerWidth
  const viewH = window.innerHeight
  const maxW = Math.max(260, Math.min(760, viewW - 24))
  const maxH = Math.max(200, Math.min(760, viewH - 74))
  const w = Math.min(Math.max(rect.w, 260), maxW)
  const h = Math.min(Math.max(rect.h, 200), maxH)
  const x = Math.min(Math.max(rect.x, 12), Math.max(12, viewW - w - 12))
  const y = Math.min(Math.max(rect.y, 62), Math.max(62, viewH - h - 12))
  return { x: Math.round(x), y: Math.round(y), w: Math.round(w), h: Math.round(h) }
}

function defaultVideoRect(): VideoRect {
  const w = Math.min(400, window.innerWidth - 24)
  const h = Math.round(w * 9 / 16) + VIDEO_CHROME
  // Start over the note list (bottom-left), not the reading/annotation side.
  return clampVideoRect({
    x: 18,
    y: window.innerHeight - h - 18,
    w,
    h,
  })
}

function pushVideoAppVolume(): void {
  void api.setAppAudioVolume(videoAppVolume.value / 100).catch(() => {
    // The WebView2 audio session may not exist until playback starts; the
    // player load callback retries.
  })
}

function scheduleVideoAppVolume(): void {
  window.clearTimeout(videoVolumeTimer)
  videoVolumeTimer = window.setTimeout(pushVideoAppVolume, 80)
}

function onVideoAppVolumeInput(event: Event): void {
  const value = Number((event.target as HTMLInputElement).value)
  if (!Number.isFinite(value)) return
  videoAppVolume.value = Math.min(100, Math.max(0, Math.round(value)))
  if (videoAppVolume.value > 0) videoLastAudible.value = videoAppVolume.value
  window.localStorage.setItem(VIDEO_VOLUME_KEY, String(videoAppVolume.value))
  scheduleVideoAppVolume()
}

function toggleVideoAppMute(): void {
  if (videoAppVolume.value > 0) {
    videoLastAudible.value = videoAppVolume.value
    videoAppVolume.value = 0
  } else {
    videoAppVolume.value = videoLastAudible.value > 0 ? videoLastAudible.value : 100
  }
  window.localStorage.setItem(VIDEO_VOLUME_KEY, String(videoAppVolume.value))
  pushVideoAppVolume()
}

function onVideoFrameLoad(): void {
  // The audio session is created slightly after the iframe load event; Bilibili
  // may also create it only when playback starts.
  window.setTimeout(pushVideoAppVolume, 250)
  window.setTimeout(pushVideoAppVolume, 900)
  window.setTimeout(pushVideoAppVolume, 2200)
  window.setTimeout(pushVideoAppVolume, 4500)
  window.setTimeout(pushVideoAppVolume, 7000)
}

function readVideoRect(): VideoRect | null {
  try {
    const raw = window.localStorage.getItem(VIDEO_RECT_KEY)
    if (!raw) return null
    const saved = JSON.parse(raw) as Partial<StoredVideoRect>
    if (![saved.x, saved.y, saved.w, saved.h].every((value) => typeof value === 'number' && Number.isFinite(value))) {
      return null
    }
    // Older builds stored the outer height with a 66px chrome. Keep the stage
    // height stable when the header/footer grow, instead of shrinking the video.
    const base = saved as VideoRect
    const previousChrome = typeof saved.chrome === 'number' ? saved.chrome : 66
    return clampVideoRect({ ...base, h: base.h + VIDEO_CHROME - previousChrome })
  } catch {
    return null
  }
}

function persistVideoRect(): void {
  if (!videoRect.value) return
  try {
    window.localStorage.setItem(VIDEO_RECT_KEY, JSON.stringify({ ...videoRect.value, chrome: VIDEO_CHROME }))
  } catch {
    // A locked-down webview can still use the geometry for this session.
  }
}

function beginVideoPointer(
  event: PointerEvent,
  bodyClass: string,
  onMove: (dx: number, dy: number) => void,
): void {
  if (
    document.body.classList.contains('is-video-grabbing')
    || document.body.classList.contains('is-video-resizing')
  ) return
  event.preventDefault()
  const startX = event.clientX
  const startY = event.clientY
  const target = event.currentTarget as HTMLElement | null
  try {
    target?.setPointerCapture(event.pointerId)
  } catch {
    // Pointer capture is best-effort; window listeners still cover the gesture.
  }
  document.body.classList.add(bodyClass)
  const move = (moveEvent: PointerEvent) => onMove(moveEvent.clientX - startX, moveEvent.clientY - startY)
  const end = () => {
    document.body.classList.remove(bodyClass)
    window.removeEventListener('pointermove', move)
    window.removeEventListener('pointerup', end)
    window.removeEventListener('pointercancel', end)
    window.removeEventListener('blur', end)
    persistVideoRect()
  }
  window.addEventListener('pointermove', move)
  window.addEventListener('pointerup', end)
  window.addEventListener('pointercancel', end)
  window.addEventListener('blur', end)
}

function startVideoDrag(event: PointerEvent): void {
  if (!videoRect.value) return
  if ((event.target as Element | null)?.closest('button')) return
  const origin = { ...videoRect.value }
  beginVideoPointer(event, 'is-video-grabbing', (dx, dy) => {
    videoRect.value = clampVideoRect({ ...origin, x: origin.x + dx, y: origin.y + dy })
  })
}

function startVideoResize(event: PointerEvent): void {
  if (!videoRect.value) return
  event.stopPropagation()
  const origin = { ...videoRect.value }
  videoPortrait.value = false
  beginVideoPointer(event, 'is-video-resizing', (dx, dy) => {
    videoRect.value = clampVideoRect({ ...origin, w: origin.w + dx, h: origin.h + dy })
  })
}

function toggleVideoPortrait(): void {
  if (!videoRect.value) return
  videoPortrait.value = !videoPortrait.value
  const height = videoPortrait.value
    ? Math.min(560, window.innerHeight - 74)
    : Math.round(videoRect.value.w * 9 / 16) + VIDEO_CHROME
  videoRect.value = clampVideoRect({ ...videoRect.value, h: height })
  persistVideoRect()
}

function resetVideoRect(): void {
  videoRect.value = defaultVideoRect()
  videoPortrait.value = false
  persistVideoRect()
}

function onVideoHeadDoubleClick(event: MouseEvent): void {
  if ((event.target as Element | null)?.closest('button')) return
  resetVideoRect()
}

function openChatTab(): void {
  selectRailTab('chat')
}

function openInBrowser(url: string): void {
  const target = url.trim()
  if (!target) return
  if (isVibeFatherNote.value && isVibeFatherUrl(target)) return
  if (!/^https?:\/\//i.test(target)) {
    void api.openExternalUrl(target)
    return
  }
  browserUrl.value = target
  selectRailTab('browser')
}

function onPluginBrowserOpen(event: Event): void {
  const detail = (event as CustomEvent<{ url?: string }>).detail
  try {
    const url = normalizePluginBrowserUrl(detail?.url)
    event.preventDefault()
    openInBrowser(url)
  } catch {
    // Invalid or non-http URLs stay unhandled so the plugin receives an error.
  }
}

function onBrowserClose(): void {
  browserUrl.value = ''
  if (railTab.value === 'browser') selectRailTab('notes')
}

function openChatCitation(citation: ChatCitation): void {
  const quote = citation.quote.replace(/\s+/g, '').slice(0, 80)
  if (citation.noteId === note.value?.id) {
    void router.replace({ path: route.path, query: { ...route.query, cite: quote } })
    void nextTick(() => scrollToQuote(quote))
    return
  }
  void router.push({ path: `/note/${citation.noteId}`, query: { cite: quote } })
}

function scrollToQuote(value: string): void {
  const needle = value.replace(/\s+/g, '')
  if (!needle) return
  const blocks = [...document.querySelectorAll<HTMLElement>('.doc [data-block]')]
  for (const length of [needle.length, 40, 20, 12]) {
    if (length < 4) continue
    const probe = needle.slice(0, length)
    const hit = blocks.find((block) => (block.textContent ?? '').replace(/\s+/g, '').includes(probe))
    if (!hit) continue
    hit.scrollIntoView({ block: 'center', behavior: 'smooth' })
    hit.classList.remove('cite-flash')
    void hit.offsetWidth
    hit.classList.add('cite-flash')
    window.setTimeout(() => hit.classList.remove('cite-flash'), 2000)
    return
  }
}

function openSourceVideo(): void {
  const url = noteSourceUrl.value
  if (!url) return
  if (biliVideo.value) {
    if (videoOpen.value) {
      closeSourceVideo()
      return
    }
    videoRect.value = videoRect.value
      ? clampVideoRect(videoRect.value)
      : (readVideoRect() ?? defaultVideoRect())
    videoOpen.value = true
    onVideoFrameLoad()
    return
  }
  openInBrowser(url)
}

function openSourceVideoExternal(): void {
  const url = noteSourceUrl.value
  if (url) void api.openExternalUrl(url)
}

function closeSourceVideo(): void {
  if (!videoOpen.value) return
  videoOpen.value = false
  videoPortrait.value = false
}

async function loadAnnotations(id: string): Promise<void> {
  annotations.value = await api.listAnnotations(id)
}

async function loadFacts(id: string): Promise<void> {
  try {
    facts.value = await api.productionNoteFacts(id, '')
  } catch {
    facts.value = []
  }
}

async function loadCitations(id: string): Promise<void> {
  citeError.value = ''
  citeNotice.value = ''
  citeEditingId.value = ''
  citeDraft.value = ''
  citeDeletingId.value = ''
  citeAdding.value = false
  citeBatchRunning.value = false
  citeBatchDone.value = 0
  citeBatchTotal.value = 0
  citeBatchStopping.value = false
  citeBatchAttempted.value = 0
  citeBatchFailures.value = []
  citeExpandedIds.value = []
  try {
    noteCitations.value = await api.productionNoteCitations(id)
  } catch {
    noteCitations.value = []
  }
}

async function startCite(): Promise<void> {
  const meta = note.value
  const body = detail.value?.body ?? ''
  if (!meta || !body.trim() || citeRunning.value || citeFillingId.value || citeBatchRunning.value) return
  citeRunning.value = true
  citeError.value = ''
  citeNotice.value = ''
  try {
    const report = await api.productionCiteNote({
      noteId: meta.id,
      title: meta.title,
      body,
      maxCitations: 6,
    })
    noteCitations.value = report.citations?.length
      ? report.citations
      : await api.productionNoteCitations(meta.id)
    if (report.status === 'no_sources') {
      citeError.value = report.summary || '没有找到可用出处；可以先用史料库补候选。'
    } else {
      citeNotice.value = report.summary || `已找出 ${report.citations.length} 条出处`
    }
  } catch (cause) {
    citeError.value = api.errorText(cause)
  } finally {
    citeRunning.value = false
  }
}

async function openCitation(citation: NoteCitation): Promise<void> {
  if (!citation.url) return
  try {
    openInBrowser(citation.url)
  } catch (cause) {
    citeError.value = `打开来源失败：${api.errorText(cause)}`
  }
}

function citationWorkLabel(value: string): string {
  let title = toSimplified((value || '').trim()).replace(/（[^）]*待补原文[^）]*）/g, '').trim()
  if (!title) return ''
  return title.startsWith('《') ? title : `《${title}》`
}

function citationQualityLabel(url: string, provider = '', status = ''): string {
  if (provider === 'local-search' && status !== 'found') return '本地候选'
  if (provider === 'local-corpus') return '本地库'
  const value = (url || '').toLowerCase()
  if (!value) return ''
  if (['zh.wikisource.org', 'ctext.org', 'shidianguji.com', 'njmuseum.org.cn'].some((host) => value.includes(host))) return '原文库'
  if (['read.nlc.cn', 'hathitrust.org', 'fhac.com.cn'].some((host) => value.includes(host))) return '目录'
  return '二手'
}

const citeEditingId = ref('')
const citeDraft = ref('')
const citeAdding = ref(false)
const citeDeletingId = ref('')
const citeFillingId = ref('')
const citeBatchRunning = ref(false)
const citeBatchDone = ref(0)
const citeBatchTotal = ref(0)
const citeBatchStopping = ref(false)
const citeBatchAttempted = ref(0)
const citeBatchBudget = ref(0.05)
const citeBatchFailures = ref<{ quote: string; reason: string }[]>([])
const citeExpandedIds = ref<string[]>([])
const citeNotice = ref('')
const citeForm = reactive({ noteQuote: '', workTitle: '', url: '', originalText: '' })
const pendingCitationCount = computed(() => noteCitations.value.filter((item) => item.status === 'candidate').length)
const linkedCitationCount = computed(() => noteCitations.value.filter((item) => Boolean(item.url)).length)
const localCandidateCount = computed(
  () => noteCitations.value.filter((item) => item.status === 'candidate' && item.provider === 'local-search').length,
)
const catalogOnlyCount = computed(
  () => noteCitations.value.filter((item) => item.status === 'candidate' && item.url && citationQualityLabel(item.url, item.provider) === '目录').length,
)
const citeBatchTargets = computed(() =>
  noteCitations.value.filter(
    (item) =>
      item.status === 'candidate' &&
      (item.url || item.provider === 'local-search') &&
      citationQualityLabel(item.url, item.provider) !== '目录',
  ),
)
const citeBatchCount = computed(() => citeBatchTargets.value.length)
const editingCitation = computed(() => noteCitations.value.find((item) => item.id === citeEditingId.value) ?? null)
const citeDraftDirty = computed(() => {
  if (!citeEditingId.value) return false
  return citeDraft.value.trim() !== toSimplified(editingCitation.value?.originalText ?? '').trim()
})
const citationHint = computed(() => {
  if (!pendingCitationCount.value) return ''
  if (catalogOnlyCount.value === pendingCitationCount.value) {
    return `${pendingCitationCount.value} 条候选只找到目录页；目录页没有正文，请手动补原文，或删除后加一条原文库链接。`
  }
  if (localCandidateCount.value) {
    return `${pendingCitationCount.value} 条待补原文，其中 ${localCandidateCount.value} 条已定位到本地全文库；可单条或批量用 AI 补原文。`
  }
  if (citeBatchCount.value) {
    return `${pendingCitationCount.value} 条待补原文；可单条 AI 补，或批量补齐 ${citeBatchCount.value} 条。`
  }
  return linkedCitationCount.value
    ? `${pendingCitationCount.value} 条待补原文；可打开来源读原文，或直接补原文。`
    : `${pendingCitationCount.value} 条待补原文；当前没有可打开的来源链接，可直接补原文。`
})

function shortReason(value: string): string {
  const text = (value || '').replace(/\s+/g, ' ').trim()
  return text.length > 140 ? `${text.slice(0, 140)}…` : text
}

function formatBudget(value: number): string {
  const amount = Number(value)
  if (!Number.isFinite(amount) || amount <= 0) return '0.00'
  return amount < 0.01 ? amount.toFixed(4) : amount.toFixed(2)
}

const citeOriginalProbes = new Map<string, HTMLElement>()
const citeOriginalOverflow = ref<Record<string, boolean>>({})
let citeOriginalObserver: ResizeObserver | null = null
let citeOriginalTimer = 0

/** Measure the unclamped text instead of guessing from character count: short
 * English quotes already wrap to two lines, where the clamp hides nothing. */
function setCiteOriginalProbe(id: string, el: unknown): void {
  if (!(el instanceof HTMLElement)) {
    citeOriginalProbes.delete(id)
    return
  }
  citeOriginalProbes.set(id, el)
  if (typeof ResizeObserver === 'undefined') return
  citeOriginalObserver ??= new ResizeObserver(() => scheduleCiteOriginalMeasure())
  citeOriginalObserver.observe(el)
}

function scheduleCiteOriginalMeasure(): void {
  window.clearTimeout(citeOriginalTimer)
  citeOriginalTimer = window.setTimeout(measureCiteOriginals, 40)
}

function measureCiteOriginals(): void {
  const next: Record<string, boolean> = {}
  for (const [id, probe] of citeOriginalProbes) {
    const lineHeight = Number.parseFloat(getComputedStyle(probe).lineHeight) || 0
    next[id] = lineHeight > 0 && probe.getBoundingClientRect().height > lineHeight * 2 + 1
  }
  citeOriginalOverflow.value = next
}

function isCiteOriginalOverflowing(id: string): boolean {
  return Boolean(citeOriginalOverflow.value[id])
}

watch(noteCitations, () => void nextTick(measureCiteOriginals), { deep: true })

function isCiteExpanded(id: string): boolean {
  return citeExpandedIds.value.includes(id)
}

function toggleCiteOriginal(id: string): void {
  citeExpandedIds.value = isCiteExpanded(id)
    ? citeExpandedIds.value.filter((item) => item !== id)
    : [...citeExpandedIds.value, id]
}

function stopCiteBatch(): void {
  if (citeBatchRunning.value) citeBatchStopping.value = true
}

function focusCiteEditor(): void {
  void nextTick(() => {
    const editor = document.querySelector<HTMLTextAreaElement>('.rail-cite-edit textarea')
    if (!editor) return
    editor.focus()
    editor.setSelectionRange(editor.value.length, editor.value.length)
  })
}

function focusCiteAction(id: string): void {
  if (!id) return
  void nextTick(() => document.querySelector<HTMLElement>(`[data-cite-edit="${id}"]`)?.focus())
}

function beginCitationEdit(citation: NoteCitation): void {
  if (citeFillingId.value || citeBatchRunning.value) return
  if (citeEditingId.value === citation.id) return
  if (citeDraftDirty.value) {
    citeError.value = '当前还有未保存的原文，先保存或取消'
    return
  }
  citeAdding.value = false
  citeDeletingId.value = ''
  citeEditingId.value = citation.id
  citeDraft.value = toSimplified(citation.originalText || '')
  citeError.value = ''
  citeNotice.value = ''
  focusCiteEditor()
}

function cancelCitationEdit(): void {
  const id = citeEditingId.value
  citeEditingId.value = ''
  citeDraft.value = ''
  citeError.value = ''
  focusCiteAction(id)
}

function beginCiteAdd(): void {
  if (citeFillingId.value || citeBatchRunning.value) return
  if (citeDraftDirty.value) {
    citeError.value = '当前还有未保存的原文，先保存或取消'
    return
  }
  citeEditingId.value = ''
  citeDraft.value = ''
  citeDeletingId.value = ''
  citeAdding.value = true
  citeError.value = ''
  citeNotice.value = ''
  citeForm.noteQuote = ''
  citeForm.workTitle = ''
  citeForm.url = ''
  citeForm.originalText = ''
  void nextTick(() => document.querySelector<HTMLTextAreaElement>('.rail-cite-add textarea')?.focus())
}

function cancelCiteAdd(): void {
  citeAdding.value = false
  citeError.value = ''
}

async function saveCiteAdd(): Promise<void> {
  const meta = note.value
  const body = detail.value?.body ?? ''
  const noteQuote = citeForm.noteQuote.trim()
  const workTitle = citeForm.workTitle.trim()
  if (!meta || !noteQuote || !workTitle) {
    citeError.value = '笔记原句和书名都要填'
    return
  }
  if (!body.split(/\s+/).join('').includes(noteQuote.split(/\s+/).join(''))) {
    citeError.value = '原句必须逐字来自这篇笔记；不要改写'
    return
  }
  try {
    const citation = await api.productionNoteCitationAdd({
      noteId: meta.id,
      noteQuote,
      workTitle,
      url: citeForm.url.trim(),
      originalText: citeForm.originalText.trim(),
      status: citeForm.originalText.trim() ? 'found' : 'candidate',
    })
    noteCitations.value.push(citation)
    citeAdding.value = false
    citeError.value = ''
  } catch (cause) {
    citeError.value = api.errorText(cause)
  }
}

async function saveCitationOriginal(citation: NoteCitation): Promise<void> {
  const text = citeDraft.value.trim()
  if (!text) {
    citeError.value = '原文不能为空'
    return
  }
  try {
    const updated = await api.productionNoteCitationSetOriginal(citation.id, text)
    const index = noteCitations.value.findIndex((item) => item.id === citation.id)
    if (index >= 0) noteCitations.value[index] = updated
    citeError.value = ''
    cancelCitationEdit()
  } catch (cause) {
    citeError.value = api.errorText(cause)
  }
}

async function fillCitationOriginal(citation: NoteCitation): Promise<void> {
  if (citeFillingId.value || citeBatchRunning.value) return
  citeFillingId.value = citation.id
  citeError.value = ''
  citeNotice.value = ''
  try {
    const report = await api.productionCiteFillOriginal(citation.id)
    const searchCost = report.searchUsage?.estimatedCost ?? 0
    const totalCost = report.usage.estimatedCost + searchCost
    const cost =
      totalCost > 0
        ? ` · ¥${totalCost.toFixed(4)}${searchCost > 0 ? `（检索 ¥${searchCost.toFixed(4)}）` : ''}`
        : ''
    if (!report.citation) {
      citeError.value = `${report.error || 'AI 没有补到原文'}${cost}`
      return
    }
    const updated = report.citation
    const index = noteCitations.value.findIndex((item) => item.id === citation.id)
    if (index >= 0) noteCitations.value[index] = updated
    const seconds = (report.durationMs / 1000).toFixed(1)
    const quality =
      report.sourceQuality === 'local'
        ? '本地库'
        : report.sourceQuality === 'primary'
          ? '原文库'
          : report.sourceQuality === 'secondary'
            ? '二手'
            : report.sourceQuality === 'catalog'
              ? '目录'
              : ''
    citeNotice.value = `AI 补原文 · ${quality ? `${quality} · ` : ''}${seconds}s${cost}`
  } catch (cause) {
    citeError.value = api.errorText(cause)
  } finally {
    citeFillingId.value = ''
  }
}

async function fillAllCandidates(): Promise<void> {
  if (citeBatchRunning.value || citeFillingId.value) return
  const noteId = note.value?.id
  const targets = citeBatchTargets.value
  if (!noteId || !targets.length) return
  const parsedBudget = Number(citeBatchBudget.value)
  const budget = Number.isFinite(parsedBudget) && parsedBudget > 0 ? parsedBudget : 0
  citeBatchRunning.value = true
  citeBatchStopping.value = false
  citeBatchDone.value = 0
  citeBatchTotal.value = targets.length
  citeBatchAttempted.value = 0
  citeBatchFailures.value = []
  citeError.value = ''
  citeNotice.value = ''
  let ok = 0
  let fail = 0
  let cost = 0
  let searchCost = 0
  let stopReason: 'user' | 'budget' | '' = ''
  for (const target of targets) {
    if (note.value?.id !== noteId) break
    if (citeBatchStopping.value) {
      stopReason = 'user'
      break
    }
    if (budget > 0 && cost + searchCost >= budget) {
      stopReason = 'budget'
      break
    }
    citeBatchAttempted.value += 1
    citeFillingId.value = target.id
    try {
      const report = await api.productionCiteFillOriginal(target.id)
      cost += report.usage.estimatedCost
      searchCost += report.searchUsage?.estimatedCost ?? 0
      if (report.citation) {
        const index = noteCitations.value.findIndex((item) => item.id === target.id)
        if (index >= 0) noteCitations.value[index] = report.citation
        ok += 1
      } else {
        fail += 1
        citeBatchFailures.value.push({
          quote: target.noteQuote,
          reason: shortReason(report.error || 'AI 没有补到原文'),
        })
      }
    } catch (cause) {
      fail += 1
      citeBatchFailures.value.push({ quote: target.noteQuote, reason: shortReason(api.errorText(cause)) })
    } finally {
      citeFillingId.value = ''
    }
    citeBatchDone.value += 1
  }
  citeBatchRunning.value = false
  citeBatchStopping.value = false
  if (note.value?.id !== noteId) return
  const attempted = citeBatchAttempted.value
  const remaining = targets.length - attempted
  const totalCost = cost + searchCost
  const costText =
    totalCost > 0
      ? ` · ¥${totalCost.toFixed(4)}${searchCost > 0 ? `（检索 ¥${searchCost.toFixed(4)}）` : ''}`
      : ''
  const stopText =
    remaining > 0 && stopReason === 'budget'
      ? `；${remaining} 条未开始（预算上限 ¥${formatBudget(budget)}）`
      : remaining > 0 && stopReason === 'user'
        ? `；${remaining} 条未开始`
        : ''
  if (ok === 0) {
    const prefix =
      stopReason === 'budget' ? 'AI 补齐已到预算上限' : stopReason === 'user' ? 'AI 补齐已停止' : 'AI 补齐失败'
    citeError.value = `${prefix}：0/${attempted} 成功，${fail} 条失败${stopText}`
  } else {
    const prefix =
      stopReason === 'budget' ? 'AI 补齐已到预算上限' : stopReason === 'user' ? 'AI 补齐已停止' : 'AI 补齐完成'
    citeNotice.value = `${prefix}：${ok}/${attempted} 成功${fail ? `，${fail} 条失败` : ''}${costText}${stopText}`
  }
}

function requestDeleteCitation(citation: NoteCitation): void {
  if (citeFillingId.value || citeBatchRunning.value) return
  if (citeDraftDirty.value) {
    citeError.value = '当前还有未保存的原文，先保存或取消'
    return
  }
  citeEditingId.value = ''
  citeDraft.value = ''
  citeAdding.value = false
  citeDeletingId.value = citation.id
  citeError.value = ''
  citeNotice.value = ''
}

function cancelDeleteCitation(): void {
  const id = citeDeletingId.value
  citeDeletingId.value = ''
  citeError.value = ''
  void nextTick(() => document.querySelector<HTMLElement>(`[data-cite-delete="${id}"]`)?.focus())
}

async function deleteCitation(citation: NoteCitation): Promise<void> {
  try {
    await api.productionNoteCitationDelete(citation.id)
    noteCitations.value = noteCitations.value.filter((item) => item.id !== citation.id)
    if (citeEditingId.value === citation.id) cancelCitationEdit()
    citeDeletingId.value = ''
    citeError.value = ''
  } catch (cause) {
    citeDeletingId.value = ''
    citeError.value = api.errorText(cause)
  }
}

function stopTracePoll(): void {
  if (tracePollTimer) window.clearInterval(tracePollTimer)
  tracePollTimer = 0
}

async function refreshTraceJob(): Promise<void> {
  const id = traceTaskId.value
  if (!id) return
  try {
    const detail = await api.productionGet(id)
    if (!detail) return
    traceJob.value = detail.job
    if (!['success', 'error', 'cancelled', 'interrupted'].includes(detail.job.status)) return
    stopTracePoll()
    if (detail.job.status === 'success') {
      const count = detail.job.result?.trace.length ?? 0
      traceNotice.value = count > 0
        ? `溯源完成，已核对 ${count} 条主张；事实已更新`
        : '溯源完成，没有提取到可外部核查的主张'
      if (note.value?.id) await loadFacts(note.value.id)
    } else if (detail.job.status === 'error') {
      traceError.value = detail.job.error || '溯源失败'
    }
  } catch (cause) {
    traceError.value = api.errorText(cause)
    stopTracePoll()
  }
}

function startTracePoll(): void {
  stopTracePoll()
  if (!traceTaskId.value) return
  tracePollTimer = window.setInterval(() => void refreshTraceJob(), 1500)
}

async function restoreActiveTrace(noteId: string): Promise<void> {
  try {
    const jobs = await api.productionList()
    const job = jobs.find((item) =>
      item.templateId === 'note-trace'
      && item.noteId === noteId
      && ['queued', 'running'].includes(item.status),
    )
    if (!job) return
    traceTaskId.value = job.id
    traceJob.value = job
    startTracePoll()
  } catch {
    /* facts still load even when the task list cannot be read */
  }
}

async function startNoteTrace(): Promise<void> {
  const meta = note.value
  const body = detail.value?.body ?? ''
  if (!meta || !body.trim() || traceStarting.value) return
  traceStarting.value = true
  traceError.value = ''
  traceNotice.value = ''
  try {
    const job = await api.productionTraceNote({
      noteId: meta.id,
      notePath: meta.relPath,
      title: meta.title,
      body,
      traceClaims: 10,
      traceMax: 5,
    })
    traceTaskId.value = job.id
    traceJob.value = job
    traceNotice.value = '溯源任务已开始；完成后事实会自动出现'
    startTracePoll()
  } catch (cause) {
    traceError.value = api.errorText(cause)
  } finally {
    traceStarting.value = false
  }
}

async function cancelTrace(): Promise<void> {
  if (!traceTaskId.value) return
  try {
    await api.productionCancel(traceTaskId.value)
  } catch (cause) {
    traceError.value = api.errorText(cause)
  }
}

async function openTraceTask(): Promise<void> {
  if (!traceTaskId.value) return
  await loadProduction()
  productionUi.taskId = traceTaskId.value
  productionUi.view = 'tasks'
  void router.push('/studio')
}

function normalizeFactText(value: string): string {
  return value
    .toLowerCase()
    .replace(/\s+/g, '')
    .replace(/[，。；：、,.!?！？；:()（）"'“”‘’[\]【】]/g, '')
}

function openFactDetail(id: string): void {
  if (!id) return
  const noteId = note.value?.id
  void router.push({
    path: `/facts/${id}`,
    query: noteId ? { from: 'note', noteId } : {},
  })
}

async function restoreFactFocus(id: string): Promise<void> {
  if (!id) return
  railTab.value = 'facts'
  factFilter.value = 'all'
  await nextTick()
  const row = document.querySelector<HTMLElement>(`[data-fact="${id}"]`)
  if (!row) return
  row.scrollIntoView({ behavior: 'smooth', block: 'center' })
  row.classList.add('is-flash')
  window.setTimeout(() => row.classList.remove('is-flash'), 1600)
}

function locateFact(fact: Fact): void {
  factLocateError.value = ''
  const blocks = parsed.value?.allBlocks ?? []
  const needles = [...fact.mentions.map((mention) => mention.quote), fact.text]
    .map(normalizeFactText)
    .filter((value) => value.length >= 4)
  let target: Block | undefined
  for (const needle of needles) {
    target = blocks.find((block) => normalizeFactText(block.text).includes(needle))
    if (!target) target = blocks.find((block) => needle.includes(normalizeFactText(block.text)) && normalizeFactText(block.text).length >= 8)
    if (target) break
  }
  if (!target) {
    factLocateError.value = '没有在正文里定位到这条事实的原句；它可能来自旧版溯源文本。'
    return
  }
  const element = document.querySelector<HTMLElement>(`[data-block="${target.id}"]`)
  if (!element) {
    factLocateError.value = '这块正文当前没有渲染出来。'
    return
  }
  element.classList.add('is-flash')
  element.scrollIntoView({ behavior: 'smooth', block: 'center' })
  window.setTimeout(() => element.classList.remove('is-flash'), 1400)
}

function persistRail(): void {
  window.localStorage.setItem('yebian.rail.width.v4', String(railPreferredWidth.value))
}

function applyRailWidth(value: number): void {
  railPreferredWidth.value = Math.max(RAIL_MIN, Math.min(railMaxWidth(), Math.round(value)))
}

function toggleRail(): void {
  void setRailCollapsed(!(railAnimTarget ?? railCollapsed.value), true)
  persistRail()
}

function stopRailMotion(commitTarget = false): void {
  railAnimToken += 1
  if (commitTarget && railAnimTarget !== null && railCollapsed.value !== railAnimTarget) {
    railCollapsed.value = railAnimTarget
  }
  railAnimTarget = null
  window.clearTimeout(railAnimTimer)
  railAnimTimer = undefined
  railAnimating.value = false
}

function setRailCollapsed(collapsed: boolean, animate: boolean): Promise<void> {
  if (!animate) {
    if (railCollapsed.value !== collapsed) {
      stopRailMotion()
      railCollapsed.value = collapsed
    }
    return nextTick()
  }
  if (railAnimTarget === null && railCollapsed.value === collapsed) return nextTick()
  railAnimTarget = collapsed
  if (!railAnimating.value) {
    railAnimating.value = true
    const token = ++railAnimToken
    const applied = new Promise<void>((resolve) => {
      void nextTick(() => {
        if (token === railAnimToken && railAnimTarget !== null && railCollapsed.value !== railAnimTarget) {
          // Commit the transition property before the track changes so the
          // first toggled frame animates instead of snapping.
          void document.documentElement.offsetWidth
          railCollapsed.value = railAnimTarget
        }
        void nextTick(resolve)
      })
    })
    window.clearTimeout(railAnimTimer)
    railAnimTimer = window.setTimeout(() => {
      railAnimating.value = false
      railAnimTarget = null
      railAnimTimer = undefined
    }, 320)
    return applied
  }
  if (railCollapsed.value !== collapsed) railCollapsed.value = collapsed
  window.clearTimeout(railAnimTimer)
  railAnimTimer = window.setTimeout(() => {
    railAnimating.value = false
    railAnimTarget = null
    railAnimTimer = undefined
  }, 320)
  return nextTick()
}

function selectRailTab(tab: RailTab): void {
  const ready = setRailCollapsed(false, railCollapsed.value)
  persistRail()
  railTab.value = tab
  void ready.then(() => {
    if (tab === 'toc') updateTocActive()
  })
}

function onRailTabsKeydown(event: KeyboardEvent): void {
  if (!['ArrowLeft', 'ArrowRight', 'Home', 'End'].includes(event.key)) return
  const tabs = [...(event.currentTarget as HTMLElement).querySelectorAll<HTMLButtonElement>('[role="tab"]')]
  if (!tabs.length) return
  const current = tabs.indexOf(document.activeElement as HTMLButtonElement)
  const next = event.key === 'Home'
    ? 0
    : event.key === 'End'
      ? tabs.length - 1
      : (current + (event.key === 'ArrowRight' ? 1 : -1) + tabs.length) % tabs.length
  event.preventDefault()
  tabs[next]?.focus()
  tabs[next]?.click()
}

function resetRailWidth(): void {
  stopRailMotion(true)
  applyRailWidth(400)
  persistRail()
}

function startRailResize(event: PointerEvent): void {
  event.preventDefault()
  if (railCollapsed.value) return
  stopRailMotion(true)
  railResizing.value = true
  railStartX = event.clientX
  railStartWidth = railWidth.value
  document.body.classList.add('is-resizing-panel')
  window.addEventListener('pointermove', onRailMove)
  window.addEventListener('pointerup', onRailUp, { once: true })
  window.addEventListener('pointercancel', onRailUp, { once: true })
}

function onRailMove(event: PointerEvent): void {
  if (!railResizing.value) return
  applyRailWidth(railStartWidth + railStartX - event.clientX)
}

function onRailUp(): void {
  if (!railResizing.value) return
  railResizing.value = false
  document.body.classList.remove('is-resizing-panel')
  window.removeEventListener('pointermove', onRailMove)
  window.removeEventListener('pointercancel', onRailUp)
  persistRail()
}

function nudgeRail(event: KeyboardEvent, direction: number): void {
  if (railCollapsed.value) return
  stopRailMotion(true)
  const step = event.shiftKey ? 32 : 8
  applyRailWidth(railWidth.value + direction * step)
  persistRail()
}

async function load(id: string): Promise<void> {
  if (!id) return
  const seq = ++loadSeq
  if (pendingSegments.value.length || editingAnnotationId.value) {
    await finishAnnotationComposer()
    if (seq !== loadSeq) return
  }
  selectionCaptureSeq += 1
  closeFloatingNow()
  activeAnnotationId.value = ''
  videoOpen.value = false
  videoPortrait.value = false
  showLayoutView.value = false
  noteLayout.value = null
  layoutFrameDoc.value = ''
  layoutViewBeforeVersion.value = false
  loading.value = true
  error.value = ''
  resetPending()
  clearAnnotationEdit()
  closeViewer({ guard: false })
  clearLocatedAnnotation()
  toolMenuOpen.value = false
  stopTracePoll()
  traceTaskId.value = ''
  traceJob.value = null
  traceStarting.value = false
  traceError.value = ''
  traceNotice.value = ''
  relocateNotice.value = ''
  relocateError.value = ''
  try {
    const data = await api.getNote(id)
    if (seq !== loadSeq) return
    if (!data) {
      noteVersions.value = []
      duplicateNotes.value = []
      selectedVersionId.value = CURRENT_VERSION_ID
      versionPreview.value = null
      versionSelectSeq += 1
      error.value = '没有找到这篇笔记。'
      detail.value = null
      parsed.value = null
      htmlFrameDoc.value = ''
      htmlFrameReady.value = false
      noteLayout.value = null
      layoutFrameDoc.value = ''
      layoutViewBeforeVersion.value = false
      annotations.value = []
      facts.value = []
      noteCitations.value = []
      return
    }
    const layoutPromise = !isHtmlNote(data.meta) && data.artifact?.layout
      ? api.getNoteLayout(data.artifact.noteId?.trim() || id).catch(() => null)
      : Promise.resolve(null)
    // Load versions before swapping the note. The reading pane must not render
    // an intermediate "current row only" state, or the file block below bounces.
    const versionState = await readVersions(
      data.artifact?.noteId?.trim() || '',
      Boolean(data.artifact),
      id,
      data.meta.relPath,
    )
    if (seq !== loadSeq) return
    noteVersions.value = versionState.list
    duplicateNotes.value = versionState.duplicates
    versionsError.value = versionState.error
    selectedVersionId.value = CURRENT_VERSION_ID
    versionPreview.value = null
    versionSelectSeq += 1
    versionNoteDraft.value = ''
    versionNoteSaving.value = false
    versionNoteSaved.value = false
    consolidateMessage.value = ''
    consolidateError.value = ''
    if (isHtmlNote(data.meta)) {
      const nextDoc = buildHtmlFrameDoc(data.body)
      if (nextDoc) {
        if (htmlNote.value && htmlFrameReady.value) {
          // Reuse the mounted iframe: the browser keeps the old document
          // painted until the incoming srcdoc is ready.
          if (htmlFrameDoc.value !== nextDoc) {
            htmlFrameDoc.value = nextDoc
            htmlFrameReady.value = false
          }
        } else {
          // Preload at the real reading size behind the current view; a
          // display:none iframe would measure 0px and break note scripts.
          await preloadHtmlFrame(nextDoc)
          if (seq !== loadSeq) return
        }
      } else {
        htmlFrameDoc.value = ''
        htmlFrameReady.value = false
      }
    } else {
      htmlFrameDoc.value = ''
      htmlFrameReady.value = false
    }
    const nextLayout = await layoutPromise
    if (seq !== loadSeq) return
    const nextLayoutDoc = nextLayout?.html ? buildLayoutNoteDoc(nextLayout.html) : ''
    noteLayout.value = nextLayoutDoc ? nextLayout : null
    layoutFrameDoc.value = nextLayoutDoc
    layoutViewBeforeVersion.value = false
    // Markdown is the default note surface. A layout attachment stays
    // available through the explicit toggle, but never replaces the body on load.
    showLayoutView.value = false
    detail.value = data
    parsed.value = parseNote(data.body, resolveWiki)
    factLocateError.value = ''
    void restoreActiveTrace(id)
    await Promise.all([loadAnnotations(id), loadFacts(id), loadCitations(id)])
    if (seq !== loadSeq) return
    if (annotations.value.length && railTab.value !== 'chat') {
      railTab.value = 'notes'
    } else if (!annotations.value.length && railTab.value === 'notes') {
      // A pristine note should not open onto an empty annotation tray.
      railTab.value = tocItems.value.length ? 'toc' : 'info'
    }
    await nextTick()
    if (seq !== loadSeq) return
    const restoreTop = pendingExpandScroll && pendingExpandScroll.id === id ? pendingExpandScroll.top : 0
    pendingExpandScroll = null
    docScroll.value?.scrollTo({ top: restoreTop })
    const cite = typeof route.query.cite === 'string' ? route.query.cite : ''
    if (cite) await nextTick(() => scrollToQuote(cite))
    const factFocus = String(route.query.fact ?? '')
    if (factFocus) await restoreFactFocus(factFocus)
    if (!readyReported) {
      readyReported = true
      void api.appReady().catch(() => {})
    }
  } catch (cause) {
    if (seq === loadSeq) error.value = api.errorText(cause)
  } finally {
    if (seq === loadSeq) loading.value = false
  }
}

async function readVersions(
  stableId: string,
  hasArtifact: boolean,
  fallbackId: string,
  notePath: string,
): Promise<LoadedVersions> {
  const targetId = stableId || fallbackId
  if (!hasArtifact) {
    return {
      list: [],
      duplicates: await api.productionDuplicateNotes(targetId, notePath).catch(() => []),
      error: '',
    }
  }
  const duplicatesPromise = api.productionDuplicateNotes(targetId, notePath).catch(() => [])
  try {
    const [list, duplicates] = await Promise.all([
      api.productionVersions(targetId),
      duplicatesPromise,
    ])
    return { list, duplicates, error: '' }
  } catch (cause) {
    const message = api.errorText(cause)
    // A note can have a sidecar/front-matter artifact without a registry
    // revision. That means "no history", not a broken version list.
    const missing = message.includes('没有找到这篇笔记的生成记录')
    return {
      list: [],
      duplicates: await duplicatesPromise,
      error: missing ? '' : message,
    }
  }
}

async function openVersion(version: ProductionVersion): Promise<void> {
  const id = note.value?.id
  const targetId = productionNoteId.value
  if (!id || !targetId) return
  const seq = ++versionSelectSeq
  if (selectedVersionId.value === CURRENT_VERSION_ID) {
    layoutViewBeforeVersion.value = showLayoutView.value
  }
  showLayoutView.value = false
  selectedVersionId.value = version.id
  versionNoteDraft.value = version.note ?? ''
  versionNoteSaved.value = false
  versionBodyLoading.value = true
  versionsError.value = ''
  try {
    const body = stripLeadingH1(stripFrontMatter(await api.productionVersionContent(targetId, version.id)))
    if (seq !== versionSelectSeq) return
    if (note.value?.id !== id) return
    versionPreview.value = { version, body, parsed: parseNote(body, resolveWiki) }
    if (htmlNote.value) {
      const nextDoc = buildHtmlFrameDoc(body)
      if (htmlFrameDoc.value !== nextDoc) {
        htmlFrameDoc.value = nextDoc
        htmlFrameReady.value = false
      }
    }
    await nextTick()
    docScroll.value?.scrollTo({ top: 0 })
    paintHighlights()
  } catch (cause) {
    if (seq === versionSelectSeq) versionsError.value = api.errorText(cause)
  } finally {
    if (seq === versionSelectSeq) versionBodyLoading.value = false
  }
}

function closeVersionPreview(): void {
  const hadPreview =
    Boolean(versionPreview.value) ||
    versionBodyLoading.value ||
    selectedVersionId.value !== CURRENT_VERSION_ID
  versionSelectSeq += 1
  selectedVersionId.value = CURRENT_VERSION_ID
  versionBodyLoading.value = false
  versionPreview.value = null
  if (htmlNote.value && detail.value) {
    const nextDoc = buildHtmlFrameDoc(detail.value.body)
    if (htmlFrameDoc.value !== nextDoc) {
      htmlFrameDoc.value = nextDoc
      htmlFrameReady.value = false
    }
  }
  const restoreLayout =
    !htmlNote.value && layoutViewBeforeVersion.value && Boolean(layoutFrameDoc.value)
  layoutViewBeforeVersion.value = false
  if (restoreLayout) showLayoutView.value = true
  if (!hadPreview) return
  void nextTick(() => {
    docScroll.value?.scrollTo({ top: 0 })
    paintHighlights()
  })
}

function selectRailVersion(version: RailVersion): void {
  if (version.live) {
    closeVersionPreview()
    return
  }
  void openVersion(version)
}

async function restorePreviewVersion(): Promise<void> {
  const version = versionPreview.value?.version
  const id = note.value?.id
  const targetId = productionNoteId.value
  if (!version || !id || !targetId) return
  const ok = await confirmAction({
    title: `恢复「${version.label}」？`,
    detail: '当前正文会先备份为手改备份，标注可能失效。',
    confirmLabel: '恢复版本',
  })
  if (!ok) return
  versionsError.value = ''
  try {
    await api.productionRestoreVersion(targetId, version.id)
    await load(id)
  } catch (cause) {
    versionsError.value = api.errorText(cause)
  }
}

async function saveVersionNote(): Promise<void> {
  const version = selectedVersion.value
  const id = note.value?.id
  const targetId = productionNoteId.value
  if (!version || version.live || !id || !targetId) return
  const next = versionNoteDraft.value.trim()
  if (next === (version.note ?? '')) return
  versionNoteSaving.value = true
  versionsError.value = ''
  try {
    await api.productionVersionAnnotate(targetId, version.id, next)
    version.note = next
    versionNoteSaved.value = true
    window.setTimeout(() => { versionNoteSaved.value = false }, 1800)
  } catch (cause) {
    versionsError.value = api.errorText(cause)
  } finally {
    versionNoteSaving.value = false
  }
}

async function consolidateDuplicateNotes(): Promise<void> {
  const id = note.value?.id
  const targetId = productionNoteId.value
  if (!id || !targetId || !duplicateNotes.value.length || consolidatingVersions.value) return
  const ok = await confirmAction({
    title: `收敛 ${duplicateNotes.value.length} 篇同源旧稿？`,
    detail: '旧稿会先存成版本，再移入回收站。',
    confirmLabel: '收敛旧稿',
    tone: 'danger',
  })
  if (!ok) return
  consolidatingVersions.value = true
  consolidateMessage.value = ''
  consolidateError.value = ''
  try {
    const report = await api.productionConsolidateVersions(targetId, note.value?.relPath ?? '')
    if (note.value?.id !== id) return
    await load(id)
    consolidateMessage.value = report.merged
      ? `已收敛 ${report.merged} 篇旧稿，可在上方版本列表里核对或恢复。${report.skipped.length ? ` ${report.skipped.length} 篇未处理。` : ''}`
      : report.skipped.length
        ? `没有自动收敛：${report.skipped[0]}`
        : '没有发现需要收敛的旧稿。'
  } catch (cause) {
    consolidateError.value = api.errorText(cause)
  } finally {
    consolidatingVersions.value = false
  }
}

watch(
  validAnnotations,
  () => {
    void nextTick(() => {
      paintHighlights()
    })
  },
  { deep: true },
)

watch(
  railTab,
  () => {
    if (railTab.value !== 'notes') closeViewer({ guard: false })
    if (railTab.value === 'notes' && railAnnoScroll.value) railAnnoScroll.value.scrollTop = 0
  },
  { flush: 'post' },
)

watch(
  biliVideo,
  (video) => {
    if (!video && videoOpen.value) closeSourceVideo()
  },
)

watch(
  () => route.query.cite,
  (value) => {
    if (typeof value === 'string' && value) {
      if (showLayoutView.value) showLayoutView.value = false
      void nextTick(() => scrollToQuote(value))
    }
  },
)

watch(
  () => route.params.id,
  (id) => {
    resetQuickReset()
    if (id) {
      const nextId = String(id)
      expandSeed.value = null
      if (pendingExpandScroll && pendingExpandScroll.id !== nextId) pendingExpandScroll = null
      if (nextId !== railNoteId) {
        if (keepRailOnNextNote) keepRailOnNextNote = false
        else {
          stopRailMotion()
          railCollapsed.value = true
        }
      }
      railNoteId = nextId
      void load(nextId)
    }
  },
  { immediate: true },
)

watch(
  () => [note.value?.id ?? '', quickResetDefaultEngine.value] as const,
  ([noteId, engine], previous) => {
    const noteChanged = previous?.[0] !== noteId
    if (noteChanged) quickResetEngineTouched = false
    if (noteChanged || !quickResetEngineTouched) quickResetEngine.value = engine
  },
  { immediate: true },
)

watch(
  () => [note.value?.id ?? '', quickResetDefaultVisualSkill.value] as const,
  ([noteId, preferred], previous) => {
    const noteChanged = previous?.[0] !== noteId
    if (noteChanged) quickResetVisualSkillTouched = false
    if (!noteId) return
    if (!quickResetVisualSkillsLoaded) {
      void loadQuickResetVisualSkills()
      return
    }
    if ((noteChanged || previous?.[1] !== preferred) && !quickResetVisualSkillTouched) {
      quickResetVisualSkill.value = quickResetVisualSkills.value.some((item) => item.id === preferred && item.ready) ? preferred : ''
    }
  },
  { immediate: true },
)

watch(noteActiveJob, (job) => {
  if (job) {
    observedNoteJobId = job.id
    return
  }
  const finishedId = observedNoteJobId
  if (!finishedId) return
  observedNoteJobId = ''
  const finished = production.jobs.find((item) => item.id === finishedId)
  const noteId = note.value?.id
  if (!finished || !noteId || !jobTargetsNote(finished)) return
  if (finished.status === 'success') {
    quickResetError.value = ''
    noteJobOutcome.value = 'success'
    window.clearTimeout(noteJobOutcomeTimer)
    noteJobOutcomeTimer = window.setTimeout(() => {
      if (noteJobOutcome.value === 'success') noteJobOutcome.value = ''
    }, 4000)
    const tab = railTab.value
    const scrollTop = docScroll.value?.scrollTop ?? 0
    void load(noteId).then(() => {
      if (note.value?.id !== noteId) return
      railTab.value = tab
      void nextTick(() => docScroll.value?.scrollTo({ top: scrollTop }))
      void refreshNotes()
    })
  } else if (finished.status === 'error') {
    noteJobOutcome.value = 'error'
    quickResetError.value = finished.error || '重制失败，详情见「制作记录」。'
  }
})

function setPendingColor(value: string): void {
  const next = normalizeAnnotationColor(value)
  if (pendingColor.value === next) return
  pendingColor.value = next
  syncPendingMarkColor(next)
  scheduleAnnotationSave(120)
}

function setPendingStyle(value: AnnotationStyle): void {
  const next = normalizeAnnotationStyle(value)
  if (pendingStyle.value === next) return
  pendingStyle.value = next
  syncPendingMarkStyle(next)
  scheduleAnnotationSave(120)
}

function setPendingBody(value: string): void {
  pendingBody.value = value
  scheduleAnnotationSave()
}

function setEditingBody(value: string): void {
  editingBody.value = value
  scheduleAnnotationSave()
}

function setEditingColor(value: string): void {
  const next = normalizeAnnotationColor(value)
  if (editingColor.value === next) return
  editingColor.value = next
  if (editingAnnotationId.value) syncAnnotationMarkColor(editingAnnotationId.value, next)
  scheduleAnnotationSave(120)
}

function setEditingStyle(value: AnnotationStyle): void {
  const next = normalizeAnnotationStyle(value)
  if (editingStyle.value === next) return
  editingStyle.value = next
  if (editingAnnotationId.value) syncAnnotationMarkStyle(editingAnnotationId.value, next)
  scheduleAnnotationSave(120)
}

function hasAnnotationChanges(): boolean {
  if (editingAnnotationId.value) return true
  if (!pendingSegments.value.length) return false
  return Boolean(
    pendingForceSave.value
    || pendingSavedId.value
    || pendingBody.value.trim()
  )
}

function scheduleAnnotationSave(delay = 550): void {
  window.clearTimeout(annotationSaveTimer)
  annotationSaveTimer = 0
  if (!pendingSegments.value.length && !editingAnnotationId.value) return
  annotationSaveState.value = 'idle'
  if (!hasAnnotationChanges()) return
  annotationSaveTimer = window.setTimeout(() => {
    annotationSaveTimer = 0
    void flushAnnotationSave()
  }, delay)
}

function flushAnnotationSave(): Promise<boolean> {
  window.clearTimeout(annotationSaveTimer)
  annotationSaveTimer = 0
  annotationSaveQueue = annotationSaveQueue.then(
    () => runAnnotationSave(),
    () => runAnnotationSave(),
  )
  return annotationSaveQueue
}

async function runAnnotationSave(): Promise<boolean> {
  if (editingAnnotationId.value) {
    const id = editingAnnotationId.value
    if (!note.value) return false
    const body = editingBody.value.trim()
    const color = editingColor.value
    const style = editingStyle.value
    annotationSaveState.value = 'saving'
    try {
      const updated = await api.updateAnnotation(id, body, color, style)
      const index = annotations.value.findIndex((item) => item.id === id)
      if (index >= 0) annotations.value[index] = updated
      const clean = editingBody.value.trim() === body && editingColor.value === color && editingStyle.value === style
      annotationSaveState.value = clean ? 'saved' : 'idle'
      if (!clean) scheduleAnnotationSave()
      return true
    } catch (cause) {
      if (editingColor.value === color) {
        const persistedColor = annotations.value.find((item) => item.id === id)?.color || 'gold'
        editingColor.value = persistedColor
        syncAnnotationMarkColor(id, persistedColor)
      }
      if (editingStyle.value === style) {
        const persistedStyle = normalizeAnnotationStyle(annotations.value.find((item) => item.id === id)?.style)
        editingStyle.value = persistedStyle
        syncAnnotationMarkStyle(id, persistedStyle)
      }
      annotationSaveState.value = 'error'
      error.value = api.errorText(cause)
      return false
    }
  }
  if (!pendingSegments.value.length) return true
  if (
    !pendingSavedId.value
    && !pendingForceSave.value
    && !pendingBody.value.trim()
    && pendingColor.value === 'gold'
    && pendingStyle.value === 'underline'
  ) return true
  if (!note.value) return false
  const body = pendingBody.value.trim()
  const color = pendingColor.value
  const style = pendingStyle.value
  const segments = pendingSegments.value
  annotationSaveState.value = 'saving'
  try {
    if (pendingSavedId.value) {
      await api.updateAnnotation(pendingSavedId.value, body, color, style)
    } else {
      const created = await api.addAnnotation({
        noteId: note.value.id,
        blockId: pendingBlockId.value,
        quote: pendingQuote.value,
        body,
        kind: '',
        segments,
        color,
        style,
      })
      pendingSavedId.value = created.id
      await refreshNotes()
    }
    const clean = pendingBody.value.trim() === body && pendingColor.value === color && pendingStyle.value === style
    annotationSaveState.value = clean ? 'saved' : 'idle'
    if (!clean) scheduleAnnotationSave()
    return true
  } catch (cause) {
    annotationSaveState.value = 'error'
    error.value = api.errorText(cause)
    return false
  }
}

let finishingAnnotation: Promise<boolean> | null = null

function finishAnnotationComposer(): Promise<boolean> {
  if (finishingAnnotation) return finishingAnnotation
  const pending = (async (): Promise<boolean> => {
    if (editingAnnotationId.value) {
      const ok = await flushAnnotationSave()
      if (!ok) return false
      clearAnnotationEdit()
      if (floatingAnno.value) {
        closeFloatingNow()
        armClickThroughGuard()
      }
      paintHighlights()
      return true
    }
    if (pendingSegments.value.length) {
      const changed = hasAnnotationChanges()
      if (changed) {
        const ok = await flushAnnotationSave()
        if (!ok) return false
      }
      const noteId = note.value?.id
      // Fetch the persisted list while the preview marks are still on screen;
      // only then swap preview -> saved in one synchronous repaint. Clearing
      // the preview before awaiting the IPC was a visible one-frame blink.
      if (changed && noteId) await loadAnnotations(noteId)
      resetPending(false)
      removePendingAnnotationMarks()
      paintHighlights()
      if (changed) await refreshNotes()
      if (floatingAnno.value) {
        closeFloatingNow()
        armClickThroughGuard()
      }
      return true
    }
    closeFloatingNow()
    return true
  })()
  finishingAnnotation = pending
  void pending.then(
    () => {
      if (finishingAnnotation === pending) finishingAnnotation = null
    },
    () => {
      if (finishingAnnotation === pending) finishingAnnotation = null
    },
  )
  return pending
}

async function deletePendingAnnotation(): Promise<void> {
  const id = pendingSavedId.value
  if (!id || !note.value) return
  window.clearTimeout(annotationSaveTimer)
  annotationSaveTimer = 0
  await annotationSaveQueue
  try {
    await api.deleteAnnotation(id)
    pendingSavedId.value = ''
    resetPending()
    await loadAnnotations(note.value.id)
    await refreshNotes()
    if (floatingAnno.value) closeFloatingNow()
  } catch (cause) {
    error.value = api.errorText(cause)
  }
}

function deleteComposerAnnotation(): void {
  if (editingAnnotationId.value) void deleteEditingAnnotation()
  else void deletePendingAnnotation()
}

function resetPending(repaint = true, preserveSelection = false): void {
  window.clearTimeout(annotationSaveTimer)
  annotationSaveTimer = 0
  annotationSaveState.value = 'idle'
  pendingSavedId.value = ''
  pendingForceSave.value = false
  if (!preserveSelection) window.getSelection()?.removeAllRanges()
  pendingSegments.value = []
  pendingQuote.value = ''
  pendingBlockId.value = ''
  pendingBody.value = ''
  pendingColor.value = 'gold'
  pendingStyle.value = 'underline'
  if (repaint) paintHighlights()
}

function clearAnnotationEdit(): void {
  window.clearTimeout(annotationSaveTimer)
  annotationSaveTimer = 0
  annotationSaveState.value = 'idle'
  editingAnnotationId.value = ''
  editingQuote.value = ''
  editingBody.value = ''
  editingColor.value = 'gold'
  editingStyle.value = 'underline'
}

function beginEditAnnotation(annotation: Annotation, floating = false): void {
  const needsRepaint = pendingSegments.value.length > 0
  resetPending(false)
  activeAnnotationId.value = annotation.id
  editingAnnotationId.value = annotation.id
  editingQuote.value = annotation.quote
  editingBody.value = annotation.body
  editingColor.value = normalizeAnnotationColor(annotation.color)
  editingStyle.value = normalizeAnnotationStyle(annotation.style)
  closeViewer({ guard: false })
  const inline = !floating && viewportWidth.value > 760
  let railReady: Promise<void> | undefined
  if (!inline) {
    floatingAnno.value = true
    floatingAnnoId.value = annotation.id
    floatingStage.value = 'composer'
    const mark = document.querySelector(`.anno-hl[data-anno="${CSS.escape(annotation.id)}"]`)
    paintFloatingAnchor(mark)
  } else {
    railTab.value = 'notes'
    railReady = revealRailForAnnotation()
  }
  if (needsRepaint) paintHighlights()
  else syncAnnotationMarkStates()
  void (railReady ?? nextTick()).then(() => {
    if (inline) ensureRailCardVisible(annotation.id)
    const selector = inline ? '.rail-anno-editor .rail-anno-input' : '.anno-floating .anno-input'
    document.querySelector<HTMLTextAreaElement>(selector)?.focus({ preventScroll: true })
  })
}

async function deleteEditingAnnotation(): Promise<void> {
  const id = editingAnnotationId.value
  if (!id) return
  await removeAnnotation(id)
}

function blockEl(blockId: string): HTMLElement | null {
  return document.querySelector<HTMLElement>(`[data-block="${CSS.escape(blockId)}"]`)
}

function offsetInBlock(block: HTMLElement, container: Node, offset: number): number {
  let total = 0
  const walker = document.createTreeWalker(block, NodeFilter.SHOW_TEXT)
  let node: Node | null
  while ((node = walker.nextNode())) {
    if (node === container) return total + offset
    if (node.contains(container)) return total
    total += (node.textContent ?? '').length
  }
  return total
}

function segmentsFromRange(range: Range): AnnotationSegment[] {
  const out: AnnotationSegment[] = []
  for (const block of document.querySelectorAll<HTMLElement>('.doc [data-block]')) {
    if (!range.intersectsNode(block)) continue
    const text = block.textContent ?? ''
    const inside = document.createRange()
    inside.selectNodeContents(block)
    const start = range.compareBoundaryPoints(Range.START_TO_START, inside) <= 0
      ? 0
      : offsetInBlock(block, range.startContainer, range.startOffset)
    const end = range.compareBoundaryPoints(Range.END_TO_END, inside) >= 0
      ? text.length
      : offsetInBlock(block, range.endContainer, range.endOffset)
    if (end > start) out.push({ blockId: block.dataset.block ?? '', start, end })
  }
  return out
}

function textPointAtOffset(block: HTMLElement, offset: number): { node: Text; offset: number } | null {
  const walker = document.createTreeWalker(block, NodeFilter.SHOW_TEXT)
  let cursor = 0
  let node: Node | null
  while ((node = walker.nextNode())) {
    const text = node as Text
    const length = text.data.length
    if (offset <= cursor + length) return { node: text, offset: Math.max(0, offset - cursor) }
    cursor += length
  }
  return null
}

function restoreSelectionSegments(segments: AnnotationSegment[]): Range | null {
  const first = segments[0]
  const last = segments[segments.length - 1]
  if (!first || !last) return null
  const startBlock = blockEl(first.blockId)
  const endBlock = blockEl(last.blockId)
  if (!startBlock || !endBlock) return null
  const start = textPointAtOffset(startBlock, first.start)
  const end = textPointAtOffset(endBlock, last.end)
  if (!start || !end) return null
  const range = document.createRange()
  try {
    range.setStart(start.node, start.offset)
    range.setEnd(end.node, end.offset)
  } catch {
    return null
  }
  const selection = window.getSelection()
  if (!selection) return null
  selection.removeAllRanges()
  selection.addRange(range)
  return range
}

async function captureSelection(): Promise<void> {
  if (versionPreview.value) return
  const selection = window.getSelection()
  if (!selection || selection.isCollapsed || !selection.rangeCount) return
  const range = selection.getRangeAt(0).cloneRange()
  const doc = docScroll.value
  if (!doc?.contains(range.commonAncestorContainer)) return
  const startNode = range.startContainer.nodeType === Node.TEXT_NODE ? range.startContainer.parentElement : range.startContainer as HTMLElement
  const endNode = range.endContainer.nodeType === Node.TEXT_NODE ? range.endContainer.parentElement : range.endContainer as HTMLElement
  if (!startNode?.closest('[data-block]') || !endNode?.closest('[data-block]')) return
  const segments = segmentsFromRange(range)
  const quote = range.toString().replace(/\s+/g, ' ').trim()
  if (!segments.length || quote.length < 1) return
  const captureSeq = ++selectionCaptureSeq
  if (editingAnnotationId.value || pendingSegments.value.length) {
    // Save and close the previous composer first. Repainting highlights can
    // replace text nodes, so put the freshly drawn selection back afterwards.
    const finished = await finishAnnotationComposer()
    if (!finished || captureSeq !== selectionCaptureSeq) return
    await nextTick()
    await nextTick()
    if (captureSeq !== selectionCaptureSeq) return
  }
  if (captureSeq !== selectionCaptureSeq) return
  const restored = editingAnnotationId.value || pendingSegments.value.length
    ? null
    : restoreSelectionSegments(segments)
  if (editingAnnotationId.value || pendingSegments.value.length) {
    // A previous composer reopened while the save was in flight; do not mix
    // the new selection with its draft.
    return
  }
  const activeSelection = window.getSelection()
  const activeRange = restored ?? (activeSelection && activeSelection.rangeCount ? activeSelection.getRangeAt(0) : range)
  let anchor = activeRange.getBoundingClientRect()
  if (!anchor.width && !anchor.height) {
    const fallback = blockEl(segments[0].blockId)?.getBoundingClientRect()
    if (fallback) anchor = fallback
  }
  resetPending(false, true)
  clearAnnotationEdit()
  closeViewer({ guard: false })
  toolMenuOpen.value = false
  pendingSegments.value = segments
  pendingQuote.value = quote
  pendingBlockId.value = segments[0].blockId
  pendingBody.value = ''
  pendingColor.value = 'gold'
  pendingStyle.value = 'underline'
  activeAnnotationId.value = ''
  syncAnnotationMarkStates()
  // Keep the browser selection and show the small action bar first. The
  // selection is only consumed when the user chooses a color or 批注.
  floatingAnno.value = true
  floatingAnnoId.value = ''
  floatingStage.value = 'toolbar'
  floatingAnchor.value = { left: anchor.left, right: anchor.right, top: anchor.top, bottom: anchor.bottom, width: anchor.width }
  void nextTick(refreshFloatingAnchor)
}

function commitPendingSelection(): void {
  window.getSelection()?.removeAllRanges()
  paintHighlights()
  void nextTick(refreshFloatingAnchor)
}

function branchFromSelection(): void {
  const quote = pendingQuote.value.replace(/\s+/g, ' ').trim()
  const blockId = pendingBlockId.value || pendingSegments.value[0]?.blockId || ''
  if (!quote) return
  resetPending()
  floatingAnno.value = false
  floatingAnnoId.value = ''
  floatingStage.value = ''
  floatingAnchor.value = null
  toolMenuOpen.value = false
  expandSeed.value = { quote, blockId, key: Date.now() }
  selectRailTab('expand')
  void nextTick(() => railBody.value?.scrollTo({ top: 0 }))
}

function quickHighlight(color: string, style: AnnotationStyle = pendingStyle.value): void {
  pendingForceSave.value = true
  pendingColor.value = normalizeAnnotationColor(color)
  pendingStyle.value = normalizeAnnotationStyle(style)
  commitPendingSelection()
  floatingAnno.value = false
  floatingAnnoId.value = ''
  floatingStage.value = ''
  floatingAnchor.value = null
  toolMenuOpen.value = false
  void saveQuickHighlight()
}

// The selection toolbar's style/color menu only updates the pending defaults;
// nothing is saved until the user applies the mark or opens the composer.
function pickToolStyle(value: AnnotationStyle): void {
  pendingStyle.value = normalizeAnnotationStyle(value)
  syncPendingMarkStyle(pendingStyle.value)
}

function pickToolColor(value: string): void {
  pendingColor.value = normalizeAnnotationColor(value)
  syncPendingMarkColor(pendingColor.value)
}

async function saveQuickHighlight(): Promise<void> {
  const ok = await flushAnnotationSave()
  if (!ok) return
  const noteId = note.value?.id
  // Keep the preview mark visible during the round-trip, then replace it with
  // the persisted mark in a single synchronous repaint.
  if (noteId) await loadAnnotations(noteId)
  resetPending(false)
  removePendingAnnotationMarks()
  paintHighlights()
  await refreshNotes()
}

function openFloatingComposer(): void {
  commitPendingSelection()
  toolMenuOpen.value = false
  if (railAvailable.value) {
    floatingAnno.value = false
    floatingAnnoId.value = ''
    floatingStage.value = ''
    floatingAnchor.value = null
    railTab.value = 'notes'
    const railReady = revealRailForAnnotation()
    void railReady.then(() => {
      railAnnoScroll.value?.scrollTo({ top: 0 })
      document.querySelector<HTMLTextAreaElement>('.anno-rail-draft .anno-input')?.focus({ preventScroll: true })
    })
    return
  }
  floatingStage.value = 'composer'
  void nextTick(() => {
    document.querySelector<HTMLTextAreaElement>('.anno-floating .anno-input')?.focus({ preventScroll: true })
  })
}

function unwrapAnnotationMarks(selector: string): void {
  const parents = new Set<Node>()
  for (const mark of document.querySelectorAll<HTMLElement>(selector)) {
    const parent = mark.parentNode
    if (!parent) continue
    while (mark.firstChild) parent.insertBefore(mark.firstChild, mark)
    parent.removeChild(mark)
    parents.add(parent)
  }
  for (const parent of parents) parent.normalize()
}

function clearAnnotationMarks(): void {
  for (const badge of document.querySelectorAll<HTMLElement>('.anno-note-badge')) badge.remove()
  unwrapAnnotationMarks('.anno-hl, .anno-pending-mark')
}

function removePendingAnnotationMarks(): void {
  unwrapAnnotationMarks('.anno-pending-mark')
}

const ANNOTATION_COLOR_CLASSES = ANNOTATION_COLORS.map((item) => `is-${item.value}`)

function wrapSegment(
  segment: AnnotationSegment,
  className: string,
  annoId: string,
  color = 'gold',
  style: AnnotationStyle = 'underline',
): void {
  const block = blockEl(segment.blockId)
  if (!block) return
  const start = Math.max(0, segment.start)
  const end = Math.max(start, segment.end)
  if (end <= start) return
  const textNodes: Array<{ node: Text; start: number; end: number }> = []
  const walker = document.createTreeWalker(block, NodeFilter.SHOW_TEXT)
  let cursor = 0
  let node: Node | null
  while ((node = walker.nextNode())) {
    const text = node as Text
    const length = text.data.length
    const nodeStart = cursor
    const nodeEnd = cursor + length
    if (nodeEnd > start && nodeStart < end) {
      textNodes.push({
        node: text,
        start: Math.max(0, start - nodeStart),
        end: Math.min(length, end - nodeStart),
      })
    }
    cursor = nodeEnd
  }
  for (const item of textNodes.reverse()) {
    let target = item.node
    if (item.start > 0) target = target.splitText(item.start)
    if (item.end - item.start < target.data.length) target.splitText(item.end - item.start)
    const mark = document.createElement('mark')
    mark.className = `${className} is-${normalizeAnnotationColor(color)} is-style-${normalizeAnnotationStyle(style)}`
    if (className === 'anno-hl') mark.dataset.anno = annoId
    target.parentNode?.insertBefore(mark, target)
    mark.appendChild(target)
  }
}

function syncAnnotationMarkStates(): void {
  const focusId = locatedAnnotationId.value
    || viewerAnnotationId.value
    || editingAnnotationId.value
    || activeAnnotationId.value
    || ''
  for (const mark of document.querySelectorAll<HTMLElement>('.anno-hl')) {
    const id = mark.dataset.anno ?? ''
    mark.classList.toggle('is-active', Boolean(focusId) && id === focusId)
    mark.classList.remove('is-hover')
  }
  for (const badge of document.querySelectorAll<HTMLElement>('.anno-note-badge')) {
    badge.classList.toggle('is-active', Boolean(focusId) && badge.dataset.anno === focusId)
  }
  for (const block of document.querySelectorAll<HTMLElement>('.doc [data-block]')) {
    block.classList.remove('is-anno-focus')
    block.style.removeProperty('--anno-focus-color')
  }
  const focusAnnotation = focusId ? annotations.value.find((item) => item.id === focusId) : null
  let focusColor = ''
  const focusBlocks = new Set<HTMLElement>()
  if (focusAnnotation) {
    const liveColor = editingAnnotationId.value === focusId ? editingColor.value : focusAnnotation.color
    focusColor = `var(--anno-${normalizeAnnotationColor(liveColor)})`
    const segments = focusAnnotation.segments.length
      ? focusAnnotation.segments
      : [{ blockId: focusAnnotation.blockId }]
    for (const segment of segments) {
      const el = blockEl(segment.blockId)
      if (el) focusBlocks.add(el)
    }
  } else if (!focusId && pendingSegments.value.length) {
    focusColor = `var(--anno-${normalizeAnnotationColor(pendingColor.value)})`
    for (const segment of pendingSegments.value) {
      const el = blockEl(segment.blockId)
      if (el) focusBlocks.add(el)
    }
  }
  for (const el of focusBlocks) {
    el.classList.add('is-anno-focus')
    el.style.setProperty('--anno-focus-color', focusColor)
  }
}

function syncAnnotationMarkColor(id: string, color: string): void {
  if (!id) return
  const next = normalizeAnnotationColor(color)
  const marks = document.querySelectorAll<HTMLElement>(`.anno-hl[data-anno="${CSS.escape(id)}"]`)
  for (const mark of marks) {
    mark.classList.remove(...ANNOTATION_COLOR_CLASSES)
    mark.classList.add(`is-${next}`)
  }
  for (const badge of document.querySelectorAll<HTMLElement>(`.anno-note-badge[data-anno="${CSS.escape(id)}"]`)) {
    badge.classList.remove(...ANNOTATION_COLOR_CLASSES)
    badge.classList.add(`is-${next}`)
  }
  syncAnnotationMarkStates()
}

function syncAnnotationMarkStyle(id: string, style: AnnotationStyle): void {
  if (!id) return
  const next = normalizeAnnotationStyle(style)
  for (const mark of document.querySelectorAll<HTMLElement>(`.anno-hl[data-anno="${CSS.escape(id)}"]`)) {
    mark.classList.remove('is-style-underline', 'is-style-highlighter')
    mark.classList.add(`is-style-${next}`)
  }
}

function syncPendingMarkColor(color: string): void {
  const next = normalizeAnnotationColor(color)
  for (const mark of document.querySelectorAll<HTMLElement>('.anno-pending-mark')) {
    mark.classList.remove(...ANNOTATION_COLOR_CLASSES)
    mark.classList.add(`is-${next}`)
  }
  syncAnnotationMarkStates()
}

function syncPendingMarkStyle(style: AnnotationStyle): void {
  const next = normalizeAnnotationStyle(style)
  for (const mark of document.querySelectorAll<HTMLElement>('.anno-pending-mark')) {
    mark.classList.remove('is-style-underline', 'is-style-highlighter')
    mark.classList.add(`is-style-${next}`)
  }
}

function paintHighlights(): void {
  clearAnnotationMarks()
  if (versionPreview.value) return
  const indexById = new Map(sortedAnnotations.value.map((item, index) => [item.id, index]))
  for (const anno of validAnnotations.value) {
    const segments = anno.segments.length
      ? anno.segments
      : [{ blockId: anno.blockId, start: 0, end: blockEl(anno.blockId)?.textContent?.length ?? 0 }]
    for (const segment of segments) {
      wrapSegment(segment, 'anno-hl', anno.id, anno.color, normalizeAnnotationStyle(anno.style))
    }
    if (anno.body.trim()) {
      const marks = document.querySelectorAll<HTMLElement>(`.anno-hl[data-anno="${CSS.escape(anno.id)}"]`)
      const last = marks[marks.length - 1]
      if (last) {
        const number = (indexById.get(anno.id) ?? 0) + 1
        const badge = document.createElement('button')
        badge.type = 'button'
        badge.className = `anno-note-badge is-${normalizeAnnotationColor(anno.color)}`
        badge.dataset.anno = anno.id
        badge.textContent = String(number).padStart(2, '0')
        badge.title = `查看批注 ${String(number).padStart(2, '0')}`
        badge.setAttribute('aria-label', `查看第 ${number} 条批注`)
        last.insertAdjacentElement('afterend', badge)
      }
    }
  }
  for (const segment of pendingSegments.value) {
    wrapSegment(segment, 'anno-pending-mark', '', pendingColor.value, pendingStyle.value)
  }
  syncAnnotationMarkStates()
}

function onDocMouseUp(): void {
  window.setTimeout(() => void captureSelection(), 0)
}

function onDocMouseDown(event: MouseEvent): void {
  if (performance.now() < suppressDocClickUntil) {
    event.preventDefault()
    return
  }
  // A mark is a click target. Keep the first mousedown available for drag
  // selection, but stop the second/third click from selecting a word or the
  // whole paragraph under the cursor.
  if (event.detail < 2) return
  const target = event.target as Element | null
  if (target?.closest('.anno-hl, .anno-note-badge')) event.preventDefault()
}

function onDocDblClick(event: MouseEvent): void {
  const target = event.target as Element | null
  if (target?.closest('.anno-hl, .anno-note-badge')) event.preventDefault()
}

async function onDocClick(event: MouseEvent): Promise<void> {
  const copyButton = (event.target as Element | null)?.closest<HTMLButtonElement>('.vf-code-copy')
  if (copyButton) {
    event.preventDefault()
    event.stopPropagation()
    const code =
      copyButton.closest('.vf-code-card')?.querySelector('pre')?.textContent ??
      copyButton.closest('.vf-command-bar')?.querySelector('code')?.textContent ??
      ''
    if (!code) return
    const labelEl = copyButton.querySelector<HTMLSpanElement>('.vf-code-copy-label')
    const label = labelEl?.textContent || copyButton.textContent || '复制'
    const setLabel = (value: string) => {
      if (labelEl) labelEl.textContent = value
      else copyButton.textContent = value
    }
    try {
      await writeText(code)
      setLabel('已复制')
      copyButton.classList.add('is-copied')
    } catch {
      setLabel('复制失败')
    }
    window.setTimeout(() => {
      setLabel(label)
      copyButton.classList.remove('is-copied')
    }, 1400)
    return
  }
  const wikiLink = (event.target as Element | null)?.closest<HTMLAnchorElement>('a[href^="#/note/"]')
  if (wikiLink) {
    event.preventDefault()
    const href = wikiLink.getAttribute('href') ?? ''
    if (href.startsWith('#/note/')) void router.push(href.slice(1))
    return
  }
  const externalLink = (event.target as Element | null)?.closest<HTMLAnchorElement>('a[href]')
  if (externalLink) {
    const href = (externalLink.getAttribute('href') ?? '').trim()
    if (isVibeFatherNote.value && isVibeFatherUrl(href)) {
      event.preventDefault()
      return
    }
    if (/^https?:\/\//i.test(href)) {
      event.preventDefault()
      if (event.ctrlKey || event.metaKey || event.shiftKey) void api.openExternalUrl(href)
      else openInBrowser(href)
      return
    }
    if (/^mailto:/i.test(href)) {
      event.preventDefault()
      void api.openExternalUrl(href)
      return
    }
  }
  if (performance.now() < suppressDocClickUntil) {
    event.preventDefault()
    return
  }
  // A drag/double-click selection is not an annotation click. Let the
  // selection toolbar handle it instead of opening or closing a card.
  const currentSelection = window.getSelection()
  if (
    currentSelection &&
    !currentSelection.isCollapsed &&
    currentSelection.toString().trim() &&
    docScroll.value?.contains(currentSelection.anchorNode ?? null)
  ) {
    return
  }
  const target = event.target as Element | null
  const mark = target?.closest<HTMLElement>('.anno-hl')
  const badge = target?.closest<HTMLElement>('.anno-note-badge')
  const annoId = mark?.dataset.anno || badge?.dataset.anno || ''
  if (annoId) {
    const annotation = annotations.value.find((item) => item.id === annoId)
    if (annotation) await openViewer(annotation)
    return
  }
  toolMenuOpen.value = false
  if (floatingAnno.value && floatingStage.value === 'toolbar') closeFloatingNow()
  if (pendingSegments.value.length || editingAnnotationId.value) {
    const finished = await finishAnnotationComposer()
    if (!finished) return
  }
  if (viewerAnnotationId.value) closeViewer()
  if (locatedAnnotationId.value) clearLocatedAnnotation()
  if (activeAnnotationId.value) activeAnnotationId.value = ''
  syncAnnotationMarkStates()
}

async function removeAnnotation(id: string): Promise<void> {
  if (!note.value) return
  try {
    await api.deleteAnnotation(id)
    if (editingAnnotationId.value === id) clearAnnotationEdit()
    if (activeAnnotationId.value === id) activeAnnotationId.value = ''
    if (locatedAnnotationId.value === id) clearLocatedAnnotation()
    if (viewerAnnotationId.value === id) closeViewer({ guard: false })
    await loadAnnotations(note.value.id)
    await refreshNotes()
    if (floatingAnno.value && floatingAnnoId.value === id) closeFloatingNow()
    syncAnnotationMarkStates()
  } catch (cause) {
    error.value = api.errorText(cause)
  }
}

async function relocateOrphans(): Promise<void> {
  if (!note.value || !parsed.value || !orphans.value.length) return
  relocating.value = true
  relocateNotice.value = ''
  relocateError.value = ''
  try {
    const plan = planAnchorRelocations(
      orphans.value.map((item) => ({ id: item.id, quote: item.quote })),
      parsed.value.allBlocks,
    )
    if (!plan.matches.length) {
      relocateNotice.value = `没有找到足够确定的匹配；${plan.unresolved} 条标注仍保留原文引用。`
      return
    }
    const count = await api.relocateAnnotations(
      note.value.id,
      plan.matches.map((item) => ({ id: item.id, blockId: item.blockId })),
    )
    await loadAnnotations(note.value.id)
    const remaining = Math.max(0, orphans.value.length)
    relocateNotice.value = `已重新定位 ${count} 条；${remaining} 条仍需手动处理。`
  } catch (cause) {
    relocateError.value = api.errorText(cause)
  } finally {
    relocating.value = false
  }
}

function armClickThroughGuard(ms = 220): void {
  suppressDocClickUntil = performance.now() + ms
}

function clearLocatedAnnotation(): void {
  window.clearTimeout(locatedAnnotationTimer)
  locatedAnnotationId.value = ''
}

function annotationAnchorRect(id: string): { left: number; right: number; top: number; bottom: number; width: number; height: number } | null {
  const badge = document.querySelector<HTMLElement>(`.anno-note-badge[data-anno="${CSS.escape(id)}"]`)
  if (badge) {
    const rect = badge.getBoundingClientRect()
    if (rect.width || rect.height) return rect
  }
  const marks = document.querySelectorAll<HTMLElement>(`.anno-hl[data-anno="${CSS.escape(id)}"]`)
  for (const mark of marks) {
    const rects = [...mark.getClientRects()].filter((rect) => rect.width > 0 && rect.height > 0)
    if (rects.length) return rects[0]
    const rect = mark.getBoundingClientRect()
    if (rect.width || rect.height) return rect
  }
  return null
}

function scrollAnnotationIntoView(id: string, onlyIfNeeded = true): void {
  const scroller = docScroll.value
  if (!scroller) return
  const badge = document.querySelector<HTMLElement>(`.anno-note-badge[data-anno="${CSS.escape(id)}"]`)
  const marks = document.querySelectorAll<HTMLElement>(`.anno-hl[data-anno="${CSS.escape(id)}"]`)
  let rect: DOMRect | null = null
  if (badge) rect = badge.getBoundingClientRect()
  if (!rect) {
    for (const mark of marks) {
      const rects = [...mark.getClientRects()].filter((item) => item.width > 0 && item.height > 0)
      if (rects.length) {
        rect = rects[0]
        break
      }
    }
  }
  if (!rect) rect = marks[0]?.getBoundingClientRect() ?? null
  if (!rect) return
  const view = scroller.getBoundingClientRect()
  const inset = 96
  if (onlyIfNeeded && rect.top >= view.top + inset && rect.bottom <= view.bottom - inset) return
  const reduce = window.matchMedia('(prefers-reduced-motion: reduce)').matches
  const targetTop = scroller.scrollTop + rect.top - view.top - scroller.clientHeight / 2 + rect.height / 2
  scroller.scrollTo({ top: Math.max(0, targetTop), behavior: reduce ? 'auto' : 'smooth' })
}

function ensureRailCardVisible(id: string): void {
  const card = document.querySelector<HTMLElement>(`.anno-rail-card[data-anno="${CSS.escape(id)}"]`)
  const scroller = railAnnoScroll.value
  if (!card || !scroller) return
  const rect = card.getBoundingClientRect()
  const view = scroller.getBoundingClientRect()
  const inset = 8
  if (rect.bottom > view.bottom - inset) scroller.scrollTop += rect.bottom - (view.bottom - inset)
  else if (rect.top < view.top + inset) scroller.scrollTop -= (view.top + inset) - rect.top
}

function revealRailForAnnotation(): Promise<void> {
  if (!railCollapsed.value && railAnimTarget === null) return Promise.resolve()
  persistRail()
  return setRailCollapsed(false, true)
}

function paintFloatingAnchor(el: Element | null): void {
  if (!el) return
  const rect = el.getBoundingClientRect()
  floatingAnchor.value = { left: rect.left, right: rect.right, top: rect.top, bottom: rect.bottom, width: rect.width }
}

function measureFloating(): void {
  const el = floatingEl.value
  if (!el) return
  const rect = el.getBoundingClientRect()
  if (!rect.height) return
  floatingMeasured.value = { stage: floatingStage.value, width: rect.width, height: rect.height }
}

function refreshFloatingAnchor(): void {
  if (!floatingAnno.value) return
  if (floatingStage.value === 'toolbar') {
    const selection = window.getSelection()
    if (selection && !selection.isCollapsed && selection.rangeCount) {
      const rect = selection.getRangeAt(0).getBoundingClientRect()
      floatingAnchor.value = { left: rect.left, right: rect.right, top: rect.top, bottom: rect.bottom, width: rect.width }
      return
    }
  }
  const selector = floatingAnnoId.value
    ? `.anno-hl[data-anno="${CSS.escape(floatingAnnoId.value)}"]`
    : '.anno-pending-mark'
  const mark = document.querySelector(selector)
  if (mark) paintFloatingAnchor(mark)
}

function scheduleFloatingAnchor(): void {
  if (!floatingAnno.value || floatingFrame) return
  floatingFrame = requestAnimationFrame(() => {
    floatingFrame = 0
    refreshFloatingAnchor()
  })
}

function closeFloatingNow(): void {
  const id = floatingAnnoId.value
  floatingAnno.value = false
  floatingAnnoId.value = ''
  floatingStage.value = ''
  floatingAnchor.value = null
  if (!id || activeAnnotationId.value === id) activeAnnotationId.value = ''
  syncAnnotationMarkStates()
}

function closeFloating(): void {
  if (pendingSegments.value.length || editingAnnotationId.value) {
    void finishAnnotationComposer()
    return
  }
  closeFloatingNow()
}

function onFloatingPointerDown(event: PointerEvent): void {
  // Any fresh pointer gesture supersedes an async selection restore.
  selectionCaptureSeq += 1
  const target = event.target as Element | null
  if (floatingAnno.value) {
    if (target?.closest('.anno-floating, .anno-hl, .anno-note-badge, .anno-viewer-pop')) return
    closeFloating()
    return
  }
  if (viewerAnnotationId.value) {
    if (target?.closest('.anno-viewer-pop, .anno-hl, .anno-note-badge, .doc-scroll, .rail')) return
    closeViewer()
    return
  }
  if (pendingSegments.value.length || editingAnnotationId.value) {
    if (target?.closest('.rail-anno-editor, .anno-rail-draft, .rail-anno-input, .anno-floating, .doc-scroll, .anno-rail-card')) return
    void finishAnnotationComposer()
  }
}

function onFloatingKeydown(event: KeyboardEvent): void {
  if (event.key !== 'Escape') return
  if (event.defaultPrevented) return
  const target = event.target instanceof HTMLElement ? event.target : null
  if (
    target &&
    (target.matches('input, textarea, select, [contenteditable="true"]') || target.isContentEditable) &&
    !target.closest('.anno-floating, .rail-anno-editor, .anno-rail-draft, .anno-composer')
  ) {
    return
  }
  if (toolMenuOpen.value) {
    event.preventDefault()
    toolMenuOpen.value = false
    return
  }
  if (viewerAnnotationId.value) {
    event.preventDefault()
    selectionCaptureSeq += 1
    closeViewer()
    return
  }
  if (floatingAnno.value) {
    event.preventDefault()
    selectionCaptureSeq += 1
    closeFloating()
    return
  }
  if (editingAnnotationId.value || pendingSegments.value.length) {
    event.preventDefault()
    selectionCaptureSeq += 1
    void finishAnnotationComposer()
    return
  }
  if (activeAnnotationId.value) {
    event.preventDefault()
    activeAnnotationId.value = ''
    syncAnnotationMarkStates()
    return
  }
  if (locatedAnnotationId.value) {
    event.preventDefault()
    clearLocatedAnnotation()
    syncAnnotationMarkStates()
    return
  }
  if (videoOpen.value) closeSourceVideo()
}

async function settleOpenAnnotation(targetId: string): Promise<boolean> {
  if (editingAnnotationId.value === targetId) return true
  if (!editingAnnotationId.value && !pendingSegments.value.length) return true
  return finishAnnotationComposer()
}

async function selectAnnotation(anno: Annotation): Promise<void> {
  if (!(await settleOpenAnnotation(anno.id))) return
  if (viewerAnnotationId.value) closeViewer({ guard: false })
  toolMenuOpen.value = false
  activeAnnotationId.value = activeAnnotationId.value === anno.id ? '' : anno.id
  railTab.value = 'notes'
  syncAnnotationMarkStates()
}

async function editAnnotation(anno: Annotation): Promise<void> {
  if (editingAnnotationId.value === anno.id) {
    void nextTick(() => {
      const selector = viewportWidth.value > 760 ? '.rail-anno-editor .rail-anno-input' : '.anno-floating .anno-input'
      document.querySelector<HTMLTextAreaElement>(selector)?.focus({ preventScroll: true })
    })
    return
  }
  if (!(await settleOpenAnnotation(anno.id))) return
  if (viewerAnnotationId.value) closeViewer({ guard: false })
  beginEditAnnotation(anno)
}

function locateAnnotation(anno: Annotation): void {
  toolMenuOpen.value = false
  window.clearTimeout(locatedAnnotationTimer)
  locatedAnnotationId.value = anno.id
  syncAnnotationMarkStates()
  scrollAnnotationIntoView(anno.id)
  locatedAnnotationTimer = window.setTimeout(() => {
    if (locatedAnnotationId.value !== anno.id) return
    locatedAnnotationId.value = ''
    syncAnnotationMarkStates()
  }, 1600)
  if (isRailOverlay.value && !railCollapsed.value) toggleRail()
}

async function openViewer(anno: Annotation): Promise<void> {
  if (viewerAnnotationId.value === anno.id) return
  if (!(await settleOpenAnnotation(''))) return
  closeFloatingNow()
  toolMenuOpen.value = false
  viewerConfirmDelete.value = false
  window.clearTimeout(viewerConfirmTimer)
  viewerAnnotationId.value = anno.id
  viewerAnchor.value = annotationAnchorRect(anno.id)
  syncAnnotationMarkStates()
  void nextTick(() => {
    measureViewer()
    refreshViewerAnchor()
  })
}

function closeViewer(options: { guard?: boolean } = {}): void {
  if (!viewerAnnotationId.value) return
  if (options.guard !== false) armClickThroughGuard()
  viewerAnnotationId.value = ''
  viewerAnchor.value = null
  viewerMeasured.value = { width: 0, height: 0 }
  viewerConfirmDelete.value = false
  window.clearTimeout(viewerConfirmTimer)
  syncAnnotationMarkStates()
}

function measureViewer(): void {
  const el = viewerEl.value
  if (!el) return
  const rect = el.getBoundingClientRect()
  if (!rect.height) return
  viewerMeasured.value = { width: rect.width, height: rect.height }
}

function refreshViewerAnchor(): void {
  if (!viewerAnnotationId.value) return
  const rect = annotationAnchorRect(viewerAnnotationId.value)
  if (rect) viewerAnchor.value = rect
}

function armViewerDelete(): void {
  if (!viewerAnnotationId.value) return
  if (viewerConfirmDelete.value) {
    const id = viewerAnnotationId.value
    viewerConfirmDelete.value = false
    closeViewer({ guard: false })
    void removeAnnotation(id)
    return
  }
  viewerConfirmDelete.value = true
  window.clearTimeout(viewerConfirmTimer)
  viewerConfirmTimer = window.setTimeout(() => {
    viewerConfirmDelete.value = false
  }, 3000)
}

function editFromViewer(anno: Annotation): void {
  closeViewer({ guard: false })
  void editAnnotation(anno)
}

async function copyPath(): Promise<void> {
  if (!note.value) return
  try {
    await writeText(note.value.path)
  } catch {
    await navigator.clipboard.writeText(note.value.path)
  }
  pathCopied.value = true
  window.clearTimeout(pathCopyTimer)
  pathCopyTimer = window.setTimeout(() => {
    pathCopied.value = false
  }, 1200)
}

let tocFrame = 0
let tocUnlockTimer = 0
let tocLocked = false

function scheduleTocActive(): void {
  if (tocFrame) return
  tocFrame = requestAnimationFrame(() => {
    tocFrame = 0
    updateTocActive()
  })
}

function onDocScroll(): void {
  scheduleTocActive()
  scheduleFloatingAnchor()
  if (viewerAnnotationId.value) refreshViewerAnchor()
}

const tocItems = computed(() =>
  (displayParsed.value?.sections ?? [])
    .map((section, index) => ({ heading: section.heading, index }))
    .filter((item) => item.heading),
)
const tocActive = ref(0)

function updateTocActive(): void {
  // While a TOC click is smooth-scrolling, keep the clicked item active.
  // Recomputing on every frame makes the highlight run through all sections
  // between the old and new position, which reads as a jittering directory.
  if (tocLocked) return
  const scroller = docScroll.value
  if (!scroller || railTab.value !== 'toc') return
  const sections = scroller.querySelectorAll<HTMLElement>('.doc .sec')
  const top = scroller.getBoundingClientRect().top + 96
  let active = 0
  sections.forEach((element, index) => {
    if (element.getBoundingClientRect().top <= top) active = index
  })
  // The final sections can never reach the top threshold on a long article;
  // when the scroller is at the end, highlight the last rendered section
  // instead of leaving the directory stuck several items above.
  if (scroller.scrollTop + scroller.clientHeight >= scroller.scrollHeight - 2) {
    active = Math.max(0, sections.length - 1)
  }
  tocActive.value = active
}

function scrollToSection(index: number): void {
  const scroller = docScroll.value
  const target = scroller?.querySelectorAll<HTMLElement>('.doc .sec')[index]
  if (!scroller || !target) return
  const offset = target.getBoundingClientRect().top - scroller.getBoundingClientRect().top
  const reduce = window.matchMedia('(prefers-reduced-motion: reduce)').matches
  tocLocked = true
  tocActive.value = index
  window.clearTimeout(tocUnlockTimer)
  let unlocked = false
  const unlock = () => {
    if (unlocked) return
    unlocked = true
    tocLocked = false
    window.clearTimeout(tocUnlockTimer)
    updateTocActive()
  }
  scroller.scrollTo({
    top: scroller.scrollTop + offset - 18,
    behavior: reduce ? 'auto' : 'smooth',
  })
  if (!reduce && 'onscrollend' in scroller) {
    scroller.addEventListener('scrollend', unlock, { once: true })
  }
  tocUnlockTimer = window.setTimeout(unlock, reduce ? 0 : 900)
}

watch(floatingEl, (el, previous) => {
  if (previous && floatingObserver) floatingObserver.unobserve(previous)
  if (!el) return
  if (!floatingObserver) {
    floatingObserver = new ResizeObserver(() => {
      measureFloating()
      scheduleFloatingAnchor()
    })
  }
  floatingObserver.observe(el)
  void nextTick(measureFloating)
})

watch(viewerEl, (el) => {
  if (!el) return
  void nextTick(measureViewer)
})

function onViewportResize(): void {
  viewportWidth.value = window.innerWidth
  if (videoRect.value) videoRect.value = clampVideoRect(videoRect.value)
  void nextTick(() => {
    refreshFloatingAnchor()
    if (viewerAnnotationId.value) {
      measureViewer()
      refreshViewerAnchor()
    }
  })
}

onMounted(() => {
  stopHtmlTheme = onThemeChange(() => {
    if (htmlNote.value) syncHtmlNoteTheme()
    if (layoutFrame.value) applyLayoutFrameTheme(layoutFrame.value)
  })
  void document.fonts?.ready.then(() => {
    if (!docScroll.value) return
    paintHighlights()
  })
  window.addEventListener('resize', onViewportResize)
  document.addEventListener('pointerdown', onFloatingPointerDown)
  // Capture phase so an annotation Escape settles before the shell's global
  // Escape shortcut can collapse the whole rail.
  window.addEventListener('keydown', onFloatingKeydown, true)
  window.addEventListener('yb-toggle-rail', toggleRail)
  window.addEventListener('yb-request-rail-state', broadcastRailState)
  window.addEventListener(PLUGIN_BROWSER_OPEN_EVENT, onPluginBrowserOpen)
  void nextTick(broadcastRailState)
})

onBeforeUnmount(() => {
  loadSeq += 1
  const waiters = htmlFrameLoadWaiters
  htmlFrameLoadWaiters = []
  for (const resolve of waiters) resolve()
  stopHtmlTheme?.()
  clearMapTokens()
  floatingObserver?.disconnect()
  citeOriginalObserver?.disconnect()
  window.clearTimeout(citeOriginalTimer)
  if (tocFrame) cancelAnimationFrame(tocFrame)
  if (floatingFrame) cancelAnimationFrame(floatingFrame)
  window.clearTimeout(tocUnlockTimer)
  window.clearTimeout(annotationSaveTimer)
  window.clearTimeout(locatedAnnotationTimer)
  window.clearTimeout(viewerConfirmTimer)
  window.clearTimeout(pathCopyTimer)
  window.clearTimeout(orphanDeleteTimer)
  window.clearTimeout(videoVolumeTimer)
  window.clearTimeout(railAnimTimer)
  railAnimToken += 1
  stopTracePoll()
  document.removeEventListener('pointerdown', onFloatingPointerDown)
  window.removeEventListener('resize', onViewportResize)
  window.removeEventListener('pointermove', onRailMove)
  window.removeEventListener('pointercancel', onRailUp)
  window.removeEventListener('yb-toggle-rail', toggleRail)
  window.removeEventListener('yb-request-rail-state', broadcastRailState)
  window.removeEventListener(PLUGIN_BROWSER_OPEN_EVENT, onPluginBrowserOpen)
  window.removeEventListener('keydown', onFloatingKeydown, true)
  document.body.classList.remove('is-resizing-panel')
})
</script>

<template>
  <div
    class="note-layout"
    :class="{
      'rail-collapsed': railCollapsed,
      'is-rail-animating': railAnimating,
      'is-rail-overlay': isRailOverlay,
      'is-resizing': railResizing,
      'html-note-mode': htmlNote,
      'layout-note-mode': showLayoutView && !htmlNote,
      'vf-study-layout': isVibeFatherNote,
    }"
    :style="railStyle"
  >
    <div
      ref="docScroll"
      class="doc-scroll"
      @mousedown="onDocMouseDown"
      @mouseup="onDocMouseUp"
      @dblclick="onDocDblClick"
      @click="onDocClick"
      @scroll.passive="onDocScroll"
    >
      <div
        class="html-note-view"
        :class="{ 'is-concealed': !htmlNote }"
        :aria-hidden="!htmlNote"
      >
        <div v-if="previewVersion && htmlNote" class="version-preview-bar html-version-preview" role="status">
          <div class="version-preview-copy">
            <b>{{ versionBodyLoading ? '正在读取历史版本' : '正在看历史版本' }} · {{ previewVersion.label }}</b>
            <span v-if="versionBodyLoading">正在读取正文…</span>
            <span v-else>{{ formatTime(previewVersion.createdAt) }} · {{ previewVersion.chars.toLocaleString('zh-CN') }} 字 · {{ previewVersion.reason || '生成稿' }}</span>
          </div>
          <div class="version-preview-actions">
            <button type="button" :disabled="versionBodyLoading" @click="restorePreviewVersion">恢复这一版</button>
            <button type="button" class="is-primary" @click="closeVersionPreview">回到当前</button>
          </div>
        </div>
        <iframe
          ref="htmlFrame"
          class="html-note-frame"
          :srcdoc="htmlFrameDoc"
          :title="note?.title || 'HTML 笔记'"
          sandbox="allow-scripts"
          referrerpolicy="no-referrer"
          @load="onHtmlFrameLoad"
        />
      </div>

      <div
        v-if="!htmlNote && !loading && showLayoutView && layoutFrameDoc"
        class="layout-note-view"
      >
        <div class="layout-note-toolbar">
          <button
            type="button"
            class="layout-note-back"
            title="回到原文与标注"
            @click="switchToMarkdownView"
          >
            <List :size="13" />
            原文与标注
          </button>
          <span class="layout-note-bar-label">
            <BookOpen :size="13" />
            整篇阅读版式
          </span>
        </div>
        <iframe
          ref="layoutFrame"
          class="layout-note-frame"
          :srcdoc="layoutFrameDoc"
          :title="note?.title || '整篇阅读版式'"
          sandbox="allow-same-origin"
          referrerpolicy="no-referrer"
          @load="onLayoutFrameLoad"
        />
      </div>

      <article
        v-else-if="!htmlNote && !showLayoutView && detail && displayParsed"
        class="doc"
        :class="{
          'is-version-preview': previewVersion,
          'vf-study-note': isVibeFatherNote,
          'native-markdown': isNativeMarkdown,
        }"
      >
        <div class="doc-main">
        <div v-if="previewVersion" class="version-preview-bar" role="status">
          <div class="version-preview-copy">
            <b>{{ versionBodyLoading ? '正在读取历史版本' : '正在看历史版本' }} · {{ previewVersion.label }}</b>
            <span v-if="versionBodyLoading">正在读取正文…</span>
            <span v-else>{{ formatTime(previewVersion.createdAt) }} · {{ previewVersion.chars.toLocaleString('zh-CN') }} 字 · {{ previewVersion.reason || '生成稿' }}</span>
          </div>
          <div class="version-preview-actions">
            <button type="button" :disabled="versionBodyLoading" @click="restorePreviewVersion">恢复这一版</button>
            <button type="button" class="is-primary" @click="closeVersionPreview">回到当前</button>
          </div>
        </div>
        <div v-if="isVibeFatherNote && vfNoteKicker" class="vf-note-kicker">{{ vfNoteKicker }}</div>
        <header class="note-title-row">
          <h1 class="note-title">{{ displayNoteTitle }}</h1>
        </header>

        <div v-if="displayParsed.lead.length" class="lead-zone">
          <NoteBlock
            v-for="block in displayParsed.lead"
            :key="block.id"
            :block="block"
          />
        </div>

        <div class="note-meta">
          <div class="meta note-byline">
            <span v-if="note?.chars" class="byline-count">{{ note.chars.toLocaleString('zh-CN') }} 字</span>
            <span
              v-if="note?.published"
              class="byline-date"
              :title="`视频发布日期 ${note.published}`"
            >视频 {{ note.published }}</span>
            <span v-if="annotations.length">{{ annotations.length }} 条标注</span>
            <span v-if="bylineAuthor" class="byline-author" :title="authorTag">{{ bylineAuthor }}</span>
            <span v-if="noteSourceUrl" class="byline-prov">
              <button
                type="button"
                class="byline-link"
                :class="{ 'is-inapp': biliVideo, 'is-open': videoOpen }"
                :title="videoOpen ? '收起视频' : biliVideo ? '在应用内看原视频' : [artifact?.source?.author, artifact?.title].filter(Boolean).join(' · ')"
                @click="openSourceVideo"
              >
                <Play v-if="biliVideo" :size="10" aria-hidden="true" />
                {{ videoOpen ? '收起视频' : sourceLinkLabel }}
                <template v-if="!biliVideo"> ↗</template>
              </button>
            </span>
          </div>
          <div class="note-meta-foot">
            <div v-if="visibleTags.length" class="tags">
              <router-link
                v-for="tag in visibleTags"
                :key="tag"
                class="tag"
                :class="tagClass(tag)"
                :to="{ path: '/tags', query: { tag } }"
                :title="tag"
              >
                {{ tagLabel(tag) }}
              </router-link>
            </div>
            <span class="byline-actions">
              <button
                v-if="layoutFrameDoc && !previewVersion"
                type="button"
                class="note-chat-trigger note-layout-toggle"
                title="切换到整篇阅读版式"
                @click="switchToLayoutView"
              >
                <BookOpen :size="11" /> 整篇版式
              </button>
              <button
                type="button"
                class="note-chat-trigger"
                :class="{ 'is-active': railTab === 'chat' && !railCollapsed }"
                title="问笔记库"
                @click="openChatTab"
              >
                <MessageCircle :size="11" /> 问笔记
              </button>
              <PluginCommandButton v-if="note" :note-id="note.id" :note-title="note.title" :note-meta="note" />
            </span>
          </div>
        </div>

        <section v-if="displayParsed.summary.length" class="takes">
          <div class="takes-head">
            <b>速览</b>
            <span>{{ displayParsed.summary.length }} 条判断</span>
          </div>
          <ol>
            <li v-for="(block, index) in displayParsed.summary" :key="block.id" class="take">
              <span class="take-n">{{ pad(index + 1) }}</span>
              <NoteBlock
                :block="block"
                              />
            </li>
          </ol>
        </section>

        <section
          v-for="(section, index) in displayParsed.sections"
          :key="`${section.heading}-${index}`"
          class="sec"
          :data-sec="index"
          :class="{
            'is-onepage': section.heading === '一页看懂',
            'is-cheat': section.heading === '三句话' || section.heading === '自检问题',
            'vf-faq-section': isVibeFatherNote && section.heading === '常见问题',
            'vf-pro-section': isVibeFatherNote && section.heading === 'Pro 实战速用包',
            'vf-related-section': isVibeFatherNote && section.heading === VF_RELATED_HEADING,
            'vf-takeaways-section': isVibeFatherNote && section.heading === '记住这几条就够用了',
          }"
        >
          <template v-if="isVibeFatherNote && section.heading === VF_RELATED_HEADING && vfRelatedCards.length">
            <h2>{{ section.heading }}</h2>
            <div class="vf-concept-grid">
              <a
                v-for="card in vfRelatedCards"
                :key="card.id"
                class="vf-concept-card"
                :href="`#/note/${card.id}`"
                :aria-label="`打开概念笔记：${card.title}`"
              >
                <span class="vf-concept-card-main">
                  <span class="vf-concept-card-head">
                    <b>{{ card.title }}</b>
                    <span v-if="card.status !== 'complete'" class="vf-concept-status" :class="`is-${card.status}`">{{ card.statusLabel }}</span>
                  </span>
                  <span class="vf-concept-card-meta">{{ card.category || '未分类' }} · {{ card.chars.toLocaleString('zh-CN') }} 字</span>
                </span>
                <span class="vf-concept-card-arrow" aria-hidden="true"><ChevronRight :size="15" /></span>
              </a>
            </div>
          </template>
          <template v-else>
            <h2 v-if="section.heading">{{ section.heading }}</h2>
            <NoteBlock
              v-for="block in section.blocks"
              :key="block.id"
              :block="block"
            />
          </template>
        </section>

        <section v-if="displayParsed.glossary.length" class="gloss">
          <div class="gloss-head">
            <h2>速查</h2>
            <span>{{ displayParsed.glossary.length }} 条</span>
          </div>
          <template v-for="group in glossaryGroups" :key="group.cat">
            <div class="gloss-cat">{{ group.cat }}</div>
            <div class="gloss-grid">
              <div v-for="item in group.items" :key="item.block.id" class="gloss-item">
                <NoteBlock
                  :block="item.block"
                            />
              </div>
            </div>
          </template>
        </section>

        <div v-if="error" class="empty" style="margin-top: 18px">{{ error }}</div>
        </div>
      </article>

      <div v-else-if="!htmlNote && loading" class="loading">正在打开…</div>
      <div v-else-if="!htmlNote" class="loading">{{ error || '没有这篇笔记' }}</div>
    </div>

    <aside
      v-if="videoOpen && biliVideo"
      class="video-dock"
      :style="videoStyle"
      :aria-label="`原视频：${videoDisplayTitle}`"
    >
      <header
        class="video-dock-head"
        title="拖动移动播放器；双击回到左下角"
        @pointerdown="startVideoDrag"
        @dblclick="onVideoHeadDoubleClick"
      >
        <span class="video-dock-grip" aria-hidden="true">
          <GripVertical :size="13" />
        </span>
        <span class="video-dock-copy">
          <span class="video-dock-kicker">
            <span class="video-dock-mark" aria-hidden="true"><Play :size="7" fill="currentColor" /></span>
            <span>B 站</span>
            <span v-if="videoAuthor" class="video-dock-author">{{ videoAuthor }}</span>
          </span>
          <span class="video-dock-name" :title="videoDisplayTitle">{{ videoDisplayTitle }}</span>
        </span>
        <div class="video-dock-actions">
          <button
            type="button"
            title="在浏览器打开"
            aria-label="在浏览器打开"
            @click="openSourceVideoExternal"
          >
            <ExternalLink :size="13" />
          </button>
          <button
            type="button"
            class="is-mode"
            :title="videoPortrait ? '横屏显示' : '竖屏显示'"
            :aria-label="videoPortrait ? '横屏显示' : '竖屏显示'"
            @click="toggleVideoPortrait"
          >
            <RectangleHorizontal v-if="videoPortrait" :size="13" />
            <RectangleVertical v-else :size="13" />
            <span class="video-mode-label">{{ videoPortrait ? '横屏' : '竖屏' }}</span>
          </button>
          <button type="button" title="关闭视频" aria-label="关闭视频" @click="closeSourceVideo">
            <X :size="14" />
          </button>
        </div>
      </header>
      <div class="video-stage">
        <iframe
          :key="videoEmbedUrl"
          :src="videoEmbedUrl"
          title="B 站原视频（点画面显示进度条）"
          allow="autoplay; fullscreen; picture-in-picture; encrypted-media"
          allowfullscreen
          referrerpolicy="no-referrer-when-downgrade"
          sandbox="allow-scripts allow-same-origin allow-presentation allow-forms"
          @load="onVideoFrameLoad"
        />
      </div>
      <footer class="video-dock-foot">
        <span class="video-dock-source">
          <span class="video-dock-source-label">B 站播放器</span>
          <span class="video-dock-page">P{{ biliVideo.page }}</span>
        </span>
        <div class="video-app-volume" :title="`应用音量 ${videoAppVolume}%`">
          <button type="button" :aria-label="videoMuted ? '取消静音' : '静音'" :title="videoMuted ? '取消静音' : '静音'" @click="toggleVideoAppMute">
            <VolumeX v-if="videoMuted" :size="13" />
            <Volume2 v-else :size="13" />
          </button>
          <input
            type="range"
            min="0"
            max="100"
            step="1"
            :value="videoAppVolume"
            :style="{ '--volume': `${videoAppVolume}%` }"
            aria-label="应用音量"
            @input="onVideoAppVolumeInput"
          />
          <span class="video-volume-value">{{ videoAppVolume }}<span class="video-volume-unit">%</span></span>
        </div>
      </footer>
      <button
        type="button"
        class="video-resize-grip"
        title="拖动调整大小"
        aria-label="拖动调整大小"
        tabindex="-1"
        @pointerdown="startVideoResize"
      />
    </aside>

    <div
      class="rail-resizer"
      role="separator"
      aria-orientation="vertical"
      aria-label="调整右栏宽度"
      aria-valuemin="320"
      :aria-valuemax="railMaxWidth()"
      :aria-valuenow="Math.round(railWidth)"
      tabindex="0"
      title="拖动调整宽度，双击复位"
      @pointerdown="startRailResize"
      @dblclick="resetRailWidth"
      @keydown.left.prevent="nudgeRail($event, 1)"
      @keydown.right.prevent="nudgeRail($event, -1)"
      @keydown.home.prevent="resetRailWidth"
    />

    <aside class="rail" :class="`rail--${railTab}`">
      <div class="rail-inner">
      <div class="rail-top">
        <div class="rail-tabs" role="tablist" aria-label="笔记页边" @keydown="onRailTabsKeydown">
          <button type="button" role="tab" aria-label="问笔记" title="问笔记" :aria-selected="railTab === 'chat'" :class="{ 'is-active': railTab === 'chat' }" @click="selectRailTab('chat')">
            <MessageCircle :size="14" /><span class="rail-tab-text">问笔记</span>
          </button>
          <button type="button" role="tab" aria-label="标注" title="标注" :aria-selected="railTab === 'notes'" :class="{ 'is-active': railTab === 'notes' }" @click="selectRailTab('notes')">
            <MessageSquareText :size="14" /><span class="rail-tab-text">标注</span><span v-if="annotations.length" class="rail-tab-count">{{ annotations.length }}</span>
          </button>
          <button type="button" role="tab" aria-label="出处" title="出处" :aria-selected="railTab === 'citations'" :class="{ 'is-active': railTab === 'citations' }" @click="selectRailTab('citations')">
            <Quote :size="14" /><span class="rail-tab-text">出处</span><span v-if="noteCitations.length" class="rail-tab-count">{{ noteCitations.length }}</span>
          </button>
          <button type="button" role="tab" aria-label="拓展" title="知识拓展" :aria-selected="railTab === 'expand'" :class="{ 'is-active': railTab === 'expand' }" @click="selectRailTab('expand')">
            <GitBranch :size="14" /><span class="rail-tab-text">拓展</span>
          </button>
          <button type="button" role="tab" aria-label="关联" title="关联" :aria-selected="railTab === 'links'" :class="{ 'is-active': railTab === 'links' }" @click="selectRailTab('links')">
            <Link2 :size="14" /><span class="rail-tab-text">关联</span>
          </button>
          <button type="button" role="tab" aria-label="信息" title="信息" :aria-selected="railTab === 'info'" :class="{ 'is-active': railTab === 'info' }" @click="selectRailTab('info')">
            <Info :size="14" /><span class="rail-tab-text">信息</span>
          </button>
          <button v-if="browserUrl" type="button" role="tab" aria-label="浏览" title="内置浏览器" :aria-selected="railTab === 'browser'" :class="{ 'is-active': railTab === 'browser' }" @click="selectRailTab('browser')">
            <Globe :size="14" /><span class="rail-tab-text">浏览</span>
          </button>
          <button v-if="tocItems.length" type="button" role="tab" aria-label="目录" title="目录" :aria-selected="railTab === 'toc'" :class="{ 'is-active': railTab === 'toc' }" @click="selectRailTab('toc')">
            <List :size="14" /><span class="rail-tab-text">目录</span><span class="rail-tab-count">{{ tocItems.length }}</span>
          </button>
        </div>
        <div
          class="rail-chat-tools"
          :class="{ 'is-visible': railTab === 'chat' && note }"
          :aria-hidden="railTab !== 'chat' || !note"
          :inert="railTab !== 'chat' || !note"
        >
          <span class="rail-chat-mode" :title="chatPanelRef?.chatModeLabel">{{ chatPanelRef?.chatModeLabel }}</span>
          <div class="chat-head-actions">
            <button
              type="button"
              title="历史对话"
              aria-label="历史对话"
              :class="{ 'is-active': chatPanelRef?.showHistory }"
              @click="chatPanelRef?.toggleHistory()"
            >
              <History :size="14" />
            </button>
            <button
              type="button"
              title="新对话"
              aria-label="新对话"
              :disabled="chatPanelRef?.sending"
              @click="chatPanelRef?.newThread()"
            >
              <Plus :size="15" />
            </button>
          </div>
        </div>
      </div>

      <div
        ref="railBody"
        class="rail-body"
        :class="{ 'is-anno-margin': railTab === 'notes', 'is-chat': railTab === 'chat', 'is-browser': railTab === 'browser', 'is-expand': railTab === 'expand' }"
      >
        <BrowserPanel
          v-show="railTab === 'browser'"
          :url="browserUrl"
          :active="railTab === 'browser' && !railCollapsed"
          @close="onBrowserClose"
        />

        <NoteChatPanel
          v-if="note"
          v-show="railTab === 'chat'"
          ref="chatPanelRef"
          :open="railTab === 'chat'"
          :note-id="note.id"
          :note-title="note.title"
          :preserve-thread="Boolean(route.query.cite)"
          @open-citation="openChatCitation"
          @open-link="openInBrowser"
        />

        <section v-if="railTab === 'citations'" class="rail-panel" role="tabpanel" aria-label="出处">
          <div v-if="noteCitations.length" class="rail-cite-toolbar">
            <span>{{ noteCitations.length }} 条出处<template v-if="pendingCitationCount"> · {{ pendingCitationCount }} 条待补原文</template></span>
            <span class="rail-cite-tools">
              <button type="button" class="rail-cite-action" :disabled="citeBatchRunning || Boolean(citeFillingId)" @click="beginCiteAdd">加出处</button>
              <button type="button" class="rail-cite-action" :disabled="citeRunning || Boolean(citeFillingId) || citeBatchRunning" @click="startCite">
                <LoaderCircle v-if="citeRunning" :size="12" class="rail-fact-spin" />
                {{ citeRunning ? '正在找…' : noteCitations.length ? '重新找出处' : '找出处' }}
              </button>
            </span>
          </div>
          <div v-if="citeBatchCount" class="rail-cite-batch">
            <div class="rail-cite-batch-row">
              <button
                type="button"
                class="rail-cite-batch-action"
                data-cite-batch-button
                :disabled="citeBatchRunning || citeRunning || Boolean(citeFillingId)"
                @click="fillAllCandidates"
              >
                <LoaderCircle v-if="citeBatchRunning" :size="12" class="rail-fact-spin" />
                {{ citeBatchRunning ? `AI 补齐 ${citeBatchDone}/${citeBatchTotal}…` : `AI 补齐候选 ${citeBatchCount}` }}
              </button>
              <label v-if="!citeBatchRunning" class="rail-cite-budget" title="跑到上限后不再开始下一条；单条可能略超">
                预算 ¥<input v-model.number="citeBatchBudget" data-cite-batch-budget type="number" min="0" step="0.01" inputmode="decimal" aria-label="本次批量预算上限（元）" />
              </label>
              <template v-else>
                <span class="rail-cite-batch-cap">上限 ¥{{ formatBudget(citeBatchBudget) }}</span>
                <button type="button" class="rail-cite-batch-stop" data-cite-batch-stop :disabled="citeBatchStopping" @click="stopCiteBatch">
                  {{ citeBatchStopping ? '停止中…' : '停止' }}
                </button>
              </template>
            </div>
            <ul v-if="citeBatchFailures.length" class="rail-cite-batch-failures">
              <li v-for="(failure, index) in citeBatchFailures.slice(0, 3)" :key="`${index}-${failure.quote}`">
                <span>{{ failure.quote }}</span>
                <em>{{ failure.reason }}</em>
              </li>
              <li v-if="citeBatchFailures.length > 3" class="rail-cite-batch-more">另有 {{ citeBatchFailures.length - 3 }} 条失败，可单条重试</li>
            </ul>
          </div>
          <p v-if="pendingCitationCount && !citeAdding" class="rail-cite-hint">{{ citationHint }}</p>
          <p v-if="citeNotice" class="rail-cite-notice">{{ citeNotice }}</p>
          <div v-if="citeAdding" class="rail-cite-add" @keydown.esc.prevent="cancelCiteAdd">
            <label>笔记原句<textarea v-model="citeForm.noteQuote" placeholder="从正文复制一句话…"></textarea></label>
            <label>书名<input v-model="citeForm.workTitle" placeholder="例如《三国志》" /></label>
            <label>来源链接<input v-model="citeForm.url" placeholder="可选，打开原文的链接" /></label>
            <label>史料原文<textarea v-model="citeForm.originalText" placeholder="可选；填了就标为有原文"></textarea></label>
            <div class="rail-cite-edit-actions">
              <button type="button" class="rail-cite-save" :disabled="!citeForm.noteQuote.trim() || !citeForm.workTitle.trim()" @click="saveCiteAdd">保存出处</button>
              <button type="button" @click="cancelCiteAdd">取消</button>
            </div>
          </div>
          <p v-if="citeError" class="rail-fact-error">{{ citeError }}</p>
          <div v-if="noteCitations.length" class="rail-cite-list">
            <article v-for="citation in noteCitations" :key="citation.id" class="rail-cite-row">
              <p class="rail-cite-note">{{ citation.noteQuote }}</p>
              <div class="rail-cite-source">
                <b>{{ citationWorkLabel(citation.workTitle) || '出处待定' }}</b>
                <span v-if="citation.author">{{ citation.author }}</span>
                <span v-if="citation.volume">{{ citation.volume }}</span>
                <span v-if="citation.page">{{ citation.page }}</span>
                <span v-if="citationQualityLabel(citation.url, citation.provider, citation.status)" class="rail-cite-quality">{{ citationQualityLabel(citation.url, citation.provider, citation.status) }}</span>
                <em class="rail-cite-state" :class="citation.status === 'found' ? 'is-found' : 'is-pending'">
                  {{ citation.status === 'found' ? '已找到' : '待补原文' }}
                </em>
              </div>
              <span v-if="citeEditingId !== citation.id && citeDeletingId !== citation.id" class="rail-cite-actions">
                <button
                  v-if="citation.status === 'candidate' && citationQualityLabel(citation.url, citation.provider) !== '目录'"
                  type="button"
                  :disabled="Boolean(citeFillingId) || citeBatchRunning"
                  :title="citation.provider === 'local-search' ? '从本地全文库补原文' : citation.url ? '从链接抓取原文' : '先联网检索来源，再抓取原文'"
                  @click="fillCitationOriginal(citation)"
                >
                  <LoaderCircle v-if="citeFillingId === citation.id" :size="12" class="rail-fact-spin" />
                  {{ citeFillingId === citation.id ? 'AI 找原文…' : citation.provider === 'local-search' || citation.url ? 'AI 补原文' : 'AI 找来源' }}
                </button>
                <button v-if="citation.status === 'candidate'" type="button" :data-cite-edit="citation.id" :disabled="Boolean(citeFillingId) || citeBatchRunning" @click="beginCitationEdit(citation)">手动补原文</button>
                <button v-else-if="citation.originalText" type="button" :data-cite-edit="citation.id" :disabled="Boolean(citeFillingId) || citeBatchRunning" @click="beginCitationEdit(citation)">改原文</button>
                <button v-if="citation.url" type="button" @click="openCitation(citation)">打开来源 ↗</button>
                <MapPanelLauncher v-if="historyNote" :note-id="citation.noteId" compact label="地图" title="按这篇笔记保存的年代/地点打开地图" />
                <button type="button" class="rail-cite-delete" :data-cite-delete="citation.id" :disabled="Boolean(citeFillingId) || citeBatchRunning" @click="requestDeleteCitation(citation)">删除</button>
              </span>
              <div v-if="citeDeletingId === citation.id" class="rail-cite-confirm">
                <span>删除这条出处？</span>
                <button type="button" class="rail-cite-confirm-delete" @click="deleteCitation(citation)">删除</button>
                <button type="button" @click="cancelDeleteCitation">取消</button>
              </div>
              <div v-if="citeEditingId === citation.id" class="rail-cite-edit">
                <textarea
                  v-model="citeDraft"
                  placeholder="从来源复制原文，粘贴到这里…"
                  @keydown.esc.prevent="cancelCitationEdit"
                  @keydown.ctrl.enter.prevent="saveCitationOriginal(citation)"
                  @keydown.meta.enter.prevent="saveCitationOriginal(citation)"
                ></textarea>
                <div class="rail-cite-edit-actions">
                  <button type="button" class="rail-cite-save" :disabled="!citeDraft.trim()" @click="saveCitationOriginal(citation)">保存原文</button>
                  <button type="button" @click="cancelCitationEdit">取消</button>
                </div>
              </div>
              <div v-else-if="citation.originalText" class="rail-cite-original-wrap">
                <p
                  class="rail-cite-original"
                  :class="{ 'is-collapsed': isCiteOriginalOverflowing(citation.id) && !isCiteExpanded(citation.id) }"
                >{{ toSimplified(citation.originalText) }}</p>
                <p
                  :ref="(el) => setCiteOriginalProbe(citation.id, el)"
                  class="rail-cite-original is-probe"
                  aria-hidden="true"
                >{{ toSimplified(citation.originalText) }}</p>
                <button
                  v-if="isCiteOriginalOverflowing(citation.id)"
                  type="button"
                  class="rail-cite-expand"
                  :data-cite-expand="citation.id"
                  :aria-expanded="isCiteExpanded(citation.id)"
                  @click="toggleCiteOriginal(citation.id)"
                >{{ isCiteExpanded(citation.id) ? '收起原文' : '展开原文' }}</button>
              </div>
            </article>
          </div>
          <div v-else-if="!citeAdding" class="rail-cite-empty">
            <div class="rail-cite-empty-head">
              <BookOpen :size="15" />
              <div>
                <b>还没有出处</b>
                <p>找出正文里的人物、事件和引文，关联到书名和原文。</p>
              </div>
            </div>
            <div class="rail-cite-empty-actions">
              <button type="button" class="rail-cite-primary" :disabled="citeRunning" @click="startCite">
                <LoaderCircle v-if="citeRunning" :size="12" class="rail-fact-spin" />
                <Sparkles v-else :size="12" />
                {{ citeRunning ? '正在找…' : '找出处' }}
              </button>
              <button type="button" class="rail-cite-manual" :disabled="citeRunning" @click="beginCiteAdd">手动加一条</button>
            </div>
            <p class="rail-cite-empty-note">先读文末史源清单；没有清单时再检索，可能产生模型用量。</p>
          </div>
        </section>

        <section v-else-if="railTab === 'facts'" class="rail-panel" role="tabpanel" aria-label="事实">
          <div class="rail-fact-toolbar">
            <span>{{ verifiedFactCount }} 有证据 · {{ attentionFactCount }} 需关注</span>
            <span class="rail-fact-tools">
              <button type="button" :class="{ 'is-active': factFilter === 'attention' }" @click="factFilter = factFilter === 'attention' ? 'all' : 'attention'">
                {{ factFilter === 'attention' ? '全部事实' : '只看需关注' }}
              </button>
              <button type="button" class="rail-fact-add" :disabled="traceStarting || traceRunning" @click="startNoteTrace">
                <LoaderCircle v-if="traceStarting" :size="12" class="rail-fact-spin" />
                <Sparkles v-else :size="12" />
                {{ traceStarting ? '创建中' : traceRunning ? '溯源中' : '跑溯源' }}
              </button>
            </span>
          </div>
          <p v-if="factLocateError" class="fact-locate-note is-error">{{ factLocateError }}</p>
          <p v-if="traceError && !traceTaskId" class="rail-fact-error">{{ traceError }}</p>

          <div v-if="traceTaskId" class="rail-trace-card" :class="{ 'is-running': traceRunning, 'is-error': traceJob?.status === 'error', 'is-success': traceJob?.status === 'success' }">
            <div class="rail-trace-head">
              <b>溯源任务</b>
              <span>{{ traceStatusText }}</span>
            </div>
            <div v-if="traceRunning" class="rail-trace-progress"><i :style="{ width: `${traceJob?.progress ?? 0}%` }" /></div>
            <p v-if="traceRunning">正在{{ traceJob?.currentStep || '准备' }} · {{ traceJob?.progress ?? 0 }}%</p>
            <p v-else-if="traceNotice">{{ traceNotice }}</p>
            <p v-else-if="traceError" class="rail-fact-error">{{ traceError }}</p>
            <div class="rail-trace-actions">
              <button type="button" class="btn" @click="openTraceTask">查看任务</button>
              <button v-if="traceRunning" type="button" class="btn" @click="cancelTrace">取消</button>
              <button v-else type="button" class="btn" :disabled="traceStarting" @click="startNoteTrace">再跑一次</button>
            </div>
          </div>

          <div v-if="railFacts.length" class="rail-fact-list">
            <article
              v-for="fact in railFacts"
              :key="fact.id"
              :data-fact="fact.id"
              class="rail-fact-row"
              :class="factStatusClass(fact)"
              role="button"
              tabindex="0"
              @click="openFactDetail(fact.id)"
              @keydown.enter="openFactDetail(fact.id)"
              @keydown.space.prevent="openFactDetail(fact.id)"
            >
              <div class="rail-fact-top">
                <span v-if="fact.domain === 'history' && railShowsDomain" class="rail-fact-domain">历史</span>
                <span class="rail-fact-top-actions">
                  <button type="button" class="rail-fact-locate" title="在正文里定位" aria-label="在正文里定位" @click.stop="locateFact(fact)">
                    <Crosshair :size="13" />
                  </button>
                  <ChevronRight :size="13" class="rail-fact-arrow" aria-hidden="true" />
                </span>
              </div>
              <p class="rail-fact-text">{{ fact.text }}</p>
              <div class="rail-fact-meta">
                <span v-if="factRailState(fact)" class="rail-fact-state" :class="factStatusClass(fact)">
                  <i aria-hidden="true"></i>{{ factRailState(fact) }}
                </span>
                <span v-if="factRailState(fact)" class="rail-fact-sep" aria-hidden="true">·</span>
                <span>{{ factSourceSummary(fact) }}</span>
                <span v-if="fact.related.length">· {{ fact.related.length }} 个关联</span>
              </div>
            </article>
          </div>
          <div v-else-if="!traceTaskId" class="rail-fact-empty">
            <Sparkles :size="18" />
            <strong>{{ facts.length ? '没有需要关注的事实' : '这篇笔记还没有事实' }}</strong>
            <p v-if="facts.length">切回全部事实，或再跑一次溯源。</p>
            <p v-else>跑一次溯源：从正文抽取可核查主张，联网核对后把事实和来源写入这里。</p>
            <button v-if="facts.length" type="button" class="btn" @click="factFilter = 'all'">查看全部事实</button>
            <button v-else type="button" class="btn btn-primary" :disabled="traceStarting" @click="startNoteTrace">
              <LoaderCircle v-if="traceStarting" :size="12" class="rail-fact-spin" />
              {{ traceStarting ? '正在创建…' : '跑溯源' }}
            </button>
            <p class="rail-fact-empty-note">会调用模型和联网检索，产生用量；不会重写笔记正文。</p>
          </div>
        </section>

        <section v-else-if="railTab === 'notes'" class="rail-panel rail-anno-panel" role="tabpanel" aria-label="标注">
          <div class="rail-anno-head">
            <b>标注</b>
            <span>{{ validAnnotations.length }} 处</span>
          </div>
          <div class="rail-anno-filters" role="group" aria-label="筛选标注">
            <button
              v-for="filter in railAnnoFilters"
              :key="filter.key"
              type="button"
              class="rail-anno-filter"
              :aria-pressed="railAnnoFilter === filter.key"
              @click="railAnnoFilter = filter.key"
            >
              {{ filter.label }} <span>{{ filter.count }}</span>
            </button>
          </div>
          <div ref="railAnnoScroll" class="rail-anno-scroll">
            <div class="anno-list">
              <div v-if="pendingSegments.length && !floatingAnno" class="anno-rail-draft">
                <AnnotationComposer
                  :quote="pendingQuote"
                  :color="pendingColor"
                  :style="pendingStyle"
                  :body="pendingBody"
                  :status="annotationSaveState"
                  :deletable="Boolean(pendingSavedId)"
                  @color="setPendingColor"
                  @style="setPendingStyle"
                  @body="setPendingBody"
                  @cancel="finishAnnotationComposer"
                  @delete="deleteComposerAnnotation"
                />
              </div>
              <AnnotationCard
                v-for="item in railAnnotations"
                :key="item.annotation.id"
                :annotation="item.annotation"
                :index="item.index"
                :time="formatTime(item.annotation.createdAt)"
                :active="activeAnnotationId === item.annotation.id"
                :editing="editingAnnotationId === item.annotation.id"
                :draft-body="editingBody"
                :draft-color="editingColor"
                :draft-style="editingStyle"
                :status="annotationSaveState"
                @select="selectAnnotation(item.annotation)"
                @locate="locateAnnotation(item.annotation)"
                @edit="editAnnotation(item.annotation)"
                @remove="removeAnnotation(item.annotation.id)"
                @body="setEditingBody"
                @color="setEditingColor"
                @style="setEditingStyle"
                @finish="finishAnnotationComposer"
              />
              <div
                v-if="!railAnnotations.length && !(pendingSegments.length && !floatingAnno)"
                class="rail-empty"
              >
                {{ railAnnoFilter === 'all' ? '这篇笔记还没有标注。选中正文里的一句话开始。' : '这个筛选下还没有标注。' }}
              </div>
            </div>
            <div v-if="orphans.length || relocateError || relocateNotice" class="rail-orphans">
              <div v-if="orphans.length" class="anno-orphan-head">
                <span>锚点失效 {{ orphans.length }} 条</span>
                <button type="button" :disabled="relocating" @click="relocateOrphans">{{ relocating ? '正在匹配' : '尝试重新定位' }}</button>
              </div>
              <p v-if="relocateError" class="anno-relocate-note is-error">{{ relocateError }}</p>
              <p v-else-if="relocateNotice" class="anno-relocate-note">{{ relocateNotice }}</p>
              <div v-for="anno in orphans" :key="anno.id" class="anno is-orphan" :data-anno="anno.id">
                <div class="anno-top">
                  <span class="anno-kind">锚点失效</span>
                  <span class="anno-time">{{ formatTime(anno.createdAt) }}</span>
                </div>
                <div class="anno-q">{{ anno.quote }}</div>
                <div v-if="anno.body" class="anno-b">{{ anno.body }}</div>
                <div class="anno-foot">
                  <template v-if="orphanDeleteId === anno.id">
                    <span class="anno-confirm-q">删除这条失效标注？</span>
                    <span class="anno-actions" aria-live="polite">
                      <button type="button" @click.stop="cancelOrphanDelete">取消</button>
                      <button type="button" class="danger is-confirm" @click.stop="confirmOrphanDelete(anno.id)">确认删除</button>
                    </span>
                  </template>
                  <span v-else class="anno-actions">
                    <button type="button" class="danger" @click.stop="armOrphanDelete(anno.id)">删除</button>
                  </span>
                </div>
              </div>
            </div>
          </div>
        </section>

        <section v-else-if="railTab === 'links'" class="rail-panel" role="tabpanel" aria-label="关联">
          <p class="rail-panel-hint">标签、人物与相关笔记连成这张局部图；点节点可跳转。</p>
          <RelationGraph v-if="note" :notes="library.notes" :note-id="note.id" />
        </section>

        <section v-else-if="railTab === 'expand' && note" class="rail-panel expand-rail-panel" role="tabpanel" aria-label="拓展">
          <NoteExpandPanel
            :note-id="note.id"
            :note-path="note.relPath"
            :note-title="note.title"
            :seed="expandSeed"
            @open="openExpandedNote"
            @source="openExpandSource"
            @removed="onExpandRemoved"
            @renamed="onExpandRenamed"
          />
        </section>

        <section v-else-if="railTab === 'toc'" class="rail-panel" role="tabpanel" aria-label="目录">
          <p class="rail-panel-hint">按小节跳转；当前小节会高亮。</p>
          <nav class="rail-toc">
            <button
              v-for="item in tocItems"
              :key="item.index"
              type="button"
              :class="{ 'is-active': tocActive === item.index }"
              @click="scrollToSection(item.index)"
            >
              <span class="toc-n">{{ String(item.index + 1).padStart(2, '0') }}</span>{{ item.heading }}
            </button>
          </nav>
        </section>

        <section v-else-if="railTab === 'info'" class="rail-panel" role="tabpanel" aria-label="信息">
          <section v-if="artifact" class="rail-info-block">
            <div class="rail-info-head"><b>来源</b></div>
            <p class="rail-source-meta">
              <span class="rail-source-platform">{{ artifact.source?.label || artifact.source?.kind || '来源' }}</span>
              <span v-if="artifact.source?.author" class="rail-source-sep">·</span>
              <span v-if="artifact.source?.author">{{ artifact.source.author }}</span>
              <span v-if="artifact.source?.publishedAt" class="rail-source-sep">·</span>
              <span v-if="artifact.source?.publishedAt">{{ artifact.source.publishedAt }}</span>
            </p>
            <p v-if="sourceTitle" class="rail-source-title" :title="sourceTitle">{{ sourceTitle }}</p>
            <div v-if="!noteActiveJob" class="rail-regenerate">
              <template v-if="quickResetUrl && noteJobOutcome !== 'success'">
                <div class="rail-regenerate-row">
                  <span class="rail-regenerate-label">引擎</span>
                  <div class="rail-engine-switch" role="group" aria-label="重新生成引擎">
                    <button
                      v-for="engine in quickResetEngines"
                      :key="engine.id"
                      type="button"
                      class="rail-engine-option"
                      :class="{ 'is-active': quickResetEngine === engine.id }"
                      :aria-pressed="quickResetEngine === engine.id"
                      :title="engine.description"
                      :disabled="quickResetBusy || visualRerunBusy"
                      @click="chooseQuickResetEngine(engine.id)"
                    >
                      {{ engine.name }}
                    </button>
                  </div>
                </div>
              </template>
              <label class="rail-regenerate-field">
                <span class="rail-regenerate-label">版式</span>
                <select
                  class="rail-visual-skill-select"
                  :value="quickResetVisualMode"
                  :disabled="quickResetBusy || visualRerunBusy"
                  aria-label="本次重跑的视觉模式"
                  title="只作用于「只重跑」按钮"
                  @change="chooseQuickResetVisualMode(($event.target as HTMLSelectElement).value)"
                >
                  <option value="">跟随默认（{{ quickResetDefaultVisualModeLabel }}）</option>
                  <option value="layout">整篇阅读版式</option>
                  <option value="legacy">旧视觉 Skill / 配图</option>
                </select>
              </label>
              <label v-if="quickResetVisualMode !== 'layout'" class="rail-regenerate-field">
                <span class="rail-regenerate-label">视觉</span>
                <select
                  class="rail-visual-skill-select"
                  :value="quickResetVisualSkill"
                  :disabled="quickResetBusy || visualRerunBusy || quickResetVisualSkillsBusy"
                  aria-label="本次重跑的视觉 Skill"
                  title="只作用于本次重跑"
                  @change="chooseQuickResetVisualSkill(($event.target as HTMLSelectElement).value)"
                >
                  <option value="">沿用默认（{{ quickResetDefaultVisualSkillLabel }}）</option>
                  <option v-for="skill in quickResetVisualSkillOptions" :key="skill.id" :value="skill.id">
                    {{ skill.name }} · {{ skill.runtime }}
                  </option>
                </select>
              </label>
            </div>
            <div class="rail-actions">
              <button v-if="noteSourceUrl" type="button" class="rail-action is-primary" @click="openSourceVideo">
                <Play v-if="biliVideo" :size="12" />
                <ExternalLink v-else :size="12" />
                {{ biliVideo ? '在应用内看原视频' : `打开${sourceLinkLabel}` }}
              </button>
              <button v-if="artifact.run && !noteActiveJob" type="button" class="rail-action" @click="openArtifact">
                <ArrowUpRight :size="12" /> 制作记录
              </button>
              <button
                v-if="!noteActiveJob"
                type="button"
                class="rail-action"
                :disabled="visualRerunBusy || quickResetBusy"
                :title="quickResetEffectiveVisualMode === 'layout'
                  ? '只重跑整篇版式（正文不变）'
                  : `只重跑配图（正文不变）：${quickResetVisualSkillLabel}`"
                @click="startVisualRerun"
              >
                <LoaderCircle v-if="visualRerunBusy" :size="12" class="prod-spin" />
                <BookOpen v-else-if="quickResetEffectiveVisualMode === 'layout'" :size="12" />
                <Sparkles v-else :size="12" />
                {{
                  visualRerunBusy
                    ? (quickResetEffectiveVisualMode === 'layout' ? '重跑版式中…' : '重跑配图中…')
                    : (quickResetEffectiveVisualMode === 'layout' ? '只重跑版式' : '只重跑配图')
                }}
              </button>
              <template v-if="noteActiveJob">
                <button
                  type="button"
                  class="rail-action is-primary rail-job-progress"
                  :title="`${noteActiveJob.currentStep || '正在重制'} · 点击打开制作记录`"
                  @click="openNoteJob"
                >
                  <LoaderCircle :size="12" class="prod-spin" />
                  {{ noteActiveJob.status === 'queued' ? '排队中' : `${noteActiveJob.progress}%` }}
                </button>
                <button type="button" class="rail-action" :disabled="noteJobBusy" @click="stopNoteJob">
                  {{ noteJobBusy ? '正在停止…' : '停止' }}
                </button>
              </template>
              <button
                v-else-if="noteJobOutcome === 'success'"
                type="button"
                class="rail-action rail-job-done"
                disabled
                title="重制完成，正文已刷新"
              >
                <Check :size="12" /> 已刷新
              </button>
              <button
                v-else-if="quickResetUrl"
                type="button"
                class="rail-action"
                :disabled="quickResetBusy"
                :title="`按快速制作重跑：${quickResetRunHint}`"
                @click="startQuickReset"
              >
                <LoaderCircle v-if="quickResetBusy" :size="12" class="prod-spin" />
                <RotateCcw v-else :size="12" />
                {{ quickResetBusy ? '准备中…' : '重新生成' }}
              </button>
            </div>
            <p v-if="visualRerunNotice" class="rail-panel-hint">{{ visualRerunNotice }}</p>
            <p v-if="visualRerunError" class="rail-note-error" :title="visualRerunError">
              <span class="rail-note-error-text">{{ visualRerunError }}</span>
              <button type="button" class="rail-note-error-dismiss" aria-label="关闭视觉重跑失败提示" @click="dismissVisualRerunError">
                <X :size="11" />
              </button>
            </p>
            <p v-if="quickResetError" class="rail-note-error" :title="quickResetError">
              <span class="rail-note-error-text">{{ quickResetErrorMessage }}</span>
              <button type="button" class="rail-note-error-dismiss" aria-label="关闭失败提示" @click="dismissQuickResetError">
                <X :size="11" />
              </button>
            </p>
          </section>

          <section v-if="artifact || duplicateNotes.length" class="rail-info-block rail-version-block">
            <div class="rail-info-head">
              <b>版本</b>
              <span v-if="versionRows.length" class="rail-info-scope">{{ versionRows.length }} 个</span>
            </div>
            <div v-if="duplicateNotes.length" class="rail-version-duplicates">
              <b>{{ duplicateNotes.length }} 篇同源旧稿还未收敛</b>
              <p>收敛后只保留当前笔记；旧稿会先存入版本历史，再移入回收站。</p>
              <ul>
                <li v-for="duplicate in duplicateNotes.slice(0, 4)" :key="duplicate.relPath" :title="duplicate.relPath">
                  <span>{{ duplicate.relPath }}</span>
                  <em>{{ duplicate.chars.toLocaleString('zh-CN') }} 字</em>
                  <i v-if="duplicate.annotationCount">{{ duplicate.annotationCount }} 条标注</i>
                </li>
              </ul>
              <p v-if="duplicateNotes.length > 4" class="rail-version-more">另有 {{ duplicateNotes.length - 4 }} 篇未展开。</p>
              <p v-if="duplicateNotes.some((item) => item.noteId !== note?.id && item.annotationCount)" class="rail-version-guard">
                带标注的旧稿不会自动删除，需要先手动合并。
              </p>
              <button type="button" class="rail-action" :disabled="consolidatingVersions" @click="consolidateDuplicateNotes">
                {{ consolidatingVersions ? '正在收敛…' : '收敛到版本' }}
              </button>
            </div>
            <p v-if="consolidateMessage" class="rail-version-success">{{ consolidateMessage }}</p>
            <p v-if="consolidateError" class="prod-error-box" style="margin: 8px 0">{{ consolidateError }}</p>
            <button
              v-for="version in versionRows"
              :key="version.id"
              type="button"
              class="rail-version-row"
              :class="{ 'is-selected': selectedVersionId === version.id, 'is-previewed': versionPreview?.version.id === version.id, 'is-sibling': !version.isCurrent, 'is-live': version.live }"
              :aria-pressed="selectedVersionId === version.id"
              @click="selectRailVersion(version)"
            >
              <span class="rail-version-line">
                <span class="rail-version-title"><b>{{ version.label }}</b><em v-if="version.live" class="rail-version-current">当前</em></span>
              <span class="rail-version-time">
                <LoaderCircle v-if="versionBodyLoading && selectedVersionId === version.id" :size="10" class="prod-spin" aria-hidden="true" />
                {{ versionBodyLoading && selectedVersionId === version.id ? '读取中' : formatTime(version.createdAt) }}
              </span>
              </span>
              <span class="rail-version-reason">{{ version.reason || (version.kind === 'manual' ? '自动备份' : '生成稿') }}</span>
              <span v-if="version.note" class="rail-version-note">{{ version.note }}</span>
            </button>
            <p v-if="artifact && !noteVersions.length" class="rail-panel-hint">还没有可切换的历史版本；重跑这个来源会自动生成新版本。</p>
            <div v-if="selectedVersion && !selectedVersion.live" class="rail-version-memo">
              <label for="versionMemo">这一版为什么产生</label>
              <textarea id="versionMemo" v-model="versionNoteDraft" rows="2" maxlength="500" placeholder="例如：测试新提示词 / 去掉速览 / 校对改动" @blur="saveVersionNote" @keydown.ctrl.enter.prevent="saveVersionNote" />
              <span class="rail-version-memo-state">{{ versionNoteSaving ? '保存中…' : versionNoteSaved ? '已保存' : '失焦或 Ctrl+Enter 保存' }}</span>
            </div>
            <p v-if="versionsError" class="prod-error-box" style="margin: 8px 0 0">{{ versionsError }}</p>
          </section>

          <section class="rail-info-block">
            <div class="rail-info-head">
              <b>文件</b>
              <span v-if="relativePath.dir" class="rail-info-scope">{{ relativePath.dir }}</span>
            </div>
            <div class="rail-file-row">
              <span class="rail-file-path" :title="note?.path">{{ relativePath.name }}</span>
              <button
                type="button"
                class="rail-copy"
                :class="{ 'is-copied': pathCopied }"
                :aria-label="pathCopied ? '已复制完整路径' : '复制完整路径'"
                :title="pathCopied ? '已复制' : '复制完整路径'"
                @click="copyPath"
              >
                <Check v-if="pathCopied" :size="13" />
                <Copy v-else :size="13" />
              </button>
            </div>
            <p v-if="note?.date" class="rail-file-meta">{{ note.date }} 入库</p>
          </section>

          <p v-if="!artifact" class="rail-panel-hint">这篇笔记没有关联的制作来源。</p>
        </section>
      </div>
      </div>
    </aside>

    <div
      v-if="isRailOverlay && !railCollapsed"
      class="rail-scrim"
      aria-hidden="true"
      @click="toggleRail"
    />

    <div
      v-if="floatingAnno"
      ref="floatingEl"
      :key="`${floatingStage}:${floatingAnnoId}:${pendingBlockId}`"
      class="anno-floating"
      :class="{ 'is-toolbar': floatingStage === 'toolbar' }"
      :style="floatingStyle"
      @pointerdown.stop
      @click.stop
    >
      <div
        v-if="floatingStage === 'toolbar'"
        class="anno-selection-toolbar"
        @mousedown.prevent
      >
        <div class="anno-tool-split">
          <button
            type="button"
            class="anno-tool-primary"
            :title="`${annotationStyleLabel(pendingStyle)} · ${annotationColorLabel(pendingColor)}`"
            :aria-label="`${annotationStyleLabel(pendingStyle)}，${annotationColorLabel(pendingColor)}`"
            @click="quickHighlight(pendingColor, pendingStyle)"
          >
            <component :is="pendingStyle === 'highlighter' ? Highlighter : Underline" :size="13" :class="`is-${pendingColor}`" />
            {{ annotationStyleLabel(pendingStyle) }}
          </button>
          <button
            type="button"
            class="anno-tool-caret"
            aria-label="选择样式与颜色"
            title="样式与颜色"
            :aria-expanded="toolMenuOpen"
            @click="toolMenuOpen = !toolMenuOpen"
          >
            <ChevronDown :size="12" />
          </button>
        </div>
        <span class="anno-selection-divider" aria-hidden="true"></span>
        <button type="button" class="anno-selection-note" title="写批注" @click="openFloatingComposer">
          <MessageSquareText :size="12" />写批注
        </button>
        <button type="button" class="anno-selection-note anno-selection-expand" title="就这段原文继续拓展" @click="branchFromSelection">
          <GitBranch :size="12" />拓展
        </button>
        <button type="button" class="anno-selection-close" aria-label="取消标注" title="取消（Esc）" @click="closeFloating">
          <X :size="12" />
        </button>
        <div v-if="toolMenuOpen" class="anno-tool-menu" :class="`is-${pendingColor}`" role="group" aria-label="样式与颜色">
          <div class="anno-style-switch anno-tool-styles" role="group" aria-label="标注样式">
            <button
              v-for="item in ANNOTATION_STYLES"
              :key="item.value"
              type="button"
              class="anno-style-option"
              :class="{ 'is-picked': pendingStyle === item.value }"
              :aria-pressed="pendingStyle === item.value"
              @click="pickToolStyle(item.value)"
            >
              <component :is="item.value === 'highlighter' ? Highlighter : Underline" :size="13" />
              {{ item.label }}
            </button>
          </div>
          <div class="anno-color-row anno-tool-colors" role="group" aria-label="标注颜色">
            <button
              v-for="item in ANNOTATION_COLORS"
              :key="item.value"
              type="button"
              class="anno-color"
              :class="[`is-${item.value}`, { 'is-picked': pendingColor === item.value }]"
              :aria-label="item.label"
              :aria-pressed="pendingColor === item.value"
              :title="item.label"
              @click="pickToolColor(item.value)"
            />
          </div>
          <button
            type="button"
            class="anno-tool-apply"
            @click="quickHighlight(pendingColor, pendingStyle)"
          >
            <span class="anno-tool-apply-dot" aria-hidden="true" />
            应用{{ annotationStyleLabel(pendingStyle) }}
          </button>
        </div>
      </div>
      <AnnotationComposer
        v-else-if="pendingSegments.length || editingAnnotationId"
        :quote="editingAnnotationId ? editingQuote : pendingQuote"
        :color="editingAnnotationId ? editingColor : pendingColor"
        :style="editingAnnotationId ? editingStyle : pendingStyle"
        :body="editingAnnotationId ? editingBody : pendingBody"
        :label="editingAnnotationId ? '编辑标注' : '标注'"
        :deletable="Boolean(editingAnnotationId) || Boolean(pendingSavedId)"
        :status="annotationSaveState"
        @color="editingAnnotationId ? setEditingColor($event) : setPendingColor($event)"
        @style="editingAnnotationId ? setEditingStyle($event) : setPendingStyle($event)"
        @body="editingAnnotationId ? setEditingBody($event) : setPendingBody($event)"
        @cancel="finishAnnotationComposer"
        @delete="deleteComposerAnnotation"
      />
    </div>

    <div
      v-if="viewerAnnotation && viewerAnnotationId"
      ref="viewerEl"
      class="anno-viewer-pop"
      :class="[`is-${normalizeAnnotationColor(viewerAnnotation.color)}`, `is-style-${normalizeAnnotationStyle(viewerAnnotation.style)}`]"
      :style="viewerStyle"
      role="dialog"
      aria-label="查看标注"
      @pointerdown.stop
      @click.stop
    >
      <div class="viewer-head">
        <span class="viewer-kicker">
          <MessageSquareText v-if="viewerAnnotation.body.trim()" :size="13" />
          <Highlighter v-else-if="viewerAnnotation.style === 'highlighter'" :size="13" />
          <Underline v-else :size="13" />
          {{ annotationKindLabel(viewerAnnotation) }}
          <span class="viewer-no">{{ pad(viewerIndex + 1) }}</span>
        </span>
        <button type="button" class="viewer-close" aria-label="关闭" title="关闭（Esc）" @click="closeViewer()">
          <X :size="13" />
        </button>
      </div>
      <AnnotationBody v-if="viewerAnnotation.body.trim()" :body="viewerAnnotation.body" class="viewer-body" />
      <p v-else class="viewer-quote">“{{ viewerAnnotation.quote }}”</p>
      <div class="viewer-foot">
        <button type="button" class="viewer-primary" @click="editFromViewer(viewerAnnotation)">
          <Pencil v-if="viewerAnnotation.body.trim()" :size="12" />
          <MessageSquareText v-else :size="12" />
          {{ viewerAnnotation.body.trim() ? '编辑' : '写批注' }}
        </button>
        <button
          type="button"
          class="viewer-danger"
          :class="{ 'is-confirm': viewerConfirmDelete }"
          @click="armViewerDelete"
        >
          <Trash2 :size="12" />
          {{ viewerConfirmDelete ? '确认删除？' : '删除' }}
        </button>
      </div>
    </div>

    <ProductionConflictDialog
      :open="Boolean(quickResetConflict)"
      :conflicts="quickResetConflict ? [quickResetConflict] : []"
      @choose="applyQuickResetConflict"
    />

  </div>
</template>
