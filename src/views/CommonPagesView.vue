<script setup lang="ts">
import { computed, nextTick, onBeforeUnmount, onMounted, reactive, ref, watch } from 'vue'
import {
  Bookmark,
  Clock3,
  ExternalLink,
  Globe2,
  Pencil,
  Plus,
  Search,
  Trash2,
  X,
} from 'lucide-vue-next'

import BrowserPanel from '../components/BrowserPanel.vue'
import * as api from '../lib/api'
import {
  closeCommonPageBrowser,
  commonPageHost,
  commonPages,
  deleteCommonPage,
  loadCommonPages,
  normalizeCommonPageUrl,
  openCommonPage,
  saveCommonPage,
} from '../stores/commonPages'
import { confirmAction } from '../stores/confirm'
import type { CommonPage } from '../types'

const query = ref('')
const sortMode = ref<'group' | 'recent'>('group')
const editorOpen = ref(false)
const editingId = ref('')
const saving = ref(false)
const formError = ref('')
const status = ref('')
const draft = reactive({ url: '', title: '', groupName: '默认', sortOrder: 0 })

const filteredPages = computed(() => {
  const needle = query.value.trim().toLocaleLowerCase('zh-CN')
  if (!needle) return commonPages.items
  return commonPages.items.filter((page) => {
    const haystack = `${page.title} ${page.url} ${page.groupName}`.toLocaleLowerCase('zh-CN')
    return haystack.includes(needle)
  })
})

const groups = computed(() => {
  const map = new Map<string, CommonPage[]>()
  for (const page of filteredPages.value) {
    const group = page.groupName || '默认'
    const items = map.get(group)
    if (items) items.push(page)
    else map.set(group, [page])
  }
  return [...map.entries()]
    .sort(([left], [right]) => left.localeCompare(right, 'zh-CN'))
    .map(([name, items]) => ({ name, items }))
})

const recentPages = computed(() =>
  commonPages.items
    .filter((page) => page.lastOpenedAt > 0)
    .slice()
    .sort((left, right) => right.lastOpenedAt - left.lastOpenedAt)
    .slice(0, 6),
)

const groupNames = computed(() => [...new Set(commonPages.items.map((page) => page.groupName || '默认'))].sort((a, b) => a.localeCompare(b, 'zh-CN')))

type CommonListRow =
  | { kind: 'group'; key: string; name: string; count: number; recent: boolean }
  | { kind: 'page'; key: string; page: CommonPage }

interface GroupRenderRow {
  index: number
  key: string
  top: number
  height: number
  name: string
  count: number
  recent: boolean
}

interface PageRenderRow {
  index: number
  key: string
  top: number
  height: number
  page: CommonPage
}

const listScrollRef = ref<HTMLElement | null>(null)
const virtualListRef = ref<HTMLElement | null>(null)
const ROW_FALLBACK = { row: 44, gap: 1, head: 27, groupGap: 10 }
const rowMetrics = reactive({ ...ROW_FALLBACK })
const listScrollTop = ref(0)
const listTop = ref(0)
const listViewport = ref(0)
const COMMON_OVERSCAN = 480

const showRecentStrip = computed(() => sortMode.value === 'group' && !query.value && recentPages.value.length > 0)

const listRows = computed<CommonListRow[]>(() => {
  if (sortMode.value === 'recent') {
    const sorted = filteredPages.value.slice().sort((left, right) => right.lastOpenedAt - left.lastOpenedAt)
    return [
      { kind: 'group', key: 'g:recent', name: '最近打开', count: filteredPages.value.length, recent: true },
      ...sorted.map((page) => ({ kind: 'page' as const, key: `p:${page.id}`, page })),
    ]
  }
  const rows: CommonListRow[] = []
  for (const group of groups.value) {
    rows.push({ kind: 'group', key: `g:${group.name}`, name: group.name, count: group.items.length, recent: false })
    for (const page of group.items) rows.push({ kind: 'page', key: `p:${page.id}`, page })
  }
  return rows
})

const geometry = computed(() => {
  const rows = listRows.value
  const tops: number[] = []
  const heights: number[] = []
  const groups: GroupRenderRow[] = []
  const pages: PageRenderRow[] = []
  let top = 0
  for (let index = 0; index < rows.length; index += 1) {
    const row = rows[index]
    if (row.kind === 'group') {
      top += index > 0 || showRecentStrip.value ? rowMetrics.groupGap : 0
      tops.push(top)
      heights.push(rowMetrics.head)
      groups.push({ index, key: row.key, top, height: rowMetrics.head, name: row.name, count: row.count, recent: row.recent })
      top += rowMetrics.head
    } else {
      top += rowMetrics.gap
      tops.push(top)
      heights.push(rowMetrics.row)
      pages.push({ index, key: row.key, top, height: rowMetrics.row, page: row.page })
      top += rowMetrics.row
    }
  }
  return { tops, heights, total: top, groups, pages }
})

