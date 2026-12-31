<script setup lang="ts">
import { computed, nextTick, onBeforeUnmount, onMounted, ref, watch } from 'vue'
import {
  ArrowDownAZ,
  CalendarDays,
  Check,
  ChevronDown,
  ChevronRight,
  ChevronUp,
  Clock3,
  Filter,
  LoaderCircle,
  Search,
  SlidersHorizontal,
  X,
} from 'lucide-vue-next'
import { useRoute, useRouter } from 'vue-router'

import { attrList, tagValue, type GraphNode } from '../lib/graph'
import { library } from '../stores/library'
import type { NoteMeta } from '../types'
import EmptyIllustration from '../components/EmptyIllustration.vue'

const route = useRoute()
const router = useRouter()
const compactMedia = window.matchMedia('(max-width: 900px)')

interface TagEntry {
  id: string
  kind: string
  label: string
  noteIds: Set<string>
}

const GROUPS = [
  { key: 'domain', name: '领域' },
  { key: 'topic', name: '主题' },
  { key: 'type', name: '类型' },
  { key: 'tag', name: '其他标签' },
  { key: 'up', name: 'UP 主' },
  { key: 'person', name: '人物' },
  { key: 'period', name: '时期' },
  { key: 'source', name: '来源' },
]

const PAGE_SIZE = 40
const TAG_MODE_KEY = 'yebian.tags.mode'
const TAG_SORT_KEY = 'yebian.tags.sort'
const SORT_OPTIONS = [
  { value: 'updated', label: '最近更新', description: '按本地更新时间' },
  { value: 'published', label: '发布时间', description: '按原文发布时间' },
  { value: 'title', label: '标题', description: '按标题排序' },
] as const

const index = computed(() => {
  const map = new Map<string, TagEntry>()
  for (const note of library.notes) {
    for (const attr of attrList(note, true)) {
      const existing = map.get(attr.id)
      if (existing) {
        existing.noteIds.add(note.id)
      } else {
        map.set(attr.id, {
          id: attr.id,
          kind: attr.kind,
          label: attr.label,
          noteIds: new Set([note.id]),
        })
      }
    }
  }
  return map
})

const groups = computed(() =>
  GROUPS.map((group) => {
    const entries = [...index.value.values()]
      .filter((entry) => entry.kind === group.key)
      .sort((a, b) => {
        if (b.noteIds.size !== a.noteIds.size) return b.noteIds.size - a.noteIds.size
        return label(entryToNode(a)).localeCompare(label(entryToNode(b)), 'zh')
      })
    return { ...group, entries }
  }).filter((group) => group.entries.length > 0),
)

const tagQuery = ref('')
const collapsed = ref<Set<string>>(new Set(['type', 'tag', 'up', 'person', 'period', 'source']))
const expandedGroups = ref<Set<string>>(new Set())
const filterOpen = ref(false)
const filterSearch = ref<HTMLInputElement | null>(null)
const filterTrigger = ref<HTMLButtonElement | null>(null)
const sortTrigger = ref<HTMLButtonElement | null>(null)
const sortMenu = ref<HTMLElement | null>(null)
const sortOpen = ref(false)
const queryPanel = ref<HTMLElement | null>(null)
const resultsSummary = ref<HTMLElement | null>(null)
const mainScroller = ref<HTMLElement | null>(null)
const loadMoreSentinel = ref<HTMLDivElement | null>(null)
let loadObserver: IntersectionObserver | null = null

const TAG_KINDS = new Set(['domain', 'topic', 'type', 'tag'])
const tagCount = computed(() =>
  groups.value
    .filter((group) => TAG_KINDS.has(group.key))
    .reduce((sum, group) => sum + group.entries.length, 0),
)
const attrCount = computed(() =>
  groups.value
    .filter((group) => !TAG_KINDS.has(group.key))
    .reduce((sum, group) => sum + group.entries.length, 0),
)

