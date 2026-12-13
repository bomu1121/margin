<script setup lang="ts">
import { computed, nextTick, onBeforeUnmount, onMounted, reactive, ref, watch } from 'vue'
import { useRouter } from 'vue-router'
import {
  AlertCircle,
  BookMarked,
  BookOpen,
  Check,
  ChevronDown,
  ChevronRight,
  FileText,
  FolderArchive,
  LibraryBig,
  LoaderCircle,
  RefreshCw,
  Search,
  Upload,
  X,
} from 'lucide-vue-next'

import * as api from '../lib/api'
import { toSimplified } from '../lib/t2s'
import type { NoteCitation, NoteMeta, Source } from '../types'

const router = useRouter()
const citations = ref<NoteCitation[]>([])
const sources = ref<Source[]>([])
const notes = ref<NoteMeta[]>([])
const loading = ref(false)
const error = ref('')
const query = ref('')
const expandedIds = ref<string[]>([])
const activeTab = ref<'citations' | 'local' | 'legacy'>('citations')
const statusFilter = ref<'all' | 'found' | 'pending'>('all')
const linkFilter = ref<'linked' | 'orphan'>('linked')
const activeGroup = ref('')
const activeSourceId = ref('')
const catalogSearch = ref<HTMLInputElement | null>(null)
const fileInput = ref<HTMLInputElement | null>(null)
const importTrigger = ref<HTMLButtonElement | null>(null)
const importDialog = ref<HTMLElement | null>(null)
const sourceContent = ref<HTMLElement | null>(null)
const draggingFile = ref(false)
let noticeTimer = 0
const importOpen = ref(false)
const importing = ref(false)
const importError = ref('')
const importNotice = ref('')
const importText = ref('')
const importFileLabel = ref('')
const importForm = reactive({ workTitle: '', sectionTitle: '', author: '', era: '' })

const noteById = computed(() => new Map(notes.value.map((note) => [note.id, note])))
const needle = computed(() => query.value.trim().toLowerCase())
const foundCount = computed(
  () => citations.value.filter((citation) => citation.status === 'found').length,
)
const pendingCount = computed(
  () => citations.value.filter((citation) => citation.status !== 'found').length,
)
const linkedCitationCount = computed(
  () => citations.value.filter((citation) => noteById.value.has(citation.noteId)).length,
)
const orphanCitationCount = computed(() => citations.value.length - linkedCitationCount.value)
const workCount = computed(
  () => new Set(citations.value.map((citation) => workKey(citation.workTitle))).size,
)

function noteTitle(id: string): string {
  return noteById.value.get(id)?.title ?? '未找到笔记'
}

function hasLinkedNote(id: string): boolean {
  return noteById.value.has(id)
}

function isLongOriginal(value: string): boolean {
  return [...(value || '').trim()].length > 140
}