function lowerBound(tops: number[], value: number): number {
  let low = 0
  let high = tops.length
  while (low < high) {
    const mid = (low + high) >> 1
    if (tops[mid] < value) low = mid + 1
    else high = mid
  }
  return low
}

const windowStart = computed(() => {
  const tops = geometry.value.tops
  if (!tops.length) return 0
  const y = Math.max(0, listScrollTop.value - listTop.value - COMMON_OVERSCAN)
  return Math.min(lowerBound(tops, y), tops.length - 1)
})

const windowEnd = computed(() => {
  const { tops } = geometry.value
  if (!tops.length) return 0
  const y = listScrollTop.value - listTop.value + Math.max(listViewport.value, 0) + COMMON_OVERSCAN
  let index = windowStart.value
  while (index < tops.length && tops[index] < y) index += 1
  return Math.max(windowStart.value + 1, Math.min(tops.length, index + 1))
})

const visibleGroups = computed(() =>
  geometry.value.groups.filter((row) => row.index >= windowStart.value && row.index < windowEnd.value),
)
const visiblePages = computed(() =>
  geometry.value.pages.filter((row) => row.index >= windowStart.value && row.index < windowEnd.value),
)

function measureRowMetrics(): void {
  const el = virtualListRef.value
  if (!el) return
  const style = getComputedStyle(el)
  const read = (name: string, fallback: number): number => {
    const parsed = Number.parseFloat(style.getPropertyValue(name))
    return Number.isFinite(parsed) && parsed >= 0 ? parsed : fallback
  }
  rowMetrics.row = read('--common-row-h', ROW_FALLBACK.row)
  rowMetrics.gap = read('--common-row-gap', ROW_FALLBACK.gap)
  rowMetrics.head = read('--common-group-head-h', ROW_FALLBACK.head)
  rowMetrics.groupGap = read('--common-group-gap', ROW_FALLBACK.groupGap)
}

function measureListLayout(): void {
  const scroll = listScrollRef.value
  if (!scroll) return
  listViewport.value = scroll.clientHeight
  const list = virtualListRef.value
  if (!list) {
    listTop.value = 0
    return
  }
  const scrollRect = scroll.getBoundingClientRect()
  const listRect = list.getBoundingClientRect()
  listTop.value = listRect.top - scrollRect.top + scroll.scrollTop
  measureRowMetrics()
}

function onListScroll(): void {
  const el = listScrollRef.value
  if (el) listScrollTop.value = el.scrollTop
}

watch([query, sortMode], async () => {
  const el = listScrollRef.value
  if (el) el.scrollTop = 0
  listScrollTop.value = 0
  await nextTick()
  measureListLayout()
})

watch(
  [() => filteredPages.value.length, () => recentPages.value.length, () => editorOpen.value],
  async () => {
    await nextTick()
    measureListLayout()
  },
)

let listResizeObserver: ResizeObserver | null = null

function relativeTime(timestamp: number): string {
  if (!timestamp) return '尚未打开'
  const seconds = Math.max(0, Math.round((Date.now() - timestamp) / 1000))
  if (seconds < 60) return '刚刚'
  if (seconds < 3600) return `${Math.floor(seconds / 60)} 分钟前`
  if (seconds < 86400) return `${Math.floor(seconds / 3600)} 小时前`
  return new Date(timestamp).toLocaleDateString('zh-CN', { month: 'numeric', day: 'numeric' })
}

function initial(page: CommonPage): string {
  return (page.title.trim() || commonPageHost(page)).slice(0, 1).toLocaleUpperCase('zh-CN')
}

function resetDraft(): void {
  draft.url = ''
  draft.title = ''
  draft.groupName = groupNames.value[0] || '默认'
  draft.sortOrder = 0
}

function startCreate(): void {
  editingId.value = ''
  formError.value = ''
  resetDraft()
  editorOpen.value = true
}

function startEdit(page: CommonPage): void {
  editingId.value = page.id
  formError.value = ''
  draft.url = page.url
  draft.title = page.title
  draft.groupName = page.groupName
  draft.sortOrder = page.sortOrder
  editorOpen.value = true
}

function closeEditor(): void {
  if (saving.value) return
  editorOpen.value = false
  formError.value = ''
}

function suggestTitle(): void {
  if (draft.title.trim()) return
  const url = normalizeCommonPageUrl(draft.url)
  if (!url) return
  try {
    draft.title = new URL(url).host
  } catch {
    // The submit path reports the URL error.
  }
}