const filteredGroups = computed(() => {
  const query = tagQuery.value.trim().toLowerCase()
  return groups.value
    .map((group) => ({
      ...group,
      entries: query
        ? group.entries.filter((entry) => {
            const name = label(entryToNode(entry)).toLowerCase()
            return name.includes(query) || entry.label.toLowerCase().includes(query)
          })
        : group.entries,
    }))
    .filter((group) => group.entries.length > 0)
})
const matchCount = computed(() =>
  filteredGroups.value.reduce((sum, group) => sum + group.entries.length, 0),
)

function toggleGroup(key: string): void {
  const next = new Set(collapsed.value)
  if (next.has(key)) next.delete(key)
  else next.add(key)
  collapsed.value = next
}

function isCollapsed(key: string): boolean {
  return !tagQuery.value && collapsed.value.has(key)
}

function visibleEntries(group: (typeof filteredGroups.value)[number]): TagEntry[] {
  if (tagQuery.value || expandedGroups.value.has(group.key)) return group.entries
  return group.entries.slice(0, 10)
}

function hiddenCount(group: (typeof filteredGroups.value)[number]): number {
  return Math.max(0, group.entries.length - visibleEntries(group).length)
}

function showAll(group: (typeof filteredGroups.value)[number]): void {
  expandedGroups.value = new Set([...expandedGroups.value, group.key])
}

function collapseEntries(key: string): void {
  expandedGroups.value = new Set(
    [...expandedGroups.value].filter((groupKey) => groupKey !== key),
  )
}

const selected = ref<string[]>([])
const storedMode = window.localStorage.getItem(TAG_MODE_KEY)
const storedSort = window.localStorage.getItem(TAG_SORT_KEY)
const mode = ref<'all' | 'any'>(storedMode === 'any' ? 'any' : 'all')
const sort = ref<'updated' | 'published' | 'title'>(
  storedSort === 'published' || storedSort === 'title' ? storedSort : 'updated',
)
const visibleLimit = ref(PAGE_SIZE)

function entryToNode(entry: TagEntry): GraphNode {
  return { id: entry.id, kind: entry.kind as GraphNode['kind'], label: entry.label, weight: 0 }
}

function label(entry: GraphNode): string {
  return entry.kind === 'person' || entry.kind === 'period' || entry.kind === 'source'
    ? entry.label
    : tagValue(entry.label)
}

function groupRole(kind: string): '标签' | '属性' {
  return TAG_KINDS.has(kind) ? '标签' : '属性'
}

function noteHas(note: NoteMeta, id: string): boolean {
  return index.value.get(id)?.noteIds.has(note.id) ?? false
}

const results = computed(() => {
  if (!selected.value.length) return library.notes
  return library.notes.filter((note) => {
    if (mode.value === 'any') return selected.value.some((id) => noteHas(note, id))
    return selected.value.every((id) => noteHas(note, id))
  })
})

const sortedResults = computed(() => {
  const notes = [...results.value]
  if (sort.value === 'title') {
    return notes.sort((a, b) => a.title.localeCompare(b.title, 'zh-CN'))
  }
  if (sort.value === 'published') {
    return notes.sort((a, b) => (b.published || b.date).localeCompare(a.published || a.date))
  }
  return notes.sort((a, b) => b.mtime - a.mtime)
})

const visibleResults = computed(() => sortedResults.value.slice(0, visibleLimit.value))
const remainingResults = computed(() =>
  Math.max(0, sortedResults.value.length - visibleResults.value.length),
)

const selectedEntries = computed(() =>
  selected.value
    .map((id) => index.value.get(id))
    .filter((entry): entry is TagEntry => !!entry)
    .map((entry) => ({
      id: entry.id,
      label: label(entryToNode(entry)),
      group: GROUPS.find((group) => group.key === entry.kind)?.name ?? '属性',
      kind: entry.kind,
    })),
)

function toggle(id: string): void {
  const position = selected.value.indexOf(id)
  updateSelection(
    position === -1
      ? [...selected.value, id]
      : selected.value.filter((item) => item !== id),
  )
}