function sameText(left: string, right: string): boolean {
  const normalize = (value: string) => toSimplified(value || '').replace(/[\s，。！？；：、,.!?;:「」『』“”‘’"'（）()《》〈〉…—]/g, '')
  return normalize(left) === normalize(right)
}

function showOriginal(item: NoteCitation): boolean {
  return Boolean(item.originalText) && !sameText(item.originalText, item.noteQuote)
}

function isExpanded(id: string): boolean {
  return expandedIds.value.includes(id)
}

function toggleOriginal(id: string): void {
  expandedIds.value = isExpanded(id)
    ? expandedIds.value.filter((item) => item !== id)
    : [...expandedIds.value, id]
}

function citationWorkLabel(value: string): string {
  const title = toSimplified((value || '').trim())
  if (!title) return '出处待定'
  if (title.includes('《')) return title
  return title.startsWith('《') ? title : `《${title}》`
}

const WORK_ALIASES: Record<string, string> = {
  三國志: '三国志',
  三國誌: '三国志',
  後漢書: '后汉书',
  後汉書: '后汉书',
  宋書: '宋书',
  魏書: '魏书',
  晉書: '晋书',
  資治通鑑: '资治通鉴',
  資治通鉴: '资治通鉴',
  资治通鑑: '资治通鉴',
  通鑑紀事本末: '通鉴纪事本末',
  通鑑纪事本末: '通鉴纪事本末',
  通鉴紀事本末: '通鉴纪事本末',
}

function workKey(value: string): string {
  let title = (value || '').trim()
  title = title.replace(/（[^）]*待补原文[^）]*）/g, '').trim()
  if (title.startsWith('《')) {
    const book = title.match(/^《([^》]+)》/)
    title = book ? book[1] : title.replace(/^《/, '')
  } else if (!title.includes('《')) {
    title = title.replace(/》+$/, '')
  }
  title = title.trim()
  if (!title) return '出处待定'
  return WORK_ALIASES[title] ?? title
}

const filteredCitations = computed(() => {
  return citations.value.filter((citation) => {
    const linked = hasLinkedNote(citation.noteId)
    if (linkFilter.value === 'linked' && !linked) return false
    if (linkFilter.value === 'orphan' && linked) return false
    if (!needle.value) return true
    return [
      citation.workTitle,
      citation.sectionTitle,
      citation.noteQuote,
      citation.originalText,
      citation.author,
      citation.volume,
      citation.page,
      noteTitle(citation.noteId),
    ]
      .join(' ')
      .toLowerCase()
      .includes(needle.value)
  })
})

const citationGroups = computed(() => {
  const groups = new Map<string, { work: string; items: NoteCitation[] }>()
  for (const citation of filteredCitations.value) {
    const work = workKey(citation.workTitle)
    const group = groups.get(work) ?? { work, items: [] }
    group.items.push(citation)
    groups.set(work, group)
  }
  return [...groups.values()].sort(
    (left, right) => right.items.length - left.items.length || left.work.localeCompare(right.work),
  )
})

const activeCitationGroup = computed(
  () => citationGroups.value.find((group) => group.work === activeGroup.value) ?? citationGroups.value[0],
)

const activeCitationItems = computed(() => {
  const items = activeCitationGroup.value?.items ?? []
  if (statusFilter.value === 'all') return items
  if (statusFilter.value === 'found') return items.filter((item) => item.status === 'found')
  return items.filter((item) => item.status !== 'found')
})

const groupFoundCount = computed(
  () => activeCitationGroup.value?.items.filter((item) => item.status === 'found').length ?? 0,
)

const filteredSources = computed(() => {
  if (!needle.value) return sources.value
  return sources.value.filter((source) =>
    [source.workTitle, source.sectionTitle, source.author, source.edition, source.volume]
      .join(' ')
      .toLowerCase()
      .includes(needle.value),
  )
})

function isLocalSource(source: Source): boolean {
  return source.authenticityNote === '本地全文导入'
}

const allLocalSources = computed(() => sources.value.filter(isLocalSource))
const allLegacySources = computed(() => sources.value.filter((source) => !isLocalSource(source)))
const localSources = computed(() => filteredSources.value.filter(isLocalSource))
const legacySources = computed(() => filteredSources.value.filter((source) => !isLocalSource(source)))
const visibleSources = computed(() =>
  activeTab.value === 'local' ? localSources.value : legacySources.value,
)
const activeSource = computed(
  () => visibleSources.value.find((source) => source.id === activeSourceId.value) ?? visibleSources.value[0],
)

function sourceTitle(source: Source): string {
  return `《${toSimplified(source.workTitle)}》${source.sectionTitle ? ` · ${toSimplified(source.sectionTitle)}` : ''}`
}

function sourceMeta(source: Source): string {
  return toSimplified([source.author, source.era, source.edition, source.volume].filter(Boolean).join(' · '))
}

function sourceTypeLabel(source: Source): string {
  if (isLocalSource(source)) return '本地全文'
  return ({
    primary: '一手史料',
    secondary: '二手研究',
    archive: '档案',
    newspaper: '报刊',
    reference: '工具书',
    web: '网络资料',
  } as Record<string, string>)[source.sourceType] ?? (source.sourceType || '来源目录')
}

function sourceDetailMeta(source: Source): string {
  return toSimplified(
    [source.publisher, source.publishYear, source.repository, source.callNumber]
      .filter(Boolean)
      .join(' · '),
  )
}

function openNote(id: string): void {
  if (id) void router.push(`/note/${id}`)
}

function openSource(id: string): void {
  if (id) void router.push(`/sources/${id}`)
}

function openImport(): void {
  importOpen.value = true
  importError.value = ''
  importText.value = ''
  importFileLabel.value = ''
  Object.assign(importForm, { workTitle: '', sectionTitle: '', author: '', era: '' })
  void nextTick(() => importDialog.value?.focus())
}

function closeImport(): void {
  if (importing.value) return
  importOpen.value = false
  void nextTick(() => importTrigger.value?.focus())
}

async function onImportFiles(event: Event): Promise<void> {
  const input = event.target as HTMLInputElement
  const files = Array.from(input.files ?? [])
  input.value = ''
  await collectFiles(files)
}

async function collectFiles(files: File[]): Promise<void> {
  if (!files.length) return
  importError.value = ''
  const chunks: string[] = []
  for (const file of files) {
    const raw = await file.text()
    const name = file.name.toLowerCase()
    if (name.endsWith('.html') || name.endsWith('.htm')) {
      const doc = new DOMParser().parseFromString(raw, 'text/html')
      chunks.push((doc.body?.textContent ?? raw).trim())
    } else {
      chunks.push(raw.trim())
    }
  }
  importText.value = chunks.filter(Boolean).join('\n\n')
  importFileLabel.value = `${files.length} 个文件 · ${importText.value.length.toLocaleString()} 字符`
  if (!importForm.workTitle.trim() && files.length === 1) {
    importForm.workTitle = files[0].name.replace(/\.(txt|md|html?|htm)$/i, '')
  }
}

async function onDropFiles(event: DragEvent): Promise<void> {
  draggingFile.value = false
  await collectFiles(Array.from(event.dataTransfer?.files ?? []))
}

function chooseImportFiles(): void {
  fileInput.value?.click()
}

async function saveImport(): Promise<void> {
  if (importing.value) return
  const workTitle = importForm.workTitle.trim()
  if (!workTitle) {
    importError.value = '书名不能为空'
    return
  }
  if (importText.value.trim().length < 100) {
    importError.value = '全文至少 100 字；先选择 txt/md/html 文件'
    return
  }
  importing.value = true
  importError.value = ''
  try {
    const report = await api.productionLocalCorpusImport({
      workTitle,
      sectionTitle: importForm.sectionTitle.trim(),
      author: importForm.author.trim(),
      era: importForm.era.trim(),
      text: importText.value,
    })
    importNotice.value = `已导入《${report.workTitle}》：${report.passages.toLocaleString()} 段 / ${report.chars.toLocaleString()} 字`
    importOpen.value = false
    await load()
    window.clearTimeout(noticeTimer)
    noticeTimer = window.setTimeout(() => {
      importNotice.value = ''
    }, 6000)
  } catch (cause) {
    importError.value = api.errorText(cause)
  } finally {
    importing.value = false
  }
}

function selectTab(tab: 'citations' | 'local' | 'legacy'): void {
  activeTab.value = tab
  statusFilter.value = 'all'
  if (tab === 'citations') {
    activeGroup.value = citationGroups.value[0]?.work ?? ''
  } else {
    const list = tab === 'local' ? localSources.value : legacySources.value
    activeSourceId.value = list[0]?.id ?? ''
  }
}

function setLinkFilter(value: 'linked' | 'orphan'): void {
  linkFilter.value = value
  activeGroup.value = citationGroups.value[0]?.work ?? ''
}

function selectGroup(work: string, event?: MouseEvent): void {
  activeGroup.value = work
  if (event && event.detail > 0) revealCompactContent()
}

function selectSource(id: string, event?: MouseEvent): void {
  activeSourceId.value = id
  if (event && event.detail > 0) revealCompactContent()
}

function revealCompactContent(): void {
  if (!window.matchMedia('(max-width: 900px)').matches) return
  void nextTick(() =>
    sourceContent.value?.scrollIntoView({
      block: 'start',
      behavior: 'smooth',
    }),
  )
}

function moveGroup(direction: number): void {
  if (!citationGroups.value.length) return
  const current = citationGroups.value.findIndex((group) => group.work === activeCitationGroup.value?.work)
  const next = Math.min(Math.max(current + direction, 0), citationGroups.value.length - 1)
  activeGroup.value = citationGroups.value[next]?.work ?? ''
  void nextTick(() =>
    document
      .querySelector<HTMLElement>(`.source-group-link[data-work="${CSS.escape(activeGroup.value)}"]`)
      ?.focus(),
  )
}

function clearSearch(): void {
  query.value = ''
  void nextTick(() => catalogSearch.value?.focus())
}

function handleGlobalKeydown(event: KeyboardEvent): void {
  if (event.key === 'Escape' && importOpen.value) {
    event.preventDefault()
    closeImport()
  }
}

function handleImportKeydown(event: KeyboardEvent): void {
  if (event.key === 'Escape') {
    event.preventDefault()
    closeImport()
    return
  }
  if (event.key !== 'Tab' || !importDialog.value) return
  const focusable = [
    ...importDialog.value.querySelectorAll<HTMLElement>(
      'button:not(:disabled), input:not(:disabled), [tabindex="0"]',
    ),
  ].filter((element) => element.getClientRects().length > 0)
  if (!focusable.length) return
  const first = focusable[0]
  const last = focusable.at(-1)
  if (event.shiftKey && document.activeElement === first) {
    event.preventDefault()
    last?.focus()
  } else if (!event.shiftKey && document.activeElement === last) {
    event.preventDefault()
    first?.focus()
  }
}

async function load(): Promise<void> {
  loading.value = true
  error.value = ''
  try {
    const [nextCitations, nextSources, nextNotes] = await Promise.all([
      api.productionAllNoteCitations(500).catch(() => []),
      api.productionSources('', '', 300),
      api.listNotes(),
    ])
    citations.value = nextCitations
    sources.value = nextSources
    notes.value = nextNotes
    if (!activeGroup.value || !citationGroups.value.some((group) => group.work === activeGroup.value)) {
      activeGroup.value = citationGroups.value[0]?.work ?? ''
    }
    if (
      !activeSourceId.value ||
      !visibleSources.value.some((source) => source.id === activeSourceId.value)
    ) {
      activeSourceId.value = visibleSources.value[0]?.id ?? ''
    }
  } catch (cause) {
    error.value = api.errorText(cause)
  } finally {
    loading.value = false
  }
}

watch(citationGroups, (groups) => {
  if (!groups.some((group) => group.work === activeGroup.value)) {
    activeGroup.value = groups[0]?.work ?? ''
  }
})

watch(visibleSources, (items) => {
  if (!items.some((source) => source.id === activeSourceId.value)) {
    activeSourceId.value = items[0]?.id ?? ''
  }
})

onMounted(() => {
  window.addEventListener('keydown', handleGlobalKeydown)
  void load()
})

onBeforeUnmount(() => {
  window.clearTimeout(noticeTimer)
  window.removeEventListener('keydown', handleGlobalKeydown)
})
</script>

<template>
  <div class="sources-page">
    <div class="source-page-inner">
      <header class="source-page-head">
        <div class="source-page-heading">
          <span class="source-eyebrow">知识库 / 史料</span>
          <h1>史料库</h1>
          <p>核对笔记原句与史料原文，管理可用于补原文的本地全文。</p>
        </div>
        <div class="source-page-actions">
          <button type="button" class="source-action" ref="importTrigger" @click="openImport">
            <Upload :size="14" aria-hidden="true" />
            导入全文
          </button>
          <button
            type="button"
            class="source-action"
            :disabled="loading"
            aria-label="刷新史料库"
            @click="load"
          >
            <RefreshCw
              :size="14"
              :class="{ 'is-spinning': loading }"
              aria-hidden="true"
            />
            刷新
          </button>
        </div>
      </header>

      <div v-if="error" class="source-message is-error" role="alert">
        <AlertCircle :size="16" aria-hidden="true" />
        <span>{{ error }}</span>
      </div>
      <div v-if="importNotice" class="source-message is-success" role="status">
        <Check :size="16" aria-hidden="true" />
        <span>{{ importNotice }}</span>
      </div>

      <section class="source-summary" aria-label="史料库概况">
        <div>
          <span>出处记录</span>
          <b>{{ citations.length.toLocaleString() }}</b>
          <small>{{ linkedCitationCount.toLocaleString() }} 条关联现存笔记</small>
        </div>
        <div>
          <span>已定位原文</span>
          <b>{{ foundCount.toLocaleString() }}</b>
          <small>{{ pendingCount.toLocaleString() }} 条仍待补</small>
        </div>
        <div>
          <span>本地全文</span>
          <b>{{ allLocalSources.length.toLocaleString() }}</b>
          <small>{{ allLocalSources.reduce((sum, source) => sum + source.passageCount, 0).toLocaleString() }} 段可用</small>
        </div>
        <div>
          <span>出处书目</span>
          <b>{{ workCount.toLocaleString() }}</b>
          <small>{{ allLegacySources.length }} 份旧来源保留</small>
        </div>
      </section>

      <div class="source-workbench">
        <aside class="source-catalog" aria-label="史料目录">
          <label class="source-catalog-search">
            <Search :size="14" aria-hidden="true" />
            <input
              ref="catalogSearch"
              v-model="query"
              type="search"
              placeholder="搜索书名、原句或笔记"
              aria-label="搜索史料"
              @keydown.esc.prevent="clearSearch"
            />
            <button
              v-if="query"
              type="button"
              aria-label="清除搜索"
              @click="clearSearch"
            >
              <X :size="13" aria-hidden="true" />
            </button>
          </label>

          <nav class="source-tabs" aria-label="史料分类">
            <button
              type="button"
              :aria-pressed="activeTab === 'citations'"
              @click="selectTab('citations')"
            >
              <BookMarked :size="14" aria-hidden="true" />
              出处
              <span>{{ filteredCitations.length }}</span>
            </button>
            <button
              type="button"
              :aria-pressed="activeTab === 'local'"
              @click="selectTab('local')"
            >
              <LibraryBig :size="14" aria-hidden="true" />
              本地全文
              <span>{{ localSources.length }}</span>
            </button>
            <button
              type="button"
              :aria-pressed="activeTab === 'legacy'"
              @click="selectTab('legacy')"
            >
              <FolderArchive :size="14" aria-hidden="true" />
              旧来源
              <span>{{ legacySources.length }}</span>
            </button>
          </nav>

          <div v-if="loading" class="source-catalog-loading">
            <LoaderCircle :size="16" class="is-spinning" aria-hidden="true" />
            正在读取
          </div>
          <div v-else-if="activeTab === 'citations'" class="source-catalog-scroll">
            <div class="source-link-filter" aria-label="关联状态筛选">
              <button
                type="button"
                :aria-pressed="linkFilter === 'linked'"
                @click="setLinkFilter('linked')"
              >
                有效关联
                <span>{{ linkedCitationCount }}</span>
              </button>
              <button
                type="button"
                :aria-pressed="linkFilter === 'orphan'"
                @click="setLinkFilter('orphan')"
              >
                孤立出处
                <span>{{ orphanCitationCount }}</span>
              </button>
            </div>
            <button
              v-for="group in citationGroups"
              :key="group.work"
              type="button"
              class="source-group-link"
              :class="{ 'is-active': activeCitationGroup?.work === group.work }"
              :data-work="group.work"
              @click="selectGroup(group.work, $event)"
              @keydown.down.prevent="moveGroup(1)"
              @keydown.up.prevent="moveGroup(-1)"
            >
              <span class="source-group-link-copy">
                <b>{{ citationWorkLabel(group.work) }}</b>
                <small>
                  {{ group.items.filter((item) => item.status === 'found').length }} 条有原文
                </small>
              </span>
              <span class="source-group-link-count">{{ group.items.length }}</span>
            </button>
            <div v-if="!citationGroups.length" class="source-catalog-empty">
              <BookMarked :size="20" aria-hidden="true" />
              <b>
                {{
                  query
                    ? '没有匹配的书目'
                    : linkFilter === 'linked'
                      ? '没有有效关联的出处'
                      : '没有孤立出处'
                }}
              </b>
              <span>
                {{
                  query
                    ? '试试短一些的关键词。'
                    : linkFilter === 'linked'
                      ? '可切换到孤立出处检查旧记录。'
                      : '当前出处都能关联到现存笔记。'
                }}
              </span>
            </div>
          </div>
          <div v-else class="source-catalog-scroll">
            <button
              v-for="source in visibleSources"
              :key="source.id"
              type="button"
              class="source-group-link source-book-link"
              :class="{ 'is-active': activeSource?.id === source.id }"
              @click="selectSource(source.id, $event)"
            >
              <span class="source-group-link-copy">
                <b>{{ sourceTitle(source) }}</b>
                <small>{{ source.passageCount.toLocaleString() }} 段原文</small>
              </span>
              <ChevronRight :size="14" aria-hidden="true" />
            </button>
            <div v-if="!visibleSources.length" class="source-catalog-empty">
              <FolderArchive :size="20" aria-hidden="true" />
              <b>没有匹配的来源</b>
              <span>清除搜索后查看全部。</span>
            </div>
          </div>
        </aside>

        <main class="source-content" ref="sourceContent">
          <div v-if="loading" class="source-content-loading">
            <LoaderCircle :size="19" class="is-spinning" aria-hidden="true" />
            正在读取史料…
          </div>

          <template v-else-if="activeTab === 'citations'">
            <template v-if="activeCitationGroup">
              <header class="source-content-head">
                <div>
                  <span>出处书目</span>
                  <h2>{{ citationWorkLabel(activeCitationGroup.work) }}</h2>
                  <p>
                    {{ activeCitationGroup.items.length }} 条{{ linkFilter === 'linked' ? '有效' : '孤立' }}出处 ·
                    {{ groupFoundCount }} 条有原文 ·
                    {{ linkFilter === 'linked' ? '关联现存笔记' : '原笔记已不在当前资料库' }}
                  </p>
                </div>
                <div class="source-status-filter" aria-label="原文状态筛选">
                  <button
                    type="button"
                    :aria-pressed="statusFilter === 'all'"
                    @click="statusFilter = 'all'"
                  >
                    全部
                  </button>
                  <button
                    type="button"
                    :aria-pressed="statusFilter === 'found'"
                    @click="statusFilter = 'found'"
                  >
                    已找到
                  </button>
                  <button
                    type="button"
                    :aria-pressed="statusFilter === 'pending'"
                    @click="statusFilter = 'pending'"
                  >
                    待补原文
                  </button>
                </div>
              </header>

              <div class="source-citation-list">
                <article
                  v-for="item in activeCitationItems"
                  :key="item.id"
                  class="source-citation-item"
                  :class="{
                    'is-unlinked': !hasLinkedNote(item.noteId),
                    'is-expanded': isExpanded(item.id),
                  }"
                  :role="hasLinkedNote(item.noteId) ? 'link' : undefined"
                  :tabindex="hasLinkedNote(item.noteId) ? 0 : undefined"
                  :aria-label="hasLinkedNote(item.noteId) ? `打开笔记：${noteTitle(item.noteId)}` : undefined"
                  @click="hasLinkedNote(item.noteId) && openNote(item.noteId)"
                  @keydown.enter.prevent="hasLinkedNote(item.noteId) && openNote(item.noteId)"
                  @keydown.space.prevent="hasLinkedNote(item.noteId) && openNote(item.noteId)"
                >
                  <div class="source-citation-main">
                    <p class="source-citation-quote">{{ toSimplified(item.noteQuote) }}</p>
                    <div class="source-citation-note-row">
                      <BookOpen :size="13" aria-hidden="true" />
                      <span v-if="hasLinkedNote(item.noteId)">{{ noteTitle(item.noteId) }}</span>
                      <span v-else class="is-missing">关联笔记已不存在</span>
                      <ChevronRight
                        v-if="hasLinkedNote(item.noteId)"
                        :size="13"
                        aria-hidden="true"
                      />
                    </div>
                  </div>

                  <div class="source-citation-detail">
                    <div class="source-citation-status-row">
                      <span
                        class="source-citation-status"
                        :class="item.status === 'found' ? 'is-found' : 'is-pending'"
                      >
                        {{ item.status === 'found' ? '已定位原文' : '待补原文' }}
                      </span>
                      <span v-if="item.volume || item.page">
                        {{ toSimplified([item.volume, item.page].filter(Boolean).join(' · ')) }}
                      </span>
                    </div>
                    <blockquote
                      v-if="showOriginal(item)"
                      class="source-citation-original"
                      :class="{ 'is-collapsed': isLongOriginal(item.originalText) && !isExpanded(item.id) }"
                    >
                      {{ toSimplified(item.originalText) }}
                    </blockquote>
                    <button
                      v-if="showOriginal(item) && isLongOriginal(item.originalText)"
                      type="button"
                      class="source-citation-toggle"
                      :aria-expanded="isExpanded(item.id)"
                      @click.stop="toggleOriginal(item.id)"
                      @keydown.stop
                    >
                      {{ isExpanded(item.id) ? '收起原文' : '展开全文' }}
                      <ChevronDown
                        :size="12"
                        :class="{ 'is-expanded': isExpanded(item.id) }"
                        aria-hidden="true"
                      />
                    </button>
                    <p
                      v-else-if="item.status !== 'found'"
                      class="source-citation-missing"
                    >
                      尚未补到可核对的原文。
                    </p>
                    <p v-else class="source-citation-missing">
                      引句本身即当前核对文本。
                    </p>
                  </div>
                </article>
              </div>

              <div v-if="!activeCitationItems.length" class="source-content-empty">
                <BookMarked :size="22" aria-hidden="true" />
                <b>这个书目下没有符合条件的出处</b>
                <p>切换原文状态，或清除搜索继续浏览。</p>
                <button type="button" @click="statusFilter = 'all'">查看全部出处</button>
              </div>
            </template>

            <div v-else class="source-content-empty">
              <BookMarked :size="22" aria-hidden="true" />
              <b>
                {{
                  query
                    ? '没有匹配的出处'
                    : linkFilter === 'linked'
                      ? '没有有效关联的出处'
                      : '没有孤立出处'
                }}
              </b>
              <p>
                {{
                  query
                    ? '当前关键词没有匹配的书名、原句或笔记。'
                    : linkFilter === 'linked'
                      ? '当前出处都没有关联到资料库中的现存笔记。'
                      : '当前所有出处都还能关联到现存笔记。'
                }}
              </p>
              <button v-if="query" type="button" @click="clearSearch">清除搜索</button>
              <button
                v-else
                type="button"
                @click="setLinkFilter(linkFilter === 'linked' ? 'orphan' : 'linked')"
              >
                {{ linkFilter === 'linked' ? '查看孤立出处' : '返回有效出处' }}
              </button>
            </div>
          </template>

          <template v-else>
            <template v-if="activeSource">
              <header class="source-content-head source-book-head">
                <div>
                  <span>{{ sourceTypeLabel(activeSource) }}</span>
                  <h2>{{ sourceTitle(activeSource) }}</h2>
                  <p>{{ sourceMeta(activeSource) || '尚未填写作者与版本信息' }}</p>
                </div>
                <button
                  type="button"
                  class="source-open-book"
                  @click="openSource(activeSource.id)"
                >
                  打开全文
                  <ChevronRight :size="14" aria-hidden="true" />
                </button>
              </header>

              <div class="source-book-overview">
                <div>
                  <span>原文规模</span>
                  <b>{{ activeSource.passageCount.toLocaleString() }} 段</b>
                </div>
                <div>
                  <span>引用关系</span>
                  <b>{{ activeSource.citationCount.toLocaleString() }} 条</b>
                </div>
                <div>
                  <span>事实引用</span>
                  <b>{{ activeSource.factCount.toLocaleString() }} 条</b>
                </div>
              </div>

              <section class="source-book-meta">
                <div>
                  <span>作者 / 编者</span>
                  <b>{{ toSimplified([activeSource.author, activeSource.compiler].filter(Boolean).join('、')) || '未填写' }}</b>
                </div>
                <div>
                  <span>时代</span>
                  <b>{{ toSimplified(activeSource.era) || '未填写' }}</b>
                </div>
                <div>
                  <span>版本信息</span>
                  <b>{{ sourceDetailMeta(activeSource) || '未填写' }}</b>
                </div>
                <div>
                  <span>内容说明</span>
                  <b>{{ toSimplified(activeSource.authenticityNote) || '暂无说明' }}</b>
                </div>
              </section>

              <section class="source-book-callout">
                <FileText :size="18" aria-hidden="true" />
                <div>
                  <b>
                    {{ activeTab === 'local' ? '可由本地全文核对' : '旧来源目录中的数据仍可查阅' }}
                  </b>
                  <p>
                    {{
                      activeTab === 'local'
                        ? '补原文时会优先在本地的分段正文中查找。打开全文可搜索原句并定位上下文。'
                        : '这类来源不再作为日常入口，但原有的书目与正文数据继续保留。'
                    }}
                  </p>
                </div>
              </section>

              <router-link
                v-if="activeTab === 'legacy'"
                to="/sources/pending"
                class="source-legacy-link"
              >
                查看旧候选档案
                <ChevronRight :size="13" aria-hidden="true" />
              </router-link>
            </template>
            <div v-else class="source-content-empty">
              <FolderArchive :size="22" aria-hidden="true" />
              <b>
                {{
                  query
                    ? '没有匹配的来源'
                    : activeTab === 'local'
                      ? '还没有导入本地全文'
                      : '没有旧来源记录'
                }}
              </b>
              <p>
                {{
                  query
                    ? '当前关键词没有匹配这个分类中的书目。'
                    : activeTab === 'local'
                    ? '导入 txt、md 或 html 全文后，可以优先在本地核对原文。'
                    : '旧事实溯源留下的来源会显示在这里。'
                }}
              </p>
              <button v-if="query" type="button" @click="clearSearch">清除搜索</button>
              <button v-else-if="activeTab === 'local'" type="button" @click="openImport">
                导入全文
              </button>
            </div>
          </template>
        </main>
      </div>
    </div>

    <div v-if="importOpen" class="prod-overlay" @click.self="closeImport">
      <div
        ref="importDialog"
        class="prod-dialog source-import-dialog"
        role="dialog"
        aria-modal="true"
        aria-labelledby="localCorpusTitle"
        tabindex="-1"
        @keydown="handleImportKeydown"
      >
        <header class="source-import-head">
          <div>
            <span>本地全文</span>
            <h2 id="localCorpusTitle">导入史料全文</h2>
            <p>系统会切分为可检索段落，补原文时优先在本机处理。</p>
          </div>
          <button
            type="button"
            class="source-import-close"
            aria-label="关闭导入窗口"
            :disabled="importing"
            @click="closeImport"
          >
            <X :size="16" aria-hidden="true" />
          </button>
        </header>

        <div class="source-import-body">
          <div class="source-import-fields">
            <label>
              <span>书名 <em>必填</em></span>
              <input
                v-model="importForm.workTitle"
                placeholder="例如：后汉书"
              />
            </label>
            <label>
              <span>篇名 / 卷次</span>
              <input v-model="importForm.sectionTitle" placeholder="可选" />
            </label>
            <label>
              <span>作者</span>
              <input v-model="importForm.author" placeholder="可选" />
            </label>
            <label>
              <span>朝代</span>
              <input v-model="importForm.era" placeholder="可选" />
            </label>
          </div>

          <button
            type="button"
            class="source-dropzone"
            :class="{ 'is-dragging': draggingFile, 'has-file': importText }"
            @click="chooseImportFiles"
            @dragover.prevent="draggingFile = true"
            @dragleave.prevent="draggingFile = false"
            @drop.prevent="onDropFiles"
          >
            <input
              ref="fileInput"
              type="file"
              multiple
              accept=".txt,.md,.html,.htm"
              hidden
              @change="onImportFiles"
            />
            <span class="source-dropzone-icon">
              <FileText v-if="importText" :size="20" aria-hidden="true" />
              <Upload v-else :size="20" aria-hidden="true" />
            </span>
            <b>{{ importText ? importFileLabel : '拖入文件，或点击选择' }}</b>
            <small>
              {{
                importText
                  ? '已读取文件内容，可继续补充书名后导入'
                  : '支持 txt、md、html，可多选并合并'
              }}
            </small>
          </button>

          <div v-if="importError" class="source-import-error" role="alert">
            <AlertCircle :size="14" aria-hidden="true" />
            {{ importError }}
          </div>
        </div>

        <footer class="source-import-foot">
          <span>至少 100 字才会建立全文索引</span>
          <div>
            <button type="button" class="source-action" :disabled="importing" @click="closeImport">
              取消
            </button>
            <button
              type="button"
              class="source-action is-primary"
              :disabled="importing || !importForm.workTitle.trim() || importText.trim().length < 100"
              @click="saveImport"
            >
              <LoaderCircle v-if="importing" :size="13" class="is-spinning" aria-hidden="true" />
              {{ importing ? '正在导入…' : '导入并切分' }}
            </button>
          </div>
        </footer>
      </div>
    </div>
  </div>
</template>