async function submit(): Promise<void> {
  const url = normalizeCommonPageUrl(draft.url)
  if (!url) {
    formError.value = '请输入完整的 http/https 网址'
    return
  }
  let title = draft.title.trim()
  if (!title) {
    try {
      title = new URL(url).host
    } catch {
      formError.value = '标题不能为空'
      return
    }
  }
  saving.value = true
  formError.value = ''
  try {
    const saved = await saveCommonPage({
      id: editingId.value || undefined,
      url,
      title,
      groupName: draft.groupName.trim() || '默认',
      sortOrder: Number(draft.sortOrder) || 0,
    })
    if (commonPages.activeId === saved.id) commonPages.browserUrl = saved.url
    editorOpen.value = false
    status.value = editingId.value ? '已更新常用页' : '已加入常用页'
  } catch (error) {
    formError.value = api.errorText(error)
  } finally {
    saving.value = false
  }
}

async function removePage(page: CommonPage): Promise<void> {
  const ok = await confirmAction({
    title: `从常用页移除「${page.title}」？`,
    detail: '只会移除常用页入口，不会删除网页本身。',
    confirmLabel: '移除',
    tone: 'danger',
  })
  if (!ok) return
  try {
    await deleteCommonPage(page.id)
    if (editingId.value === page.id) closeEditor()
    status.value = '已移除'
  } catch (error) {
    status.value = api.errorText(error)
  }
}

async function openExternal(page: CommonPage): Promise<void> {
  try {
    await api.openExternalUrl(page.url)
  } catch (error) {
    status.value = api.errorText(error)
  }
}

function openPage(page: CommonPage): void {
  openCommonPage(page)
  status.value = ''
}

function onNavigated(url: string): void {
  commonPages.browserUrl = url
}

onMounted(() => {
  void loadCommonPages()
  resetDraft()
  nextTick(() => {
    measureListLayout()
    const scroll = listScrollRef.value
    if (scroll && typeof ResizeObserver !== 'undefined') {
      listResizeObserver = new ResizeObserver(() => measureListLayout())
      listResizeObserver.observe(scroll)
    }
  })
})

onBeforeUnmount(() => {
  listResizeObserver?.disconnect()
  listResizeObserver = null
  closeCommonPageBrowser()
})
</script>