function remove(id: string): void {
  const position = selected.value.indexOf(id)
  updateSelection(selected.value.filter((item) => item !== id))
  void nextTick(() => focusSelectionControl(id, position))
}

function clear(): void {
  updateSelection([])
  void nextTick(() => resultsSummary.value?.focus())
}

function updateSelection(next: string[]): void {
  selected.value = [...new Set(next)]
  const query = { ...route.query }
  if (selected.value.length) query.tag = selected.value
  else delete query.tag
  if (JSON.stringify(query.tag) !== JSON.stringify(route.query.tag)) {
    void router.replace({ query }).catch(() => {})
  }
}

function tagEntry(tag: string): TagEntry | undefined {
  const direct = index.value.get(`t:${tag}`)
  if (direct) return direct
  return [...index.value.values()].find(
    (entry) => entry.label === tag || label(entryToNode(entry)) === tag,
  )
}

function toggleTag(tag: string, event?: MouseEvent): void {
  const entry = tagEntry(tag)
  if (!entry) return
  const position = selected.value.indexOf(entry.id)
  const fallbackIndex = position === -1 ? selected.value.length : position
  const trigger = event?.currentTarget instanceof HTMLElement ? event.currentTarget : null
  toggle(entry.id)
  void nextTick(() => {
    if (position !== -1 && trigger?.isConnected) {
      trigger.focus()
      return
    }
    focusSelectionControl(entry.id, fallbackIndex)
  })
}

function isTagSelected(tag: string): boolean {
  const entry = tagEntry(tag)
  return !!entry && selected.value.includes(entry.id)
}

function selectedMatches(note: NoteMeta): number {
  return selected.value.reduce((total, id) => total + Number(noteHas(note, id)), 0)
}

function selectedInGroup(kind: string): number {
  return selected.value.reduce(
    (total, id) => total + Number(index.value.get(id)?.kind === kind),
    0,
  )
}

function displayedTags(note: NoteMeta): string[] {
  const selectedFirst = [...note.tags].sort(
    (a, b) => Number(isTagSelected(b)) - Number(isTagSelected(a)),
  )
  return selectedFirst.slice(0, 4)
}

function noteMeta(note: NoteMeta): string {
  const parts = [note.up?.trim()].filter(Boolean)
  if (note.chars) parts.push(`${note.chars.toLocaleString('zh-CN')} 字`)
  if (note.annotationCount) parts.push(`${note.annotationCount} 条标注`)
  return parts.join(' · ')
}

function focusSelectionControl(id: string, fallbackIndex = 0): void {
  const target = queryPanel.value?.querySelector<HTMLElement>(
    `[data-chip-id="${CSS.escape(id)}"] button`,
  )
  if (target) {
    target.focus()
    return
  }
  const controls = [...(queryPanel.value?.querySelectorAll<HTMLElement>('[data-chip-id] button') ?? [])]
  if (!controls.length) {
    if (queryPanel.value) queryPanel.value.focus()
    else resultsSummary.value?.focus()
    return
  }
  const next = controls[Math.min(Math.max(fallbackIndex, 0), controls.length - 1)]
  next?.focus()
}

function enableAnyMode(): void {
  mode.value = 'any'
  void nextTick(() => resultsSummary.value?.focus())
}

function clearTagSearch(): void {
  tagQuery.value = ''
  void nextTick(() => filterSearch.value?.focus())
}

function resetResultWindow(): void {
  visibleLimit.value = PAGE_SIZE
  void nextTick(() => {
    if (mainScroller.value) mainScroller.value.scrollTop = 0
  })
}

function loadMore(): void {
  if (!remainingResults.value) return
  visibleLimit.value = Math.min(
    sortedResults.value.length,
    visibleLimit.value + PAGE_SIZE,
  )
}

function focusSortOption(option: 'updated' | 'published' | 'title' | number): void {
  void nextTick(() => {
    const items = [...(sortMenu.value?.querySelectorAll<HTMLButtonElement>('[role="menuitemradio"]') ?? [])]
    const index = typeof option === 'number'
      ? Math.min(Math.max(option, 0), items.length - 1)
      : Math.max(0, SORT_OPTIONS.findIndex((item) => item.value === option))
    items[index]?.focus()
  })
}

function openSort(option: 'updated' | 'published' | 'title' | number = sort.value): void {
  sortOpen.value = true
  focusSortOption(option)
}

function closeSort(restoreFocus = false): void {
  if (!sortOpen.value) return
  sortOpen.value = false
  if (restoreFocus) void nextTick(() => sortTrigger.value?.focus())
}

function toggleSortPop(): void {
  if (sortOpen.value) closeSort()
  else openSort()
}

function setSort(value: 'updated' | 'published' | 'title'): void {
  sort.value = value
  closeSort(true)
}

function handleSortMenuKeydown(event: KeyboardEvent): void {
  const items = [...(sortMenu.value?.querySelectorAll<HTMLButtonElement>('[role="menuitemradio"]') ?? [])]
  if (!items.length) return
  const current = items.indexOf(document.activeElement as HTMLButtonElement)
  if (event.key === 'ArrowDown') {
    event.preventDefault()
    event.stopPropagation()
    items[(current + 1) % items.length]?.focus()
  } else if (event.key === 'ArrowUp') {
    event.preventDefault()
    event.stopPropagation()
    items[(current - 1 + items.length) % items.length]?.focus()
  } else if (event.key === 'Home') {
    event.preventDefault()
    event.stopPropagation()
    items[0]?.focus()
  } else if (event.key === 'End') {
    event.preventDefault()
    event.stopPropagation()
    items.at(-1)?.focus()
  } else if (event.key === 'Escape') {
    event.preventDefault()
    event.stopPropagation()
    closeSort(true)
  } else if (event.key === 'Tab') {
    closeSort()
  }
}

function closeSortOnOutsidePointer(event: PointerEvent): void {
  if (!sortOpen.value) return
  if (event.target instanceof Element && event.target.closest('.tag-sort')) return
  closeSort()
}

function openFilters(): void {
  closeSort()
  filterOpen.value = true
  void nextTick(() => filterSearch.value?.focus())
}

function closeFilters(): void {
  if (!filterOpen.value) return
  filterOpen.value = false
  void nextTick(() => filterTrigger.value?.focus())
}

function closeOnEscape(event: KeyboardEvent): void {
  if (event.key !== 'Escape') return
  if (sortOpen.value) {
    closeSort(true)
    return
  }
  if (tagQuery.value) {
    clearTagSearch()
    return
  }
  if (filterOpen.value) closeFilters()
}

function focusFirstFilterOption(): void {
  const first = document.querySelector<HTMLElement>(
    '.tag-group-head:not(:disabled), .tag-row, .tag-show-more, .tag-empty button',
  )
  first?.focus()
}

function handleBoardKeydown(event: KeyboardEvent): void {
  if (event.key === 'ArrowDown' && event.target instanceof HTMLInputElement) {
    event.preventDefault()
    focusFirstFilterOption()
    return
  }

  const target = event.target as HTMLElement
  if (!['ArrowDown', 'ArrowUp', 'Home', 'End'].includes(event.key)) return
  const options = [
    ...(target.closest('.tag-board')?.querySelectorAll<HTMLElement>(
      '.tag-group-head:not(:disabled), .tag-row, .tag-show-more, .tag-empty button',
    ) ?? []),
  ]
  if (!options.length) return
  event.preventDefault()
  const current = options.indexOf(target)
  if (event.key === 'Home') options[0]?.focus()
  else if (event.key === 'End') options.at(-1)?.focus()
  else {
    const step = event.key === 'ArrowDown' ? 1 : -1
    const next = current === -1 ? 0 : current + step
    if (next >= 0 && next < options.length) options[next]?.focus()
  }
}