<template>
  <section class="common-view">
    <header class="common-head">
      <div class="common-heading">
        <div class="common-kicker">BOOKMARKS</div>
        <div class="common-title-line">
          <h1>常用</h1>
          <span>{{ commonPages.items.length }}</span>
        </div>
        <p>收藏网页和常用入口；只保存地址，不抓取正文，也不在后台请求页面。</p>
      </div>
      <div class="common-tools">
        <label class="common-search">
          <Search :size="13" aria-hidden="true" />
          <input v-model="query" type="search" placeholder="搜索标题、网址或分组" aria-label="搜索常用页" />
          <button v-if="query" type="button" title="清空搜索" aria-label="清空搜索" @click="query = ''">
            <X :size="12" />
          </button>
        </label>
        <button type="button" class="common-add" @click="startCreate">
          <Plus :size="14" />
          添加
        </button>
      </div>
    </header>

    <div v-if="status" class="common-status" role="status">
      <span>{{ status }}</span>
      <button type="button" aria-label="关闭提示" @click="status = ''"><X :size="12" /></button>
    </div>

    <div class="common-body" :class="{ 'has-browser': commonPages.browserUrl }">
      <aside ref="listScrollRef" class="common-list-pane" @scroll.passive="onListScroll">
        <form v-if="editorOpen" class="common-editor" @submit.prevent="submit">
          <div class="common-editor-head">
            <b>{{ editingId ? '编辑常用页' : '添加常用页' }}</b>
            <button type="button" aria-label="关闭编辑" :disabled="saving" @click="closeEditor"><X :size="14" /></button>
          </div>
          <label>
            <span>网址</span>
            <input v-model="draft.url" type="text" spellcheck="false" autocomplete="off" placeholder="https://example.com" @blur="suggestTitle" />
          </label>
          <label>
            <span>标题</span>
            <input v-model="draft.title" type="text" maxlength="200" placeholder="留空则使用域名" />
          </label>
          <div class="common-editor-grid">
            <label>
              <span>分组</span>
              <input v-model="draft.groupName" type="text" maxlength="60" list="common-groups" placeholder="默认" />
              <datalist id="common-groups">
                <option v-for="name in groupNames" :key="name" :value="name" />
              </datalist>
            </label>
            <label>
              <span>排序</span>
              <input v-model.number="draft.sortOrder" type="number" step="1" />
            </label>
          </div>
          <p v-if="formError" class="common-form-error">{{ formError }}</p>
          <div class="common-editor-actions">
            <button type="button" :disabled="saving" @click="closeEditor">取消</button>
            <button type="submit" class="is-primary" :disabled="saving">{{ saving ? '保存中…' : '保存' }}</button>
          </div>
        </form>

        <div class="common-list-toolbar">
          <div class="common-segmented" role="group" aria-label="排序方式">
            <button type="button" :class="{ 'is-active': sortMode === 'group' }" @click="sortMode = 'group'">分组</button>
            <button type="button" :class="{ 'is-active': sortMode === 'recent' }" @click="sortMode = 'recent'">最近打开</button>
          </div>
          <button type="button" class="common-refresh" :disabled="commonPages.loading" @click="loadCommonPages(true)">
            {{ commonPages.loading ? '读取中…' : '刷新' }}
          </button>
        </div>

        <div v-if="commonPages.error" class="common-inline-error">{{ commonPages.error }}</div>

        <div v-if="commonPages.loading && !commonPages.loaded" class="common-skeleton" aria-label="正在读取常用页">
          <i v-for="index in 6" :key="index" />
        </div>

        <div v-else-if="!filteredPages.length" class="common-empty-list">
          <Bookmark :size="26" />
          <b>{{ commonPages.items.length ? '没有匹配的常用页' : '还没有常用页' }}</b>
          <span>{{ commonPages.items.length ? '换个关键词，或清空搜索。' : '先添加一个网址；它只会保存链接，不会下载网页。' }}</span>
          <button v-if="!commonPages.items.length" type="button" @click="startCreate"><Plus :size="13" /> 添加第一个</button>
        </div>

        <div v-else class="common-groups">
          <section v-if="showRecentStrip" class="common-group is-recent">
            <div class="common-group-head">
              <span><Clock3 :size="12" /> 最近打开</span>
              <em>{{ recentPages.length }}</em>
            </div>
            <div class="common-recent-strip">
              <button v-for="page in recentPages" :key="page.id" type="button" :class="{ 'is-active': commonPages.activeId === page.id }" @click="openPage(page)">
                <span>{{ initial(page) }}</span>
                <b>{{ page.title }}</b>
              </button>
            </div>
          </section>
          <div ref="virtualListRef" class="common-virtual-list" :style="{ height: `${geometry.total}px` }">
            <div
              v-for="row in visibleGroups"
              :key="row.key"
              class="common-virtual-item is-group"
              :style="{ top: `${row.top}px`, height: `${row.height}px` }"
            >
              <div class="common-group-head">
                <span><Clock3 v-if="row.recent" :size="12" /> {{ row.name }}</span>
                <em>{{ row.count }}</em>
              </div>
            </div>
            <div
              v-for="row in visiblePages"
              :key="row.key"
              class="common-virtual-item is-page"
              :style="{ top: `${row.top}px`, height: `${row.height}px` }"
            >
              <div class="common-page-row" :class="{ 'is-active': commonPages.activeId === row.page.id }">
                <button type="button" class="common-page-open" :title="row.page.url" @click="openPage(row.page)">
                  <span class="common-page-mark">{{ initial(row.page) }}</span>
                  <span class="common-page-copy">
                    <b>{{ row.page.title }}</b>
                    <small v-if="sortMode === 'recent'">{{ row.page.groupName }} · {{ row.page.lastOpenedAt ? relativeTime(row.page.lastOpenedAt) : '尚未打开' }}</small>
                    <small v-else>{{ commonPageHost(row.page) }}<template v-if="row.page.lastOpenedAt"> · {{ relativeTime(row.page.lastOpenedAt) }}</template></small>
                  </span>
                </button>
                <span class="common-row-actions">
                  <button type="button" title="在系统浏览器打开" aria-label="在系统浏览器打开" @click="openExternal(row.page)"><ExternalLink :size="13" /></button>
                  <button type="button" title="编辑" aria-label="编辑" @click="startEdit(row.page)"><Pencil :size="13" /></button>
                  <button type="button" title="移除" aria-label="移除" @click="removePage(row.page)"><Trash2 :size="13" /></button>
                </span>
              </div>
            </div>
          </div>
        </div>
      </aside>

      <div v-if="commonPages.browserUrl" class="common-browser-pane">
        <BrowserPanel :url="commonPages.browserUrl" :active="true" :clip-to-rail="false" @navigated="onNavigated" @close="closeCommonPageBrowser" />
      </div>
      <div v-else class="common-browser-empty">
        <div class="common-empty-orbit"><Globe2 :size="28" /></div>
        <b>选择一个常用页</b>
        <span>页面会在右侧的原生视图中打开；关闭后不会留下后台浏览进程。</span>
        <button type="button" @click="startCreate"><Plus :size="13" /> 添加网址</button>
      </div>
    </div>
  </section>
</template>