function trapDrawerFocus(event: KeyboardEvent): void {
  if (!filterOpen.value || event.key !== 'Tab') return
  const board = document.querySelector('.tag-board')
  const focusable = [
    ...(board?.querySelectorAll<HTMLElement>(
      'button:not(:disabled), input:not(:disabled), select:not(:disabled), [tabindex="0"]',
    ) ?? []),
  ].filter((element) => element.getClientRects().length > 0)
  if (!focusable.length) return
  const first = focusable[0]
  const last = focusable.at(-1)
  if (board && !board.contains(document.activeElement)) {
    event.preventDefault()
    first.focus()
  } else if (event.shiftKey && document.activeElement === first) {
    event.preventDefault()
    last?.focus()
  } else if (!event.shiftKey && document.activeElement === last) {
    event.preventDefault()
    first?.focus()
  }
}

function handleCompactChange(event: MediaQueryListEvent): void {
  if (!event.matches) filterOpen.value = false
}

function closeSortOnWindowBlur(): void {
  closeSort()
}

function applyQuery(clearWhenEmpty = false): void {
  const raw = route.query.tag
  const values = Array.isArray(raw)
    ? raw.map((value) => (value == null ? '' : String(value)))
    : raw
      ? [String(raw)]
      : []
  const next: string[] = []
  for (const value of values) {
    const direct = index.value.get(`t:${value}`) ?? index.value.get(value)
    if (direct) {
      next.push(direct.id)
      continue
    }
    const found = [...index.value.values()].find(
      (entry) => entry.label === value || label(entryToNode(entry)) === value,
    )
    if (found) next.push(found.id)
  }
  const normalized = [...new Set(next)]
  if (normalized.length) {
    if (
      normalized.length === selected.value.length &&
      normalized.every((id, position) => selected.value[position] === id)
    ) {
      return
    }
    selected.value = normalized
    const expanded = new Set(expandedGroups.value)
    for (const id of normalized) {
      const entry = index.value.get(id)
      if (entry) {
        expanded.add(entry.kind)
        collapsed.value.delete(entry.kind)
      }
    }
    expandedGroups.value = expanded
    collapsed.value = new Set(collapsed.value)
  } else if (clearWhenEmpty) {
    selected.value = []
  }
}

watch(
  () => route.query.tag,
  () => applyQuery(true),
  { immediate: true },
)

watch(
  () => library.notes.length,
  () => {
    if (route.query.tag) applyQuery()
  },
)

watch([selected, mode, sort], resetResultWindow)
watch(mode, (value) => window.localStorage.setItem(TAG_MODE_KEY, value))
watch(sort, (value) => window.localStorage.setItem(TAG_SORT_KEY, value))
watch(loadMoreSentinel, (element) => {
  loadObserver?.disconnect()
  if (!element) return
  loadObserver = new IntersectionObserver(
    (entries) => {
      if (entries.some((entry) => entry.isIntersecting)) loadMore()
    },
    {
      root: mainScroller.value,
      rootMargin: '320px 0px',
    },
  )
  loadObserver.observe(element)
})

onMounted(() => {
  window.addEventListener('keydown', closeOnEscape)
  window.addEventListener('keydown', trapDrawerFocus)
  window.addEventListener('pointerdown', closeSortOnOutsidePointer)
  window.addEventListener('blur', closeSortOnWindowBlur)
  compactMedia.addEventListener('change', handleCompactChange)
})
onBeforeUnmount(() => {
  loadObserver?.disconnect()
  window.removeEventListener('keydown', closeOnEscape)
  window.removeEventListener('keydown', trapDrawerFocus)
  window.removeEventListener('pointerdown', closeSortOnOutsidePointer)
  window.removeEventListener('blur', closeSortOnWindowBlur)
  compactMedia.removeEventListener('change', handleCompactChange)
})
</script>

<template>
  <div class="tags-view" :class="{ 'is-filter-open': filterOpen }">
    <button
      v-if="filterOpen"
      type="button"
      class="tag-board-scrim"
      aria-label="关闭筛选面板"
      @click="closeFilters"
    />
    <aside
      id="tag-filter-board"
      class="tag-board"
      :class="{ 'is-open': filterOpen }"
      :role="filterOpen ? 'dialog' : undefined"
      :aria-modal="filterOpen ? 'true' : undefined"
      aria-label="标签与属性筛选"
      @keydown="handleBoardKeydown"
    >
      <div class="tag-board-head">
        <div class="tag-board-heading">
          <div>
            <b>标签与属性</b>
            <span>{{ tagCount }} 个标签 · {{ attrCount }} 个属性</span>
          </div>
          <button
            type="button"
            class="tag-board-close"
            aria-label="关闭筛选面板"
            @click="closeFilters"
          >
            <X :size="16" />
          </button>
        </div>
        <div class="tag-search">
          <Search :size="15" aria-hidden="true" />
          <input
            v-model="tagQuery"
            ref="filterSearch"
            type="search"
            placeholder="搜索标签或属性"
            aria-label="搜索标签"
          />
          <button
            v-if="tagQuery"
            type="button"
            aria-label="清除标签搜索"
            @click="clearTagSearch"
          >
            <X :size="14" />
          </button>
        </div>
      </div>

      <div class="tag-board-scroll">
        <div v-if="tagQuery" class="tag-search-summary">
          找到 <b>{{ matchCount }}</b> 个匹配结果
        </div>

        <section
          v-for="(group, groupIndex) in filteredGroups"
          :key="group.key"
          class="tag-group"
          :data-kind="group.key"
        >
          <div
            v-if="groupIndex === 0 || groupRole(filteredGroups[groupIndex - 1]?.key ?? '') !== groupRole(group.key)"
            class="tag-board-section-label"
          >
            {{ groupRole(group.key) }}
          </div>
          <button
            type="button"
            class="tag-group-head"
            :disabled="!!tagQuery"
            :aria-expanded="tagQuery || !collapsed.has(group.key) ? 'true' : 'false'"
            @click="toggleGroup(group.key)"
          >
            <span class="tag-group-name">{{ group.name }}</span>
            <span
              class="tag-group-count"
              :class="{ 'has-selection': selectedInGroup(group.key) > 0 }"
              :aria-label="`${group.name}共 ${group.entries.length} 项`"
            >
              <template v-if="selectedInGroup(group.key)">
                {{ selectedInGroup(group.key) }}/{{ group.entries.length }}
              </template>
              <template v-else>{{ group.entries.length }}</template>
            </span>
            <ChevronDown
              v-if="!tagQuery && !collapsed.has(group.key)"
              :size="14"
              aria-hidden="true"
            />
            <ChevronRight v-else-if="!tagQuery" :size="14" aria-hidden="true" />
          </button>
          <div v-if="!isCollapsed(group.key)" class="tag-group-list">
            <button
              v-for="entry in visibleEntries(group)"
              :key="entry.id"
              type="button"
              class="tag-row"
              :aria-pressed="selected.includes(entry.id)"
              :aria-label="`${label(entryToNode(entry))}，${entry.noteIds.size} 篇笔记`"
              @click="toggle(entry.id)"
            >
              <span class="tag-check" aria-hidden="true">
                <Check v-if="selected.includes(entry.id)" :size="11" :stroke-width="2.4" />
              </span>
              <span class="tag-name">{{ label(entryToNode(entry)) }}</span>
              <span class="tag-count">{{ entry.noteIds.size }}</span>
            </button>
            <button
              v-if="hiddenCount(group)"
              type="button"
              class="tag-show-more"
              @click="showAll(group)"
            >
              展开其余 {{ hiddenCount(group) }} 项
              <ChevronDown :size="13" aria-hidden="true" />
            </button>
            <button
              v-else-if="!tagQuery && group.entries.length > 10 && expandedGroups.has(group.key)"
              type="button"
              class="tag-show-more"
              @click="collapseEntries(group.key)"
            >
              收起列表
              <ChevronUp :size="13" aria-hidden="true" />
            </button>
          </div>
        </section>
        <div v-if="tagQuery && !matchCount" class="tag-empty">
          <EmptyIllustration variant="search" />
          <b>没有匹配项</b>
          <span>换个关键词再试。</span>
          <button type="button" @click="clearTagSearch">清除搜索</button>
        </div>
        <div v-else-if="!filteredGroups.length" class="tag-empty">
          <EmptyIllustration variant="tag" />
          <b>还没有可筛选的属性</b>
          <span>给笔记补上标签或属性后，这里会自动出现。</span>
        </div>
      </div>

      <div class="tag-board-mobile-action">
        <button type="button" @click="closeFilters">
          查看 {{ results.length }} 篇笔记
          <ChevronRight :size="15" aria-hidden="true" />
        </button>
      </div>
    </aside>

    <main class="tag-main" ref="mainScroller">
      <div class="tag-main-inner">
        <header class="tag-main-head">
          <div class="tag-title-block">
            <h1>标签台</h1>
            <p>
              {{ library.notes.length }} 篇笔记 · {{ tagCount }} 个标签 ·
              {{ attrCount }} 个属性
            </p>
          </div>
          <button
            type="button"
            class="tag-filter-trigger"
            ref="filterTrigger"
            :aria-expanded="filterOpen"
            aria-controls="tag-filter-board"
            @click="openFilters"
          >
            <SlidersHorizontal :size="15" aria-hidden="true" />
            筛选
            <span v-if="selected.length">{{ selected.length }}</span>
          </button>
        </header>

        <section
          v-if="selected.length"
          ref="queryPanel"
          class="tag-query-panel has-filters"
          tabindex="-1"
          aria-label="当前筛选条件"
        >
          <div class="tag-query-row">
            <span class="tag-query-label">
              <Filter :size="14" aria-hidden="true" />
              当前条件
            </span>
            <div class="tag-query-chips">
              <span
                v-for="entry in selectedEntries"
                :key="entry.id"
                class="q-chip"
                :data-chip-id="entry.id"
              >
                <span class="q-chip-kind">{{ entry.group }}</span>
                {{ entry.label }}
                <button type="button" :aria-label="`移除 ${entry.label}`" @click="remove(entry.id)">
                  <X :size="12" aria-hidden="true" />
                </button>
              </span>
            </div>
            <span class="q-spacer" />
            <div v-if="selected.length > 1" class="mode" aria-label="组合方式">
              <button type="button" :aria-pressed="mode === 'all'" @click="mode = 'all'">
                全部满足
              </button>
              <button type="button" :aria-pressed="mode === 'any'" @click="mode = 'any'">
                任一满足
              </button>
            </div>
            <button type="button" class="q-clear" @click="clear">清除</button>
          </div>
        </section>

        <div class="tag-results-toolbar">
          <div ref="resultsSummary" class="tag-summary" tabindex="-1" aria-live="polite">
            <b>{{ results.length }}</b>
            <span v-if="selected.length">
              篇命中
              <small>全库 {{ library.notes.length }} 篇</small>
            </span>
            <span v-else>
              篇笔记
              <small>选择左侧标签或结果中的标签开始筛选</small>
            </span>
          </div>
          <div class="tag-sort">
            <button
              ref="sortTrigger"
              type="button"
              class="tag-sort-trigger"
              aria-haspopup="menu"
              aria-controls="tag-sort-menu"
              :aria-expanded="sortOpen"
              @click="toggleSortPop"
              @keydown.down.prevent="openSort(0)"
              @keydown.up.prevent="openSort(SORT_OPTIONS.length - 1)"
              @keydown.esc.prevent.stop="closeSort(true)"
            >
              <span class="tag-sort-label">排序</span>
              <b>{{ SORT_OPTIONS.find((option) => option.value === sort)?.label }}</b>
              <ChevronDown
                :size="13"
                :class="{ 'is-open': sortOpen }"
                aria-hidden="true"
              />
            </button>
            <div
              v-if="sortOpen"
              id="tag-sort-menu"
              ref="sortMenu"
              class="tag-sort-pop"
              role="menu"
              aria-label="笔记排序"
              @keydown="handleSortMenuKeydown"
            >
              <button
                v-for="option in SORT_OPTIONS"
                :key="option.value"
                type="button"
                role="menuitemradio"
                :aria-checked="sort === option.value"
                :class="{ 'is-active': sort === option.value }"
                @click="setSort(option.value)"
              >
                <Clock3 v-if="option.value === 'updated'" :size="14" aria-hidden="true" />
                <CalendarDays v-else-if="option.value === 'published'" :size="14" aria-hidden="true" />
                <ArrowDownAZ v-else :size="14" aria-hidden="true" />
                <span class="tag-sort-option-copy">
                  <b>{{ option.label }}</b>
                  <small>{{ option.description }}</small>
                </span>
                <Check v-if="sort === option.value" :size="13" aria-hidden="true" />
              </button>
            </div>
          </div>
        </div>

        <div v-if="library.loading && !library.notes.length" class="tag-loading" aria-live="polite">
          <LoaderCircle :size="17" class="tag-spin" aria-hidden="true" />
          正在读取笔记索引…
        </div>
        <div v-else-if="library.error" class="tag-error" role="alert">
          <b>无法读取当前资料库</b>
          <p>{{ library.error }}</p>
        </div>
        <div v-else-if="!library.notes.length" class="empty-state">
          <EmptyIllustration variant="library" />
          <b>资料库中还没有笔记</b>
          <p>添加或导入笔记后，标签与属性会自动出现在这里。</p>
        </div>
        <div v-else-if="results.length" class="result-list" aria-live="off">
          <article
            v-for="note in visibleResults"
            :key="note.id"
            class="result-row"
            role="link"
            tabindex="0"
            @click="router.push(`/note/${note.id}`)"
            @keydown.enter.prevent.self="router.push(`/note/${note.id}`)"
            @keydown.space.prevent.self="router.push(`/note/${note.id}`)"
          >
            <div class="result-date" aria-hidden="true">
              <span>{{ note.date }}</span>
            </div>
            <div class="result-content">
              <div class="result-title-row">
                <h2 class="result-title">{{ note.title }}</h2>
                <ChevronRight class="result-open" :size="15" aria-hidden="true" />
              </div>
              <div class="result-meta">
                <span>{{ noteMeta(note) }}</span>
                <span v-if="selected.length" class="result-match">
                  命中 {{ selectedMatches(note) }}/{{ selected.length }}
                </span>
              </div>
              <div v-if="note.tags.length" class="result-tags">
                <button
                  v-for="tag in displayedTags(note)"
                  :key="tag"
                  type="button"
                  class="result-tag"
                  :class="{ on: isTagSelected(tag) }"
                  :title="isTagSelected(tag) ? `取消 ${tag} 筛选` : `按 ${tag} 筛选`"
                  :aria-label="isTagSelected(tag) ? `取消 ${tagValue(tag)} 筛选` : `按 ${tagValue(tag)} 筛选`"
                  @click.stop="toggleTag(tag, $event)"
                  @keydown.stop
                >
                  {{ tagValue(tag) }}
                </button>
                <span v-if="note.tags.length > 4" class="result-tag-count">
                  +{{ note.tags.length - 4 }}
                </span>
              </div>
            </div>
          </article>
          <div ref="loadMoreSentinel" class="tag-load-more-sentinel" aria-hidden="true" />
        </div>
        <div v-else class="empty-state">
          <EmptyIllustration variant="tag" />
          <b>没有笔记同时满足这些条件</b>
          <p>可以切换为「任一满足」，或移除一个条件后继续。</p>
          <button
            v-if="selected.length > 1 && mode === 'all'"
            type="button"
            @click="enableAnyMode"
          >
            改为任一满足
          </button>
          <button v-else type="button" @click="clear">清除筛选</button>
        </div>
        <div v-if="remainingResults" class="tag-load-more">
          <button type="button" @click="loadMore">
            继续加载 {{ Math.min(PAGE_SIZE, remainingResults) }} 篇
            <span>还有 {{ remainingResults }} 篇</span>
          </button>
        </div>
      </div>
    </main>
  </div>
</template>
