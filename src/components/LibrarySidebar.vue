<script setup lang="ts">
import type { ComponentPublicInstance } from 'vue'
import { computed, nextTick, onBeforeUnmount, onMounted, ref, watch } from 'vue'
import { useRouter } from 'vue-router'
import { writeText } from '@tauri-apps/plugin-clipboard-manager'
import {
  ArrowDownAZ, ArrowUpAZ, Check, ChevronDown, ChevronRight, ClipboardPaste, Clock3, Copy,
  CopyPlus, ExternalLink, FilePlus2, FileText, Folder, FolderInput, FolderOpen,
  FolderPlus, MoreHorizontal, Pin, RotateCw, Scissors, Search, Trash2, UserRound, Users, X,
} from 'lucide-vue-next'

import * as api from '../lib/api'
import {
  SORT_HINT, SORT_LABEL, SORT_MODES, ancestorPaths, buildTree, flattenTree, folderPaths,
  type FolderNode, type SortMode, type TreeRow,
} from '../lib/note-tree'
import { useModalDialog } from '../lib/modalDialog'
import { compareVibeFatherNotes, isVibeFatherModuleNote } from '../lib/vibefather'
import { library, refreshNotes } from '../stores/library'
import type { NoteMeta } from '../types'
import EmptyIllustration from './EmptyIllustration.vue'

const props = withDefaults(defineProps<{ notes: NoteMeta[]; activeId?: string; active?: boolean }>(), {
  active: true,
})
const router = useRouter()

const COLLAPSED_KEY = 'yebian.sidebar.collapsed'
const PINNED_KEY = 'yebian.sidebar.pinned'
const SORT_KEY = 'yebian.sidebar.sort'
const GROUPING_KEY = 'yebian.sidebar.grouping'
const UP_ORDER_KEY = 'yebian.sidebar.upOrder'
const CONTEXT_KEY = 'yebian.sidebar.contextFolder'
const PINNED_OPEN_KEY = 'yebian.sidebar.pinnedOpen'
const UP_COLLAPSED_KEY = 'yebian.sidebar.upCollapsed'

type Grouping = 'folder' | 'up' | 'recent'
type UpOrder = 'desc' | 'asc'
type TargetKind = 'note' | 'folder' | 'root'
type Target = { kind: TargetKind; relPath: string; name: string; noteId?: string }
type MenuState = { x: number; y: number; target: Target; targets: Target[] }
type MoveChoice = { path: string; label: string; depth: number; count: number }
type ClipMode = 'copy' | 'cut'
type Clip = { mode: ClipMode; targets: Target[] }

function readJson<T>(key: string, fallback: T): T {
  try {
    const raw = localStorage.getItem(key)
    return raw ? (JSON.parse(raw) as T) : fallback
  } catch {
    return fallback
  }
}

function persist(key: string, value: unknown): void {
  try {
    localStorage.setItem(key, JSON.stringify(value))
  } catch {
    /* The choice simply won't survive a reload. */
  }
}

const collapsed = ref(new Set<string>(readJson<string[]>(COLLAPSED_KEY, [])))
const pinned = ref<string[]>(readJson<string[]>(PINNED_KEY, []))
const pinnedOpen = ref(readJson<boolean>(PINNED_OPEN_KEY, true) !== false)
const sort = ref<SortMode>(
  SORT_MODES.includes(readJson<SortMode>(SORT_KEY, 'time')) ? readJson<SortMode>(SORT_KEY, 'time') : 'time',
)
function readGrouping(): Grouping {
  const stored = readJson<Grouping>(GROUPING_KEY, 'folder')
  return stored === 'up' || stored === 'recent' ? stored : 'folder'
}
const grouping = ref<Grouping>(readGrouping())
const upOrder = ref<UpOrder>(readJson<UpOrder>(UP_ORDER_KEY, 'desc') === 'asc' ? 'asc' : 'desc')
const contextFolder = ref(String(localStorage.getItem(CONTEXT_KEY) ?? ''))
const upCollapsed = ref<Set<string>>(new Set(readJson<string[]>(UP_COLLAPSED_KEY, [])))
const query = ref('')
const searchInput = ref<HTMLInputElement | null>(null)
const searchResults = ref<NoteMeta[]>([])
const searchLoading = ref(false)
const searchCollapsed = ref<Set<string>>(new Set())
const searchActiveIndex = ref(-1)
let searchTimer: number | undefined

/* Search results are grouped by their parent folder. The folder header gives
 * the location, so a 32px row only needs the title; this keeps a long result
 * list scannable and removes the repeated "正文命中: path" noise. */
const searchGroups = computed(() => {
  const groups = new Map<string, NoteMeta[]>()
  for (const note of searchResults.value) {
    const path = parentOf(note.relPath)
    const list = groups.get(path)
    if (list) list.push(note)
    else groups.set(path, [note])
  }
  return [...groups.entries()].map(([path, notes]) => ({ path, notes }))
})

const visibleSearchNotes = computed(() =>
  searchGroups.value.flatMap((group) =>
    searchCollapsed.value.has(group.path) ? [] : group.notes,
  ),
)

const treeRef = ref<HTMLElement | null>(null)
const treeScrollRef = ref<HTMLElement | null>(null)
const newListRef = ref<HTMLElement | null>(null)
const focusedKey = ref('')
const folders = ref<string[]>([])
const foldersLoaded = ref(false)
let foldersSeq = 0
const seenLocal = ref(new Set<string>())
const newOnly = ref(false)
const sortOpen = ref(false)
const refreshing = ref(false)
const selectedKeys = ref(new Set<string>())
// Folder rows only paint a selection for explicit Ctrl/Shift multi-select.
// Plain clicks, rename, drag and context-menu targeting must not leave a
// project row highlighted like an open conversation.
const modifierSelection = ref(false)
let anchorKey = ''
const clipboardEntries = ref<Clip | null>(null)

const menu = ref<MenuState | null>(null)
const renaming = ref<{ relPath: string; kind: 'note' | 'folder'; name: string } | null>(null)
const renameValue = ref('')
const renameInput = ref<HTMLInputElement | null>(null)
const drag = ref<{ targets: Target[]; primary: Target } | null>(null)
const dropTarget = ref<string | null>(null)
const pendingDelete = ref<Target[] | null>(null)
const moving = ref<Target[] | null>(null)
const toast = ref<{ text: string; undo?: () => void } | null>(null)

const { dialogRef: deleteDialogRef, onDialogKeydown: onDeleteDialogKeydown } = useModalDialog({
  open: () => Boolean(pendingDelete.value?.length),
  close: () => {
    pendingDelete.value = null
  },
  initialFocus: () => deleteDialogRef.value?.querySelector<HTMLElement>('.confirm-actions .cancel') ?? null,
})

const { dialogRef: moveDialogRef, onDialogKeydown: onMoveDialogKeydown } = useModalDialog({
  open: () => Boolean(moving.value?.length),
  close: () => {
    moving.value = null
  },
  initialFocus: () => moveDialogRef.value?.querySelector<HTMLElement>('.move-list button') ?? null,
})
let toastTimer: number | undefined
let menuOpen = false
let menuReturnKey = ''
let dragExpandTimer: number | undefined
let dragExpandPath = ''
let typeahead = ''
let typeaheadTimer: number | undefined
let treeResizeObserver: ResizeObserver | undefined
let revealedFor = ''

function setRenameInput(el: Element | ComponentPublicInstance | null): void {
  renameInput.value = (el as HTMLInputElement | null) ?? null
}

function baseName(relPath: string): string {
  const name = relPath.split('/').pop() ?? relPath
  return name.replace(/\.md$/i, '')
}

function parentOf(relPath: string): string {
  const index = relPath.lastIndexOf('/')
  return index === -1 ? '' : relPath.slice(0, index)
}

function isFolderEmpty(folder: FolderNode | null | undefined): boolean {
  return Boolean(folder && folder.folders.length === 0 && folder.notes.length === 0)
}

function findFolder(root: FolderNode, path: string): FolderNode | null {
  if (!path) return root
  for (const child of root.folders) {
    if (child.path === path) return child
    if (path.startsWith(`${child.path}/`)) return findFolder(child, path)
  }
  return null
}

function expandableFolderPaths(root: FolderNode): string[] {
  const paths: string[] = []
  const walk = (folder: FolderNode): void => {
    for (const child of folder.folders) {
      if (!isFolderEmpty(child)) paths.push(child.path)
      walk(child)
    }
  }
  walk(root)
  return paths
}

function isNew(note: NoteMeta): boolean {
  return note.isNew && !seenLocal.value.has(note.id)
}

function markSeen(id: string): void {
  if (!id || seenLocal.value.has(id)) return
  const next = new Set(seenLocal.value)
  next.add(id)
  seenLocal.value = next
  void api.markNoteSeen(id).catch(() => {
    /* The local marker clears immediately; the backend retries on next open. */
  })
}

const newNotes = computed(() => props.notes.filter((note) => isNew(note)))
// The "更新" view is a single flat list ordered only by the file's real
// updated-at timestamp, newest first. Ties fall back to the path so the order
// is deterministic across reloads.
const recentNotes = computed(() =>
  props.notes
    .slice()
    .sort((a, b) => b.mtime - a.mtime || a.relPath.localeCompare(b.relPath, 'zh-Hans-CN')),
)

function padClock(value: number): string {
  return String(value).padStart(2, '0')
}

function formatUpdatedAt(ms: number): string {
  if (!Number.isFinite(ms) || ms <= 0) return ''
  const date = new Date(ms)
  const now = new Date()
  const startOfToday = new Date(now.getFullYear(), now.getMonth(), now.getDate()).getTime()
  const clock = `${padClock(date.getHours())}:${padClock(date.getMinutes())}`
  if (ms >= startOfToday) return `今天 ${clock}`
  if (ms >= startOfToday - 86_400_000) return `昨天 ${clock}`
  if (date.getFullYear() === now.getFullYear()) {
    return `${date.getMonth() + 1}月${date.getDate()}日 ${clock}`
  }
  return `${date.getFullYear()}-${padClock(date.getMonth() + 1)}-${padClock(date.getDate())}`
}

function formatUpdatedTitle(ms: number): string {
  if (!Number.isFinite(ms) || ms <= 0) return '更新时间未知'
  const date = new Date(ms)
  return `更新于 ${date.getFullYear()}-${padClock(date.getMonth() + 1)}-${padClock(date.getDate())} ${padClock(date.getHours())}:${padClock(date.getMinutes())}`
}

const filtering = computed(() => query.value.trim().length > 0)
const tree = computed(() => buildTree(props.notes, sort.value, folders.value))
const treeReady = computed(() => library.loaded && foldersLoaded.value)
const rows = computed(() => flattenTree(tree.value, filtering.value ? new Set<string>() : collapsed.value))
const pinnedNotes = computed(() => {
  const byId = new Map(props.notes.map((note) => [note.id, note]))
  return pinned.value.map((id) => byId.get(id)).filter((note): note is NoteMeta => Boolean(note))
})

const targetByKey = computed(() => {
  const out = new Map<string, Target>()
  for (const note of props.notes) {
    out.set(`n:${note.id}`, { kind: 'note', relPath: note.relPath, name: baseName(note.relPath), noteId: note.id })
  }
  for (const path of folderPaths(tree.value)) {
    out.set(`d:${path}`, { kind: 'folder', relPath: path, name: baseName(path) })
  }
  return out
})

function normalizeTargets(targets: Target[]): Target[] {
  const unique = new Map<string, Target>()
  for (const target of targets) {
    if (target.kind === 'root') continue
    // A menu, selection, or clipboard entry can outlive a move/rename that
    // started after it was captured. Note ids are stable across both, so
    // resolve the current path before handing the target to a file operation.
    // Without this, a quick right-click during a move would delete or copy
    // the old path and fail with "找不到这个条目" even though the row is fine.
    const note = target.kind === 'note' && target.noteId
      ? props.notes.find((item) => item.id === target.noteId)
      : undefined
    const current = note
      ? { kind: 'note' as const, relPath: note.relPath, name: baseName(note.relPath), noteId: note.id }
      : target
    unique.set(`${current.kind}:${current.relPath}`, current)
  }
  const selectedFolders = [...unique.values()]
    .filter((target) => target.kind === 'folder')
    .map((target) => target.relPath)
  return [...unique.values()].filter(
    (target) => !selectedFolders.some((folder) => target.relPath !== folder && target.relPath.startsWith(`${folder}/`)),
  )
}

const selectedTargets = computed(() =>
  normalizeTargets(
    [...selectedKeys.value]
      .map((key) => targetByKey.value.get(key))
      .filter((target): target is Target => Boolean(target)),
  ),
)
const selectedCount = computed(() => selectedTargets.value.length)
const hasClipboard = computed(() => (clipboardEntries.value?.targets.length ?? 0) > 0)
const cutKeySet = computed(() => {
  const out = new Set<string>()
  if (clipboardEntries.value?.mode !== 'cut') return out
  for (const target of clipboardEntries.value.targets) {
    const key = targetKey(target)
    if (key) out.add(key)
  }
  return out
})

function targetKey(target: Target): string {
  if (target.kind === 'folder') return `d:${target.relPath}`
  if (target.kind === 'note' && target.noteId) return `n:${target.noteId}`
  return ''
}

const indexStatus = computed(() => library.index)
const indexPct = computed(() => {
  const status = library.index
  if (!status || !status.total) return null
  return Math.min(100, Math.round((status.done / status.total) * 100))
})
const indexVisible = computed(() => !!library.index && library.index.state !== 'idle')
const indexProgress = computed(() => {
  if (indexPct.value === null) return 0
  return Math.max(0, Math.min(1, indexPct.value / 100))
})
const indexError = computed(() => indexStatus.value?.state === 'error')
const indexPhase = computed(() => {
  const status = library.index
  if (!status) return ''
  if (status.state === 'error') return '索引失败'
  if (status.state === 'writing') return '正在写入索引'
  if (status.state === 'committing') return '正在切换索引…'
  return '正在整理笔记库…'
})
const indexDetail = computed(() => {
  const status = library.index
  if (!status || status.state === 'idle') return ''
  if (status.state === 'error') return status.error || '索引失败'
  if (status.total > 0) {
    return `${status.done.toLocaleString()} / ${status.total.toLocaleString()} · ${indexPct.value ?? 0}%`
  }
  return status.current || '准备中…'
})

const allCollapsed = computed(() => {
  const paths = expandableFolderPaths(tree.value)
  return paths.length > 0 && paths.every((path) => collapsed.value.has(path))
})

function videoDate(note: NoteMeta): string {
  return (note.published || '').trim()
}

function compareVideoDate(a: string, b: string, order: UpOrder): number {
  if (!a && !b) return 0
  if (!a) return 1
  if (!b) return -1
  return order === 'asc' ? a.localeCompare(b) : b.localeCompare(a)
}

const upGroups = computed(() => {
  const groups = new Map<string, NoteMeta[]>()
  for (const note of props.notes) {
    const name = note.up.trim() || '未知 UP 主'
    const list = groups.get(name)
    if (list) list.push(note)
    else groups.set(name, [note])
  }
  return [...groups.entries()]
    .map(([name, notes]) => {
      const sorted = notes.slice().sort((a, b) =>
        compareVideoDate(videoDate(a), videoDate(b), upOrder.value)
        || (isVibeFatherModuleNote(a) && isVibeFatherModuleNote(b)
          ? compareVibeFatherNotes(a, b)
          : a.title.localeCompare(b.title, 'zh-Hans-CN')),
      )
      const latest = notes.map(videoDate).filter(Boolean).sort((a, b) => b.localeCompare(a))[0] || ''
      return { name, notes: sorted, latest, count: sorted.length }
    })
    .sort((a, b) => compareVideoDate(a.latest, b.latest, 'desc') || a.name.localeCompare(b.name, 'zh-Hans-CN'))
})

/* The virtual window must use the same row height the CSS actually renders.
 * `.side-nav` defines a 34px base token while the Codex shell overrides it to
 * 32px; hardcoding either one makes every row below a density change drift by
 * 2px per row. Read the live token and re-measure when the shell resizes. */
const FALLBACK_ROW_H = 32
const treeRowHeight = ref(FALLBACK_ROW_H)

function measureTreeRowHeight(): void {
  const scroll = treeScrollRef.value
  if (!scroll) return
  const token = getComputedStyle(scroll).getPropertyValue('--sb-row').trim()
  const parsed = Number.parseFloat(token)
  if (Number.isFinite(parsed) && parsed > 0) {
    treeRowHeight.value = parsed
    return
  }
  const sample = scroll.querySelector<HTMLElement>('.tree-body .tree-row')
  const measured = sample?.getBoundingClientRect().height ?? 0
  if (measured > 0) treeRowHeight.value = measured
}
const TREE_OVERSCAN = 560
// Advance the virtual window in row buckets instead of on every 32px row
// boundary. Precision-touchpad scrolling then runs natively inside a bucket
// without re-rendering the whole slice or rewriting `top` every frame, while
// the overscan still keeps rows mounted well above and below the viewport.
const TREE_WINDOW_STRIDE = 8
type DisplayRow = TreeRow

const displayRows = computed<DisplayRow[]>(() => {
  return rows.value
})

function displayRowHeight(_row?: DisplayRow): number {
  return treeRowHeight.value
}

function treeOffsetsFor(rows: DisplayRow[]): number[] {
  const out: number[] = []
  let top = 0
  for (const row of rows) {
    out.push(top)
    top += displayRowHeight(row)
  }
  return out
}

const rowOffsets = computed(() => {
  return treeOffsetsFor(displayRows.value)
})

const totalHeight = computed(() => {
  const last = displayRows.value.length - 1
  return last < 0 ? 0 : rowOffsets.value[last] + displayRowHeight(displayRows.value[last])
})

const treeScrollTop = ref(0)
const treeViewport = ref(0)

// Virtual rows are position:absolute-ish (translated window), so the browser's
// native scroll anchoring can pick a row that is about to be recycled and then
// fight the virtual window. Keep one explicit row anchor instead: capture the
// first visible row before a model update, then put it back at the same screen
// position after Vue patches the tree.
type TreeAnchor = {
  key: string
  viewportTop: number
  oldIndex: number
  oldKeys: string[]
  oldOffsets: number[]
  oldScrollTop: number
  oldBase: number
}
let treeAnchor: TreeAnchor | null = null
let treeAnchorScheduled = false
let treeAnchorClearTimer = 0
let treeAnchorProgrammaticScroll = false
let treeAnchorSuppressedUntil = 0

function suppressTreeAnchor(ms = 220): void {
  releaseTreeAnchor()
  releaseUpAnchor()
  treeAnchorSuppressedUntil = Math.max(treeAnchorSuppressedUntil, performance.now() + ms)
}

function treeAnchorActive(): boolean {
  return (
    performance.now() >= treeAnchorSuppressedUntil &&
    grouping.value === 'folder' &&
    !filtering.value &&
    !newOnly.value
  )
}

function captureTreeAnchor(rows: DisplayRow[] = displayRows.value): void {
  // Several reactive patches (notes + folders + selection) can land in one
  // flush. Keep the first pre-patch capture so every restore is measured
  // against the DOM and row model the user actually saw.
  if (treeAnchor) return
  if (!treeAnchorActive()) {
    treeAnchor = null
    return
  }
  const scroll = treeScrollRef.value
  const body = treeRef.value
  if (!scroll || !body) return
  const sr = scroll.getBoundingClientRect()
  const visible = [...scroll.querySelectorAll<HTMLElement>('.tree-body [data-key]')]
    .map((el) => ({
      key: el.dataset.key || '',
      note: el.classList.contains('note-row'),
      rect: el.getBoundingClientRect(),
    }))
    .filter((row) => row.key && row.rect.bottom > sr.top + 1 && row.rect.top < sr.bottom - 1)
    .sort((a, b) => a.rect.top - b.rect.top)
  // A row clipped by a fraction of a pixel at the top is still "visible", but
  // anchoring it pins a header the user cannot really read while the notes
  // below re-sort. Prefer the first readable note row: folder headers can stay
  // put while a note that re-sorts below them still shifts the text being read.
  const first =
    visible.find((row) => row.note && row.rect.top >= sr.top) ??
    visible.find((row) => row.note && row.rect.bottom >= sr.top + 8) ??
    visible.find((row) => row.note) ??
    visible.find((row) => row.rect.top >= sr.top) ??
    visible[0]
  if (!first) {
    treeAnchor = null
    return
  }
  treeAnchor = {
    key: first.key,
    viewportTop: first.rect.top - sr.top,
    oldIndex: rows.findIndex((row) => row.key === first.key),
    oldKeys: rows.map((row) => row.key),
    oldOffsets: treeOffsetsFor(rows),
    oldScrollTop: scroll.scrollTop,
    oldBase: body.getBoundingClientRect().top - sr.top + scroll.scrollTop,
  }
  window.clearTimeout(treeAnchorClearTimer)
}

function restoreTreeAnchor(): void {
  const anchor = treeAnchor
  if (!anchor || !treeAnchorActive()) return
  const scroll = treeScrollRef.value
  const body = treeRef.value
  if (!scroll || !body) return
  let viewportTop = anchor.viewportTop
  let index = displayRows.value.findIndex((row) => row.key === anchor.key)
  // Deleting the row that was under the pointer is a normal operation, not a
  // reason to yank the whole list upward. Pin the first surviving row that used
  // to sit at or below the anchor to the screen position it had before the
  // patch, so single deletes, batch deletes and whole-folder removals all leave
  // the remaining rows exactly where the user was reading.
  if (index < 0) {
    const newKeys = displayRows.value.map((row) => row.key)
    for (let old = Math.max(0, anchor.oldIndex + 1); old < anchor.oldKeys.length; old++) {
      const next = newKeys.indexOf(anchor.oldKeys[old])
      if (next >= 0) {
        index = next
        viewportTop = anchor.oldBase + anchor.oldOffsets[old] - anchor.oldScrollTop
        break
      }
    }
    if (index < 0) {
      for (let old = Math.min(anchor.oldIndex - 1, anchor.oldKeys.length - 1); old >= 0; old--) {
        const prev = newKeys.indexOf(anchor.oldKeys[old])
        if (prev >= 0) {
          index = prev
          viewportTop = anchor.oldBase + anchor.oldOffsets[old] - anchor.oldScrollTop
          break
        }
      }
    }
  }
  if (index < 0) return
  const base = body.getBoundingClientRect().top - scroll.getBoundingClientRect().top + scroll.scrollTop
  const top = base + rowOffsets.value[index]
  const desired = Math.max(
    0,
    Math.min(scroll.scrollHeight - scroll.clientHeight, top - viewportTop),
  )
  if (Math.abs(desired - scroll.scrollTop) < 0.5) return
  treeAnchorProgrammaticScroll = true
  scroll.scrollTop = desired
  treeScrollTop.value = scroll.scrollTop
  requestAnimationFrame(() => {
    treeAnchorProgrammaticScroll = false
  })
}

function releaseTreeAnchor(): void {
  treeAnchor = null
  window.clearTimeout(treeAnchorClearTimer)
}

function scheduleTreeAnchorRestore(): void {
  if (!treeAnchor || treeAnchorScheduled) return
  treeAnchorScheduled = true
  void nextTick(() => {
    treeAnchorScheduled = false
    restoreTreeAnchor()
    // Keep the pre-burst snapshot through follow-up patches (a batch delete
    // removes files one by one). Release shortly after the model settles, or
    // immediately when the user scrolls.
    window.clearTimeout(treeAnchorClearTimer)
    treeAnchorClearTimer = window.setTimeout(releaseTreeAnchor, 500)
  })
}

function captureTreeAnchorFor(action: () => void): void {
  captureTreeAnchor()
  action()
  scheduleTreeAnchorRestore()
}

// The UP view is not virtualised, but its rows are ordinary flow elements that
// the browser cannot anchor through a full re-sort: changing 视频时间 reverses
// every row inside a group, so the note under the cursor moves by several rows
// while native scroll anchoring keeps the offset unchanged. Pin the first
// visible UP row by key for the duration of the patch burst instead.
type UpAnchor = { key: string; viewportTop: number }
let upAnchor: UpAnchor | null = null
let upAnchorScheduled = false
let upAnchorClearTimer = 0

function captureUpAnchor(): void {
  if (upAnchor) return
  if (grouping.value !== 'up' || filtering.value || newOnly.value) return
  const scroll = treeScrollRef.value
  if (!scroll) return
  const sr = scroll.getBoundingClientRect()
  const visible = [...scroll.querySelectorAll<HTMLElement>('.up-view [data-key]')]
    .map((el) => ({ key: el.dataset.key || '', rect: el.getBoundingClientRect() }))
    .filter((row) => row.key && row.rect.bottom > sr.top + 1 && row.rect.top < sr.bottom - 1)
    .sort((a, b) => a.rect.top - b.rect.top)
  const first = visible.find((row) => row.rect.top >= sr.top) ?? visible.find((row) => row.rect.bottom >= sr.top + 8) ?? visible[0]
  if (!first) return
  upAnchor = { key: first.key, viewportTop: first.rect.top - sr.top }
  window.clearTimeout(upAnchorClearTimer)
}

function restoreUpAnchor(): void {
  const anchor = upAnchor
  if (!anchor) return
  if (grouping.value !== 'up' || filtering.value || newOnly.value) {
    releaseUpAnchor()
    return
  }
  const scroll = treeScrollRef.value
  if (!scroll) return
  const el = scroll.querySelector<HTMLElement>(`.up-view [data-key="${CSS.escape(anchor.key)}"]`)
  if (!el) {
    releaseUpAnchor()
    return
  }
  const delta = el.getBoundingClientRect().top - scroll.getBoundingClientRect().top - anchor.viewportTop
  if (Math.abs(delta) < 0.5) return
  treeAnchorProgrammaticScroll = true
  scroll.scrollTop += delta
  treeScrollTop.value = scroll.scrollTop
  requestAnimationFrame(() => {
    treeAnchorProgrammaticScroll = false
  })
}

function releaseUpAnchor(): void {
  upAnchor = null
  window.clearTimeout(upAnchorClearTimer)
}

function scheduleUpAnchorRestore(): void {
  if (!upAnchor || upAnchorScheduled) return
  upAnchorScheduled = true
  void nextTick(() => {
    upAnchorScheduled = false
    restoreUpAnchor()
    window.clearTimeout(upAnchorClearTimer)
    upAnchorClearTimer = window.setTimeout(releaseUpAnchor, 500)
  })
}

function offsetAt(y: number): number {
  const offsets = rowOffsets.value
  let lo = 0
  let hi = offsets.length - 1
  let found = 0
  while (lo <= hi) {
    const mid = (lo + hi) >> 1
    if (offsets[mid] <= y) {
      found = mid
      lo = mid + 1
    } else {
      hi = mid - 1
    }
  }
  return found
}

const windowStart = computed(() => {
  const first = offsetAt(Math.max(0, treeScrollTop.value - TREE_OVERSCAN))
  return Math.floor(first / TREE_WINDOW_STRIDE) * TREE_WINDOW_STRIDE
})
const windowEnd = computed(() => {
  const rowsAt = displayRows.value
  const offsets = rowOffsets.value
  const bottom = treeScrollTop.value + Math.max(treeViewport.value, 0) + TREE_OVERSCAN
  let index = windowStart.value
  while (index < rowsAt.length && offsets[index] < bottom) index += 1
  const end = Math.min(rowsAt.length, index + 1)
  return Math.min(rowsAt.length, Math.ceil(end / TREE_WINDOW_STRIDE) * TREE_WINDOW_STRIDE)
})
const windowRows = computed(() => displayRows.value.slice(windowStart.value, windowEnd.value))
const windowOffset = computed(() => rowOffsets.value[windowStart.value] ?? 0)

function ensureRowVisible(key: string, center = false): void {
  const index = displayRows.value.findIndex((row) => row.key === key)
  const el = treeScrollRef.value
  if (index < 0 || !el) return
  // Row offsets are relative to `.tree-body`, but scrollTop is relative to
  // `.tree-scroll` (which also holds the smart bar, pinned section and folder
  // header). Add that gap or the row lands just below the viewport.
  const body = treeRef.value
  const base = body
    ? body.getBoundingClientRect().top - el.getBoundingClientRect().top + el.scrollTop
    : 0
  const top = base + rowOffsets.value[index]
  const bottom = top + displayRowHeight(displayRows.value[index])
  if (center) el.scrollTop = Math.max(0, top - el.clientHeight * 0.38)
  else if (top < el.scrollTop) el.scrollTop = top
  else if (bottom > el.scrollTop + el.clientHeight) el.scrollTop = bottom - el.clientHeight
  treeScrollTop.value = el.scrollTop
}

function onTreeScroll(): void {
  const el = treeScrollRef.value
  if (!el) return
  treeScrollTop.value = el.scrollTop
  // A real user scroll is an explicit navigation; stop re-pinning the burst
  // anchor so the list does not fight the wheel. Programmatic scrollTop writes
  // from restoreTreeAnchor are ignored for one frame.
  if (!treeAnchorProgrammaticScroll) {
    releaseTreeAnchor()
    releaseUpAnchor()
  }
}

// Whether any part of a row is inside the tree viewport. External navigation
// (search, command palette, deep link) should reveal and centre an off-screen
// target; a click on a row the user can already see must not move the list.
function isRowVisible(key: string): boolean {
  const index = displayRows.value.findIndex((row) => row.key === key)
  const el = treeScrollRef.value
  if (index < 0 || !el) return false
  const body = treeRef.value
  const base = body
    ? body.getBoundingClientRect().top - el.getBoundingClientRect().top + el.scrollTop
    : 0
  const top = base + rowOffsets.value[index]
  const bottom = top + displayRowHeight(displayRows.value[index])
  return top < el.scrollTop + el.clientHeight && bottom > el.scrollTop
}

const tabStopKey = computed(() => {
  if (focusedKey.value && rows.value.some((row) => row.key === focusedKey.value)) return focusedKey.value
  const active = rows.value.find((row) => row.note?.id === props.activeId)
  return active?.key ?? rows.value[0]?.key ?? ''
})

const treeTabStopKey = computed(() => {
  const stop = tabStopKey.value
  if (windowRows.value.some((row) => row.key === stop)) return stop
  const rowsAt = displayRows.value
  if (!rowsAt.length) return ''
  // Keep the roving tab stop bucket-stable too. Otherwise a moving tabindex
  // still re-renders every row on scroll even when the window itself holds.
  // Stay on the next bucket boundary only while it is visible; short
  // viewports fall back to the first visible row so the stop never lands on
  // an unmounted or off-screen row.
  const first = offsetAt(treeScrollTop.value)
  const lastVisible = offsetAt(treeScrollTop.value + Math.max(treeViewport.value, 0) - 1)
  const bucketed = Math.ceil(first / TREE_WINDOW_STRIDE) * TREE_WINDOW_STRIDE
  const target = bucketed <= lastVisible ? bucketed : first
  const index = Math.min(windowEnd.value - 1, Math.max(windowStart.value, target))
  return rowsAt[index]?.key ?? windowRows.value[0]?.key ?? ''
})

function indent(depth: number): Record<string, string> {
  return { '--depth': String(depth) }
}

function targetForRow(row: TreeRow): Target | null {
  if (row.folder) return { kind: 'folder', relPath: row.folder.path, name: row.folder.name }
  if (row.note) return { kind: 'note', relPath: row.note.relPath, name: baseName(row.note.relPath), noteId: row.note.id }
  return null
}

function rowLabel(row: TreeRow): string {
  return row.folder?.name ?? row.note?.title ?? ''
}

function isSelected(key: string): boolean {
  return selectedKeys.value.has(key)
}

function setSelection(key: string): void {
  selectedKeys.value = new Set(key ? [key] : [])
  modifierSelection.value = false
  anchorKey = key
}

function toggleSelection(key: string): void {
  const next = new Set(selectedKeys.value)
  if (next.has(key)) next.delete(key)
  else next.add(key)
  selectedKeys.value = next
  modifierSelection.value = true
  anchorKey = key
}

function selectRange(key: string): void {
  const targetIndex = rows.value.findIndex((row) => row.key === key)
  const anchorIndex = rows.value.findIndex((row) => row.key === anchorKey)
  if (targetIndex < 0) return
  if (anchorIndex < 0) {
    setSelection(key)
    modifierSelection.value = true
    return
  }
  const start = Math.min(anchorIndex, targetIndex)
  const end = Math.max(anchorIndex, targetIndex)
  selectedKeys.value = new Set(rows.value.slice(start, end + 1).map((row) => row.key))
  modifierSelection.value = true
  focusedKey.value = key
}

function clearSelection(): void {
  selectedKeys.value = new Set()
  modifierSelection.value = false
  anchorKey = ''
  closeMenu()
}

function selectAllVisible(): void {
  selectedKeys.value = new Set(rows.value.map((row) => row.key))
  modifierSelection.value = true
  anchorKey = rows.value[0]?.key ?? ''
}

function setContextFolder(path: string): void {
  contextFolder.value = path
  try {
    localStorage.setItem(CONTEXT_KEY, path)
  } catch {
    /* Non-critical UI memory. */
  }
}

function openNote(note: NoteMeta, options: { key?: string; select?: boolean } = {}): void {
  if (options.select) setSelection(options.key ?? `n:${note.id}`)
  setContextFolder(parentOf(note.relPath))
  const markingUnread = isNew(note)
  const unreadRows =
    markingUnread && newOnly.value && !filtering.value
      ? captureNewListRows()
      : null
  if (markingUnread) markSeen(note.id)
  if (unreadRows) void nextTick(() => animateNewListChange(unreadRows))
  void router.push(`/note/${note.id}`)
}

function toggle(path: string): void {
  const next = new Set(collapsed.value)
  if (next.has(path)) next.delete(path)
  else next.add(path)
  collapsed.value = next
  persist(COLLAPSED_KEY, [...next])
}

function expandAll(paths: string[]): void {
  const next = new Set(collapsed.value)
  let changed = false
  for (const path of paths) {
    if (next.delete(path)) changed = true
  }
  if (changed) {
    collapsed.value = next
    persist(COLLAPSED_KEY, [...next])
  }
}

function toggleAll(): void {
  // Expand/collapse-all is a structure-level view change. Anchoring a note
  // that sits near the bottom edge (while the top shows collapsed folders)
  // would scroll the list thousands of pixels just to keep that note glued in
  // place. Reset to the top once, like switching grouping, and suppress the
  // row anchor for this patch.
  suppressTreeAnchor()
  const next = allCollapsed.value ? new Set<string>() : new Set(expandableFolderPaths(tree.value))
  collapsed.value = next
  persist(COLLAPSED_KEY, [...next])
  if (treeScrollRef.value) treeScrollRef.value.scrollTop = 0
  treeScrollTop.value = 0
}

const TREE_MOVE = { duration: 300, easing: 'cubic-bezier(.19, 1, .22, 1)' }
const TREE_ENTER = { duration: 240, easing: 'cubic-bezier(.19, 1, .22, 1)' }
let treeRowAnimations: Animation[] = []
let newListRowAnimations: Animation[] = []

function reducedMotion(): boolean {
  return window.matchMedia?.('(prefers-reduced-motion: reduce)').matches ?? false
}

type TreeSnapshot = { rect: DOMRect; el: HTMLElement }

function captureTreeRows(): Map<string, TreeSnapshot> {
  const positions = new Map<string, TreeSnapshot>()
  const root = treeRef.value
  if (!root) return positions
  for (const el of root.querySelectorAll<HTMLElement>('[data-key]')) {
    const key = el.dataset.key
    if (key) positions.set(key, { rect: el.getBoundingClientRect(), el })
  }
  return positions
}

function captureNewListRows(): Map<string, TreeSnapshot> {
  const positions = new Map<string, TreeSnapshot>()
  const root = newListRef.value
  if (!root) return positions
  for (const el of root.querySelectorAll<HTMLElement>('.newlist-row[data-key]')) {
    const key = el.dataset.key
    if (key) positions.set(key, { rect: el.getBoundingClientRect(), el })
  }
  return positions
}

function animateNewListChange(before: Map<string, TreeSnapshot>): void {
  const root = newListRef.value
  if (!root || !before.size || reducedMotion()) return
  for (const animation of newListRowAnimations) animation.cancel()
  newListRowAnimations = []
  for (const previous of root.querySelectorAll(':scope > .newlist-ghost')) previous.remove()

  const current = [...root.querySelectorAll<HTMLElement>('.newlist-row[data-key]')]
  const currentKeys = new Set(current.map((el) => el.dataset.key).filter(Boolean))
  for (const el of current) {
    const key = el.dataset.key
    const previous = key ? before.get(key) : undefined
    if (!previous) continue
    const dy = previous.rect.top - el.getBoundingClientRect().top
    if (Math.abs(dy) < 0.5) continue
    newListRowAnimations.push(
      el.animate([{ transform: `translateY(${dy}px)` }, { transform: 'translateY(0)' }], TREE_MOVE),
    )
  }

  const rootRect = root.getBoundingClientRect()
  for (const [key, previous] of before) {
    if (currentKeys.has(key)) continue
    const ghost = previous.el.cloneNode(true) as HTMLElement
    ghost.classList.add('newlist-ghost')
    ghost.removeAttribute('data-key')
    ghost.removeAttribute('tabindex')
    Object.assign(ghost.style, {
      position: 'absolute',
      left: `${previous.rect.left - rootRect.left}px`,
      top: `${previous.rect.top - rootRect.top}px`,
      width: `${previous.rect.width}px`,
      height: `${previous.rect.height}px`,
      margin: '0',
      pointerEvents: 'none',
      zIndex: '1',
    })
    root.appendChild(ghost)
    const animation = ghost.animate(
      [
        { opacity: 1, transform: 'translateY(0)' },
        { opacity: 0, transform: 'translateY(-4px)' },
      ],
      TREE_ENTER,
    )
    animation.onfinish = () => ghost.remove()
    animation.oncancel = () => ghost.remove()
    newListRowAnimations.push(animation)
  }
}

function animateTreeChange(before: Map<string, TreeSnapshot>, entering: boolean): void {
  const root = treeRef.value
  for (const animation of treeRowAnimations) animation.cancel()
  treeRowAnimations = []
  if (root) for (const previous of root.querySelectorAll(':scope > .tree-ghost')) previous.remove()
  if (!root || !before.size || reducedMotion()) return
  for (const el of root.querySelectorAll<HTMLElement>('[data-key]')) {
    const key = el.dataset.key
    if (!key) continue
    const previous = before.get(key)
    if (previous) {
      const dy = previous.rect.top - el.getBoundingClientRect().top
      if (Math.abs(dy) < 0.5) continue
      treeRowAnimations.push(
        el.animate([{ transform: `translateY(${dy}px)` }, { transform: 'translateY(0)' }], TREE_MOVE),
      )
    } else if (entering) {
      treeRowAnimations.push(
        el.animate(
          [
            { opacity: 0, transform: 'translateY(-4px)' },
            { opacity: 1, transform: 'translateY(0)' },
          ],
          TREE_ENTER,
        ),
      )
    }
  }
}

function collapseGhost(before: Map<string, TreeSnapshot>, removed: Set<string>): void {
  const root = treeRef.value
  if (!root || !removed.size || reducedMotion()) return
  for (const previous of root.querySelectorAll(':scope > .tree-ghost')) previous.remove()
  const items = [...removed].map((key) => before.get(key)).filter((item): item is TreeSnapshot => Boolean(item))
  if (!items.length) return
  const body = root.getBoundingClientRect()
  const top = Math.min(...items.map((item) => item.rect.top))
  const bottom = Math.max(...items.map((item) => item.rect.bottom))
  const host = document.createElement('div')
  host.className = 'tree-ghost'
  host.setAttribute('aria-hidden', 'true')
  host.inert = true
  Object.assign(host.style, {
    position: 'absolute',
    left: '0',
    top: `${top - body.top}px`,
    width: `${body.width}px`,
    height: `${bottom - top}px`,
    overflow: 'hidden',
    pointerEvents: 'none',
    zIndex: '2',
  })
  for (const { rect, el } of items) {
    const clone = el.cloneNode(true) as HTMLElement
    clone.removeAttribute('data-key')
    clone.removeAttribute('tabindex')
    clone.removeAttribute('draggable')
    clone.classList.remove('is-selected', 'is-active', 'is-cut', 'is-dragging')
    Object.assign(clone.style, {
      position: 'absolute',
      left: `${rect.left - body.left}px`,
      top: `${rect.top - top}px`,
      width: `${rect.width}px`,
      height: `${rect.height}px`,
      margin: '0',
    })
    host.appendChild(clone)
  }
  root.appendChild(host)
  const animation = host.animate(
    [
      { height: `${bottom - top}px`, opacity: 1 },
      { height: '0px', opacity: 0 },
    ],
    TREE_MOVE,
  )
  animation.onfinish = () => host.remove()
  animation.oncancel = () => host.remove()
}

function toggleFolder(path: string, key = `d:${path}`): void {
  setContextFolder(path)
  const folder = findFolder(tree.value, path)
  if (folder && isFolderEmpty(folder)) {
    showHint(`「${folder.name}」里还没有笔记，暂时无法展开`)
    return
  }
  const wasCollapsed = collapsed.value.has(path)
  const before = captureTreeRows()
  suppressTreeAnchor(TREE_MOVE.duration + 80)
  const index = rows.value.findIndex((row) => row.key === key)
  const depth = rows.value[index]?.depth ?? 0
  const removed = new Set<string>()
  if (!wasCollapsed) {
    for (let i = index + 1; i < rows.value.length && rows.value[i].depth > depth; i += 1) {
      removed.add(rows.value[i].key)
    }
  }
  toggle(path)
  void nextTick(() => {
    animateTreeChange(before, wasCollapsed)
    if (!wasCollapsed) collapseGhost(before, removed)
    if (!wasCollapsed && focusedKey.value) {
      if (!rows.value.some((row) => row.key === focusedKey.value)) void focusRow(key)
    }
  })
}

function focusFolder(path: string): void {
  setContextFolder(path)
  if (!path) {
    if (treeScrollRef.value) treeScrollRef.value.scrollTop = 0
    treeScrollTop.value = 0
    return
  }
  expandAll(ancestorPaths(`${path}/x.md`))
  void nextTick(() => focusRow(`d:${path}`))
}

function onRevealFolder(event: Event): void {
  if (!props.active) return
  const path = String((event as CustomEvent<string>).detail ?? '')
  focusFolder(path)
}

function onNewNote(): void {
  if (!props.active) return
  void createNote()
}

function onNewFolder(): void {
  if (!props.active) return
  void createFolder()
}

async function focusRow(key: string): Promise<void> {
  ensureRowVisible(key)
  focusedKey.value = key
  await nextTick()
  const el = treeRef.value?.querySelector<HTMLElement>(`[data-key="${CSS.escape(key)}"]`)
  if (!el) return
  el.focus({ preventScroll: true })
  el.scrollIntoView({ block: 'nearest' })
}

function openRow(row: TreeRow): void {
  focusedKey.value = row.key
  if (row.folder) toggleFolder(row.folder.path, row.key)
  else if (row.note) openNote(row.note, { key: row.key, select: true })
}

function onRowClick(event: MouseEvent, row: TreeRow): void {
  if (!targetForRow(row)) return
  if (event.shiftKey) {
    selectRange(row.key)
    focusedKey.value = row.key
    return
  }
  if (event.metaKey || event.ctrlKey) {
    toggleSelection(row.key)
    focusedKey.value = row.key
    return
  }
  if (row.folder) {
    clearSelection()
    focusedKey.value = row.key
    toggleFolder(row.folder.path, row.key)
    return
  }
  setSelection(row.key)
  focusedKey.value = row.key
  if (row.note) openNote(row.note)
}

function onRowKeydown(event: KeyboardEvent, row: TreeRow): void {
  if (event.isComposing || event.altKey) return
  const mod = event.metaKey || event.ctrlKey
  const index = rows.value.findIndex((item) => item.key === row.key)
  const targets = selectedKeys.value.has(row.key)
    ? selectedTargets.value
    : [targetForRow(row)].filter((item): item is Target => Boolean(item))
  const focusAt = (next: number, select = true): void => {
    const target = rows.value[next]
    if (!target) return
    event.preventDefault()
    if (select) setSelection(target.key)
    void focusRow(target.key)
  }
  const key = event.key.toLowerCase()
  if (mod && key === 'a') {
    event.preventDefault()
    selectAllVisible()
    return
  }
  if (mod && key === 'c') {
    event.preventDefault()
    event.stopPropagation()
    copyEntries(targets, 'copy')
    return
  }
  if (mod && key === 'x') {
    event.preventDefault()
    event.stopPropagation()
    copyEntries(targets, 'cut')
    return
  }
  if (mod && key === 'v') {
    event.preventDefault()
    event.stopPropagation()
    void pasteInto(pasteFolderForRow(row))
    return
  }
  if (mod && key === 'd') {
    event.preventDefault()
    event.stopPropagation()
    void duplicateTargets(targets)
    return
  }
  if (mod) return

  switch (event.key) {
    case 'ArrowDown': {
      const next = Math.min(rows.value.length - 1, index + 1)
      if (event.shiftKey) {
        selectRange(rows.value[next]?.key ?? row.key)
        focusAt(next, false)
      } else {
        focusAt(next)
      }
      return
    }
    case 'ArrowUp': {
      const prev = Math.max(0, index - 1)
      if (event.shiftKey) {
        selectRange(rows.value[prev]?.key ?? row.key)
        focusAt(prev, false)
      } else {
        focusAt(prev)
      }
      return
    }
    case 'Home':
      if (event.shiftKey) {
        selectRange(rows.value[0]?.key ?? row.key)
        focusAt(0, false)
      } else {
        focusAt(0)
      }
      return
    case 'End':
      if (event.shiftKey) {
        selectRange(rows.value[rows.value.length - 1]?.key ?? row.key)
        focusAt(rows.value.length - 1, false)
      } else {
        focusAt(rows.value.length - 1)
      }
      return
    case 'ArrowRight':
      if (!row.folder) return
      event.preventDefault()
      if (isFolderEmpty(row.folder) || collapsed.value.has(row.folder.path)) toggleFolder(row.folder.path, row.key)
      else {
        const child = rows.value[index + 1]
        if (child && child.depth > row.depth) {
          setSelection(child.key)
          void focusRow(child.key)
        }
      }
      return
    case 'ArrowLeft': {
      event.preventDefault()
      if (row.folder && !isFolderEmpty(row.folder) && !collapsed.value.has(row.folder.path)) {
        toggleFolder(row.folder.path, row.key)
        return
      }
      for (let i = index - 1; i >= 0; i -= 1) {
        if (rows.value[i].depth < row.depth) {
          setSelection(rows.value[i].key)
          void focusRow(rows.value[i].key)
          return
        }
      }
      return
    }
    case 'Enter':
      event.preventDefault()
      if (row.folder) {
        toggleFolder(row.folder.path, row.key)
        return
      }
      setSelection(row.key)
      openRow(row)
      return
    case ' ':
      event.preventDefault()
      toggleSelection(row.key)
      return
    case 'F2': {
      const target = targetForRow(row)
      if (target) {
        event.preventDefault()
        void startRename(target)
      }
      return
    }
    case 'Delete': {
      if (targets.length) {
        event.preventDefault()
        remove(targets)
      }
      return
    }
    case 'p':
    case 'P':
      if (row.note) {
        event.preventDefault()
        togglePin(row.note.id)
      }
      return
    case 'm':
    case 'M': {
      if (targets.length) {
        event.preventDefault()
        startMove(targets)
      }
      return
    }
    default: {
      if (event.key.length !== 1) return
      window.clearTimeout(typeaheadTimer)
      typeahead += event.key.toLowerCase()
      typeaheadTimer = window.setTimeout(() => {
        typeahead = ''
      }, 600)
      const start = index + 1
      const ordered = [...rows.value.slice(start), ...rows.value.slice(0, start)]
      const found = ordered.find((item) => rowLabel(item).toLowerCase().startsWith(typeahead))
      if (found) {
        event.preventDefault()
        setSelection(found.key)
        void focusRow(found.key)
      }
    }
  }
}

async function loadFolders(): Promise<void> {
  const seq = ++foldersSeq
  try {
    const next = await api.listFolders()
    if (seq !== foldersSeq) return
    folders.value = next
  } catch {
    if (seq !== foldersSeq) return
    folders.value = []
  } finally {
    if (seq === foldersSeq) foldersLoaded.value = true
  }
}

function errorText(error: unknown): string {
  return api.errorText(error)
}

function showToast(text: string, undo?: () => void, duration = 8000): void {
  toast.value = { text, undo }
  window.clearTimeout(toastTimer)
  toastTimer = window.setTimeout(() => {
    toast.value = null
  }, duration)
}

function showHint(text: string): void {
  showToast(text, undefined, 3600)
}

async function runUndo(): Promise<void> {
  const action = toast.value?.undo
  toast.value = null
  if (!action) return
  try {
    await action()
    showToast('已撤销')
  } catch (error) {
    showToast(errorText(error))
  }
}

function setSort(value: SortMode): void {
  sort.value = value
  persist(SORT_KEY, value)
  sortOpen.value = false
}

function toggleSortPop(): void {
  closeMenu()
  sortOpen.value = !sortOpen.value
}

function setGrouping(value: Grouping): void {
  suppressTreeAnchor()
  grouping.value = value
  persist(GROUPING_KEY, value)
  if (value !== 'folder') newOnly.value = false
  sortOpen.value = false
  clearSelection()
  if (treeScrollRef.value) treeScrollRef.value.scrollTop = 0
  treeScrollTop.value = 0
}

function toggleUpOrder(): void {
  upOrder.value = upOrder.value === 'desc' ? 'asc' : 'desc'
  persist(UP_ORDER_KEY, upOrder.value)
}

function toggleUpGroup(name: string): void {
  const next = new Set(upCollapsed.value)
  if (next.has(name)) next.delete(name)
  else next.add(name)
  upCollapsed.value = next
  persist(UP_COLLAPSED_KEY, [...next])
}

function togglePin(id: string): void {
  captureTreeAnchorFor(() => {
    const next = pinned.value.includes(id)
      ? pinned.value.filter((item) => item !== id)
      : [...pinned.value, id]
    pinned.value = next
    persist(PINNED_KEY, next)
  })
}

function isPinned(id: string): boolean {
  return pinned.value.includes(id)
}

function togglePinnedOpen(): void {
  const scroll = treeScrollRef.value
  const header = scroll?.querySelector<HTMLElement>('.pinned .section-label')
  const scrollRect = scroll?.getBoundingClientRect()
  const headerRect = header?.getBoundingClientRect()
  const headerVisible =
    !!scrollRect &&
    !!headerRect &&
    headerRect.bottom > scrollRect.top &&
    headerRect.top < scrollRect.bottom

  if (!pinnedOpen.value && headerVisible) {
    // Expanding from a visible header is an accordion change. Keep that header
    // in place and let the added rows push the file tree down. Re-pinning the
    // file tree here would scroll the newly revealed favorites above the view.
    releaseTreeAnchor()
    pinnedOpen.value = !pinnedOpen.value
  } else {
    captureTreeAnchorFor(() => {
      pinnedOpen.value = !pinnedOpen.value
    })
  }
  persist(PINNED_OPEN_KEY, pinnedOpen.value)
}

function toggleNewOnly(): void {
  suppressTreeAnchor()
  newOnly.value = !newOnly.value
  if (newOnly.value) {
    query.value = ''
    clearSelection()
  }
  if (treeScrollRef.value) treeScrollRef.value.scrollTop = 0
  treeScrollTop.value = 0
}

function focusSearch(): void {
  if (!props.active) return
  searchInput.value?.focus()
  searchInput.value?.select()
}

function toggleSearchGroup(path: string): void {
  const next = new Set(searchCollapsed.value)
  if (next.has(path)) next.delete(path)
  else next.add(path)
  searchCollapsed.value = next
  searchActiveIndex.value = -1
}

function moveSearch(delta: number): void {
  const list = visibleSearchNotes.value
  if (!list.length) return
  const current = searchActiveIndex.value
  const next = current < 0
    ? (delta > 0 ? 0 : list.length - 1)
    : (current + delta + list.length) % list.length
  searchActiveIndex.value = next
  void nextTick(() => {
    document.getElementById(`side-search-${list[next].id}`)?.scrollIntoView({ block: 'nearest' })
  })
}

function openActiveSearch(): void {
  const list = visibleSearchNotes.value
  if (!list.length) return
  openNote(list[Math.max(0, searchActiveIndex.value)] ?? list[0])
}

function searchIndex(note: NoteMeta): number {
  return visibleSearchNotes.value.findIndex((item) => item.id === note.id)
}

async function refreshLibrary(): Promise<void> {
  if (refreshing.value) return
  refreshing.value = true
  try {
    await refreshNotes()
    await loadFolders()
    showToast('已刷新笔记库')
  } catch (error) {
    showToast(errorText(error))
  } finally {
    refreshing.value = false
  }
}

async function createNote(parent = contextFolder.value): Promise<void> {
  menu.value = null
  menuOpen = false
  if (grouping.value !== 'folder') setGrouping('folder')
  try {
    const created = await api.createNote(parent, '未命名笔记')
    setContextFolder(parent)
    expandAll(ancestorPaths(created.relPath))
    await refreshNotes()
    await loadFolders()
    await router.push(`/note/${created.id}`)
    await startRename({
      kind: 'note',
      relPath: created.relPath,
      name: baseName(created.relPath),
      noteId: created.id,
    })
  } catch (error) {
    showToast(errorText(error))
  }
}

async function createFolder(parent = contextFolder.value): Promise<void> {
  menu.value = null
  menuOpen = false
  if (grouping.value !== 'folder') setGrouping('folder')
  try {
    const relPath = await api.createFolder(parent, '新建文件夹')
    setContextFolder(parent)
    expandAll(ancestorPaths(relPath))
    await loadFolders()
    await startRename({ kind: 'folder', relPath, name: baseName(relPath) })
  } catch (error) {
    showToast(errorText(error))
  }
}

async function startRename(target: Target): Promise<void> {
  menu.value = null
  menuOpen = false
  sortOpen.value = false
  if (target.kind === 'root') return
  const key = target.kind === 'folder' ? `d:${target.relPath}` : `n:${target.noteId}`
  setSelection(key)
  expandAll(ancestorPaths(target.relPath))
  await nextTick()
  renaming.value = { relPath: target.relPath, kind: target.kind, name: target.name }
  renameValue.value = baseName(target.relPath)
  await nextTick()
  renameInput.value?.focus()
  renameInput.value?.select()
}

function cancelRename(): void {
  renaming.value = null
}

async function commitRename(): Promise<void> {
  const target = renaming.value
  if (!target) return
  const value = renameValue.value.trim()
  renaming.value = null
  if (!value || value === baseName(target.relPath)) return
  try {
    const report = await api.renameEntry(target.relPath, value)
    await refreshNotes()
    await loadFolders()
    setContextFolder(parentOf(report.relPath))
    if (target.kind === 'folder') setSelection(`d:${report.relPath}`)
    else {
      const note = props.notes.find((item) => item.relPath === report.relPath)
      if (note) setSelection(`n:${note.id}`)
    }
    const text = report.linksRewritten > 0
      ? `改名完成，更新了 ${report.linksRewritten} 处链接`
      : '已重命名'
    showToast(text, async () => {
      await api.renameEntry(report.relPath, baseName(target.relPath))
      await refreshNotes()
      await loadFolders()
    })
  } catch (error) {
    showToast(errorText(error))
  }
}

function remove(targets: Target[]): void {
  menu.value = null
  menuOpen = false
  const normalized = normalizeTargets(targets)
  if (normalized.length) pendingDelete.value = normalized
}

async function confirmDelete(): Promise<void> {
  const targets = pendingDelete.value
  pendingDelete.value = null
  if (!targets?.length) return
  const deleted: Array<{ target: Target; trashPath: string }> = []
  const errors: string[] = []
  for (const target of targets) {
    if (target.kind === 'root') continue
    try {
      const result = await api.deleteEntry(target.relPath)
      deleted.push({ target, trashPath: result.trashPath })
    } catch (error) {
      errors.push(errorText(error))
    }
  }
  const activeDeleted = targets.some((target) => target.kind === 'note' && target.noteId === props.activeId)
  const next = props.notes.find((note) => !targets.some((target) => target.noteId === note.id))
  await refreshNotes()
  await loadFolders()
  selectedKeys.value = new Set()
  anchorKey = ''
  if (activeDeleted) void router.push(next ? `/note/${next.id}` : '/note')
  if (!deleted.length) {
    showToast(errors[0] || '删除失败')
    return
  }
  const text = targets.length === 1 ? `已删除「${targets[0].name}」` : `已删除 ${deleted.length} 项`
  showToast(errors.length ? `${text}，${errors.length} 项失败` : text, async () => {
    for (const item of [...deleted].reverse()) {
      await api.restoreEntry(item.trashPath, item.target.relPath)
    }
    await refreshNotes()
    await loadFolders()
  })
}

const moveChoices = computed<MoveChoice[]>(() => {
  const targets = moving.value
  if (!targets?.length) return []
  const foldersMoving = targets.filter((target) => target.kind === 'folder').map((target) => target.relPath)
  const paths = ['', ...folderPaths(tree.value)].filter((path) =>
    !foldersMoving.some((folder) => path === folder || path.startsWith(`${folder}/`)),
  )
  return paths
    .filter((path) => !targets.every((target) => parentOf(target.relPath) === path))
    .map((path) => {
      const prefix = path ? `${path}/` : ''
      return {
        path,
        label: path || '笔记库（根目录）',
        depth: path ? path.split('/').length - 1 : 0,
        count: props.notes.filter((note) => (path ? note.relPath.startsWith(prefix) : true)).length,
      }
    })
})

function startMove(targets: Target[]): void {
  menu.value = null
  menuOpen = false
  const normalized = normalizeTargets(targets)
  if (normalized.length) moving.value = normalized
}

async function commitMove(folderPath: string): Promise<void> {
  const targets = moving.value
  moving.value = null
  if (!targets?.length) return
  const moved: Array<{ target: Target; relPath: string; links: number }> = []
  const errors: string[] = []
  for (const target of targets) {
    try {
      const report = await api.moveEntry(target.relPath, folderPath)
      moved.push({ target, relPath: report.relPath, links: report.linksRewritten })
    } catch (error) {
      errors.push(errorText(error))
    }
  }
  expandAll([folderPath])
  await refreshNotes()
  await loadFolders()
  selectedKeys.value = new Set()
  anchorKey = ''
  if (!moved.length) {
    showToast(errors[0] || '移动失败')
    return
  }
  const links = moved.reduce((sum, item) => sum + item.links, 0)
  const text = `${moved.length === 1 ? `已移动「${moved[0].target.name}」` : `已移动 ${moved.length} 项`}${links ? `，更新了 ${links} 处链接` : ''}`
  showToast(errors.length ? `${text}，${errors.length} 项失败` : text, async () => {
    for (const item of [...moved].reverse()) {
      await api.moveEntry(item.relPath, parentOf(item.target.relPath))
    }
    await refreshNotes()
    await loadFolders()
  })
}

function clipboardTargets(targets: Target[]): Target[] {
  return normalizeTargets(targets).filter((target) => target.kind !== 'root')
}

function selectionLabel(targets: Target[]): string {
  return targets.length === 1 ? `「${targets[0].name}」` : `${targets.length} 项`
}

function copyEntries(targets: Target[], mode: ClipMode): void {
  menu.value = null
  menuOpen = false
  const normalized = clipboardTargets(targets)
  if (!normalized.length) return
  clipboardEntries.value = { mode, targets: normalized }
  showToast(`${mode === 'copy' ? '已复制' : '已剪切'}${selectionLabel(normalized)} · 到目标文件夹按 Ctrl+V`)
}

function focusedFolder(): string {
  const target = targetByKey.value.get(focusedKey.value)
  if (target?.kind === 'folder') return target.relPath
  if (target?.kind === 'note') return parentOf(target.relPath)
  return contextFolder.value
}

function pasteFolderForRow(row: TreeRow): string {
  if (row.folder) return row.folder.path
  if (row.note) return parentOf(row.note.relPath)
  return contextFolder.value
}

function pasteBlockedReason(target: Target, folderPath: string): string {
  if (
    target.kind === 'folder'
    && (folderPath === target.relPath || folderPath.startsWith(`${target.relPath}/`))
  ) {
    return '不能把文件夹粘贴到它自己里面'
  }
  return ''
}

async function revealPasted(made: Array<{ target: Target; relPath: string }>): Promise<void> {
  const first = made[0]
  if (!first) return
  expandAll(ancestorPaths(first.relPath))
  await nextTick()
  const note = props.notes.find((item) => item.relPath === first.relPath)
  const key = note ? `n:${note.id}` : `d:${first.relPath}`
  setSelection(key)
  focusedKey.value = key
  ensureRowVisible(key, true)
}

async function pasteInto(folderPath: string): Promise<void> {
  menu.value = null
  menuOpen = false
  const current = clipboardEntries.value
  if (!current?.targets.length) return
  const destination = folderPath.trim().replace(/^\/+|\/+$/g, '')
  const blocked = current.targets
    .map((target) => pasteBlockedReason(target, destination))
    .find(Boolean)
  const items = current.targets.filter((target) => {
    if (pasteBlockedReason(target, destination)) return false
    return current.mode === 'cut' ? parentOf(target.relPath) !== destination : true
  })
  if (!items.length) {
    showToast(blocked || '已经在目标文件夹里了')
    return
  }

  const made: Array<{ target: Target; relPath: string }> = []
  const errors: string[] = []
  for (const target of items) {
    try {
      const report = current.mode === 'copy'
        ? await api.copyEntry(target.relPath, destination)
        : { relPath: (await api.moveEntry(target.relPath, destination)).relPath }
      made.push({ target, relPath: report.relPath })
    } catch (error) {
      errors.push(errorText(error))
    }
  }
  if (current.mode === 'cut') {
    const failed = current.targets.filter(
      (target) => !made.some((item) => item.target.relPath === target.relPath),
    )
    clipboardEntries.value = failed.length ? { mode: 'cut', targets: failed } : null
  }

  expandAll([destination])
  await refreshNotes()
  await loadFolders()
  setContextFolder(destination)
  await revealPasted(made)
  if (!made.length) {
    showToast(errors[0] || '粘贴失败')
    return
  }

  const verb = current.mode === 'copy' ? '已粘贴' : '已移动'
  const text = `${verb}${selectionLabel(made.map((item) => item.target))}${errors.length ? `，${errors.length} 项失败` : ''}`
  showToast(text, async () => {
    for (const item of [...made].reverse()) {
      if (current.mode === 'copy') await api.deleteEntry(item.relPath)
      else await api.moveEntry(item.relPath, parentOf(item.target.relPath))
    }
    await refreshNotes()
    await loadFolders()
  })
}

async function duplicateTargets(targets: Target[]): Promise<void> {
  menu.value = null
  menuOpen = false
  const normalized = clipboardTargets(targets)
  if (!normalized.length) return
  const made: Array<{ target: Target; relPath: string }> = []
  const errors: string[] = []
  for (const target of normalized) {
    try {
      const report = await api.duplicateEntry(target.relPath, parentOf(target.relPath))
      made.push({ target, relPath: report.relPath })
    } catch (error) {
      errors.push(errorText(error))
    }
  }
  if (!made.length) {
    showToast(errors[0] || '创建副本失败')
    return
  }

  expandAll([parentOf(made[0].relPath)])
  await refreshNotes()
  await loadFolders()
  await revealPasted(made)
  const text = made.length === 1
    ? `已创建「${baseName(made[0].relPath)}」`
    : `已创建 ${made.length} 个副本`
  showToast(errors.length ? `${text}，${errors.length} 项失败` : text, async () => {
    for (const item of [...made].reverse()) await api.deleteEntry(item.relPath)
    await refreshNotes()
    await loadFolders()
  })
}

function absolutePath(target: Target): string {
  const root = (library.vault ?? '').replace(/[\\/]+$/, '')
  if (!root) return target.relPath
  const separator = root.includes('\\') ? '\\' : '/'
  return `${root}${separator}${target.relPath.replaceAll('/', separator)}`
}

async function copyPaths(targets: Target[]): Promise<void> {
  menu.value = null
  menuOpen = false
  const normalized = normalizeTargets(targets)
  const text = normalized.map(absolutePath).join('\n')
  if (!text) return
  try {
    await writeText(text)
  } catch {
    await navigator.clipboard.writeText(text)
  }
  showToast(normalized.length > 1 ? `已复制 ${normalized.length} 个路径` : '已复制完整路径')
}

async function revealTarget(target: Target): Promise<void> {
  menu.value = null
  menuOpen = false
  try {
    await api.revealEntry(target.relPath)
  } catch (error) {
    showToast(errorText(error))
  }
}

function clearDragExpand(): void {
  window.clearTimeout(dragExpandTimer)
  dragExpandTimer = undefined
  dragExpandPath = ''
}

function movableDropTargets(folderPath: string): Target[] {
  return (drag.value?.targets ?? []).filter((target) => {
    if (target.kind === 'folder' && (folderPath === target.relPath || folderPath.startsWith(`${target.relPath}/`))) {
      return false
    }
    return parentOf(target.relPath) !== folderPath
  })
}

function canDrop(folderPath: string): boolean {
  return movableDropTargets(folderPath).length > 0
}

function onDragStart(event: DragEvent, target: Target, key: string): void {
  if (!selectedKeys.value.has(key)) setSelection(key)
  const targets = selectedKeys.value.has(key) ? selectedTargets.value : [target]
  drag.value = { targets, primary: target }
  focusedKey.value = key
  if (event.dataTransfer) {
    event.dataTransfer.effectAllowed = 'move'
    event.dataTransfer.setData('text/plain', targets.map((item) => item.relPath).join('\n'))
  }
}

function onDragEnd(): void {
  drag.value = null
  dropTarget.value = null
  clearDragExpand()
  // Dragging a single target is a transient operation. Do not leave an
  // invisible selection behind for the next keyboard command.
  if (!modifierSelection.value) clearSelection()
}

function onDragOver(event: DragEvent, folderPath: string): void {
  if (!canDrop(folderPath)) return
  event.preventDefault()
  if (event.dataTransfer) event.dataTransfer.dropEffect = 'move'
  dropTarget.value = folderPath
  if (folderPath && collapsed.value.has(folderPath) && !isFolderEmpty(findFolder(tree.value, folderPath))) {
    if (dragExpandPath !== folderPath) {
      clearDragExpand()
      dragExpandPath = folderPath
      dragExpandTimer = window.setTimeout(() => {
        if (!drag.value || dropTarget.value !== folderPath) return
        const next = new Set(collapsed.value)
        next.delete(folderPath)
        collapsed.value = next
        persist(COLLAPSED_KEY, [...next])
      }, 650)
    }
  }
}

function onDragLeave(folderPath: string): void {
  if (dropTarget.value === folderPath) dropTarget.value = null
}

function onDrop(event: DragEvent, folderPath: string): void {
  event.preventDefault()
  event.stopPropagation()
  const current = drag.value
  const targets = current ? movableDropTargets(folderPath) : []
  dropTarget.value = null
  clearDragExpand()
  drag.value = null
  if (!targets.length) return
  moving.value = normalizeTargets(targets)
  void commitMove(folderPath)
}

function onTreeDragOver(event: DragEvent): void {
  const el = treeScrollRef.value
  if (!el || !drag.value) return
  const rect = el.getBoundingClientRect()
  const edge = 34
  if (event.clientY < rect.top + edge) el.scrollTop -= 9
  else if (event.clientY > rect.bottom - edge) el.scrollTop += 9
}

function menuFolder(): Target | undefined {
  return menu.value?.targets.find((target) => target.kind === 'folder')
}

const menuFolderNode = computed(() => {
  const target = menuFolder()
  return target ? findFolder(tree.value, target.relPath) : null
})

function menuNote(): Target | undefined {
  return menu.value?.targets.find((target) => target.kind === 'note')
}

function menuNoteMeta(): NoteMeta | undefined {
  const target = menuNote()
  return target?.noteId ? props.notes.find((note) => note.id === target.noteId) : undefined
}

function openNoteFromMenu(note: NoteMeta | undefined): void {
  closeMenu()
  if (note) openNote(note)
}

function placeMenu(x: number, y: number, target: Target, targets: Target[]): void {
  sortOpen.value = false
  menu.value = { x, y, target, targets: normalizeTargets(targets) }
  menuOpen = true
  void nextTick(() => {
    const element = document.querySelector<HTMLElement>('.ctx')
    if (!element) return
    const rect = element.getBoundingClientRect()
    const margin = 8
    // Flip toward the available side first, then clamp. A long context menu
    // opened near the top can be taller than the space above the pointer, so
    // flipping alone would still place its first items off-screen.
    let nextX = x + rect.width > window.innerWidth - margin ? x - rect.width : x
    let nextY = y + rect.height > window.innerHeight - margin ? y - rect.height : y
    nextX = Math.max(margin, Math.min(nextX, window.innerWidth - rect.width - margin))
    nextY = Math.max(margin, Math.min(nextY, window.innerHeight - rect.height - margin))
    if (nextX !== menu.value?.x || nextY !== menu.value?.y) {
      menu.value = { ...menu.value!, x: nextX, y: nextY }
    }
    element.querySelector<HTMLButtonElement>('button:not(:disabled)')?.focus()
  })
}

function openMenu(event: MouseEvent, target: Target, key = ''): void {
  event.preventDefault()
  event.stopPropagation()
  if (key) {
    if (!selectedKeys.value.has(key)) setSelection(key)
    anchorKey = key
    focusedKey.value = key
  } else if (target.kind === 'root') {
    clearSelection()
  }
  const targets = target.kind === 'root' ? [target] : selectedTargets.value.length ? selectedTargets.value : [target]
  placeMenu(event.clientX, event.clientY, target, targets)
}

function openHeaderMenu(event: MouseEvent): void {
  event.preventDefault()
  event.stopPropagation()
  const rect = (event.currentTarget as HTMLElement).getBoundingClientRect()
  placeMenu(
    rect.right - 210,
    rect.bottom + 4,
    { kind: 'root', relPath: '', name: '笔记库' },
    [{ kind: 'root', relPath: '', name: '笔记库' }],
  )
}

function closeMenu(): void {
  if (!menuOpen) return
  menu.value = null
  menuOpen = false
  // A context menu selects its target so the menu items can resolve paths.
  // That targeting is temporary: leaving the menu must not leave a folder
  // (or a stale note) selected for the next keyboard command.
  if (!modifierSelection.value && selectedKeys.value.size === 1) {
    selectedKeys.value = new Set()
    anchorKey = ''
  }
}

function closeFloating(): void {
  closeMenu()
  sortOpen.value = false
}

function onMenuKeydown(event: KeyboardEvent): void {
  event.stopPropagation()
  const items = [...document.querySelectorAll<HTMLButtonElement>('.ctx button:not([disabled])')]
  if (!items.length) return
  const current = items.indexOf(document.activeElement as HTMLButtonElement)
  if (event.key === 'ArrowDown') {
    event.preventDefault()
    items[(current + 1) % items.length]?.focus()
  } else if (event.key === 'ArrowUp') {
    event.preventDefault()
    items[(current - 1 + items.length) % items.length]?.focus()
  } else if (event.key === 'Escape') {
    event.preventDefault()
    closeMenu()
    if (menuReturnKey) void focusRow(menuReturnKey)
  }
}

function onWindowKeydown(event: KeyboardEvent): void {
  if (!props.active) return
  if (event.defaultPrevented) return
  const target = event.target instanceof Element ? event.target : null
  const typing = target?.closest('input, textarea, select, [contenteditable="true"]')
  const mod = event.metaKey || event.ctrlKey
  if (mod && !typing && event.key.toLowerCase() === 'n') {
    event.preventDefault()
    if (event.shiftKey) void createFolder()
    else void createNote()
    return
  }
  if (mod && !typing && event.key.toLowerCase() === 'v' && hasClipboard.value) {
    const active = document.activeElement
    if (active instanceof Element && active.closest('.library-sidebar')) {
      event.preventDefault()
      void pasteInto(focusedFolder())
    }
    return
  }
  if (event.key !== 'Escape') return
  if (menuOpen) {
    closeMenu()
    if (menuReturnKey) void focusRow(menuReturnKey)
    return
  }
  if (sortOpen.value) {
    sortOpen.value = false
    return
  }
  if (moving.value) {
    moving.value = null
    return
  }
  if (pendingDelete.value) {
    pendingDelete.value = null
    return
  }
  if (renaming.value) {
    cancelRename()
    return
  }
  if (selectedKeys.value.size) clearSelection()
}

onMounted(() => {
  void loadFolders()
  document.addEventListener('click', closeFloating)
  window.addEventListener('keydown', onWindowKeydown)
  window.addEventListener('yb-focus-search', focusSearch)
  window.addEventListener('yb-reveal-folder', onRevealFolder)
  window.addEventListener('yb-new-note', onNewNote)
  window.addEventListener('yb-new-folder', onNewFolder)
  const el = treeScrollRef.value
  if (el) {
    measureTreeRowHeight()
    treeViewport.value = el.clientHeight
    treeResizeObserver = new ResizeObserver(() => {
      measureTreeRowHeight()
      const height = el.clientHeight
      // v-show keeps the tree mounted on plugin routes. Its display:none
      // measurement is 0; keep the last real viewport so returning restores
      // the same virtual window instead of collapsing and rebuilding it.
      if (height > 0 && height !== treeViewport.value) treeViewport.value = height
    })
    treeResizeObserver.observe(el)
  }
  // The immediate watcher can run before the virtual tree has a real
  // scroll container. Re-run once refs are mounted so a cold start still
  // lands on the note currently open in the reading pane.
  void nextTick(() => {
    measureTreeRowHeight()
    suppressTreeAnchor(400)
    revealedFor = ''
    revealActiveNote()
  })
})

onBeforeUnmount(() => {
  document.removeEventListener('click', closeFloating)
  window.removeEventListener('keydown', onWindowKeydown)
  window.removeEventListener('yb-focus-search', focusSearch)
  window.removeEventListener('yb-reveal-folder', onRevealFolder)
  window.removeEventListener('yb-new-note', onNewNote)
  window.removeEventListener('yb-new-folder', onNewFolder)
  window.clearTimeout(toastTimer)
  window.clearTimeout(searchTimer)
  treeResizeObserver?.disconnect()
  for (const animation of newListRowAnimations) animation.cancel()
})

watch(
  () => props.activeId,
  (id) => {
    if (id) markSeen(id)
  },
  { immediate: true },
)

watch(
  () => props.notes,
  () => void loadFolders(),
)

watch(query, (value) => {
  suppressTreeAnchor(260)
  if (treeScrollRef.value) treeScrollRef.value.scrollTop = 0
  treeScrollTop.value = 0
  selectedKeys.value = new Set()
  searchActiveIndex.value = -1
  searchCollapsed.value = new Set()
  anchorKey = ''
  window.clearTimeout(searchTimer)
  const text = value.trim()
  if (!text) {
    searchResults.value = []
    searchLoading.value = false
    return
  }
  searchLoading.value = true
  searchTimer = window.setTimeout(async () => {
    try {
      searchResults.value = await api.searchNotes(text)
    } catch {
      searchResults.value = []
    } finally {
      searchActiveIndex.value = -1
      searchLoading.value = false
    }
  }, 140)
})

function revealActiveNote(): void {
  // Hidden on plugin routes; scrolling a display:none tree writes 0 and would
  // lose the reading position. Reveal again on the next real note navigation.
  if (!props.active) return
  // Wait until notes and folders are both settled; otherwise the active row
  // is resolved against an empty tree and never scrolled to after data lands.
  if (!treeReady.value) return
  const id = props.activeId
  if (!id || id === revealedFor) return
  // The unread view does not render the virtual file tree. Its rows share the
  // outer scroll container, so applying a tree-row offset here makes the
  // visible list jump when opening a note.
  if (grouping.value !== 'folder' || newOnly.value) {
    revealedFor = ''
    return
  }
  const note = props.notes.find((item) => item.id === id)
  if (!note) return
  revealedFor = id
  // A note switch may expand ancestors or scroll to an off-screen row; that is
  // an explicit navigation, not a data refresh to anchor against.
  suppressTreeAnchor(400)
  setContextFolder(parentOf(note.relPath))
  expandAll(ancestorPaths(note.relPath))
  void nextTick(() => {
    const active = rows.value.find((row) => row.note?.id === id)
    if (!active) return
    focusedKey.value = active.key
    if (!isRowVisible(active.key)) ensureRowVisible(active.key, true)
  })
}

watch(
  () => [props.activeId, props.notes, grouping.value, treeReady.value] as const,
  () => revealActiveNote(),
  { immediate: true },
)

// Data refreshes (index idle, watcher deltas, rename/move, delete/undo) replace
// the row model. Capture before the patch and restore after it so the user's
// reading position survives insertions, removals and re-sorts above the viewport.
watch(
  displayRows,
  (_rows, prevRows) => {
    captureTreeAnchor(prevRows)
    scheduleTreeAnchorRestore()
  },
  { flush: 'pre' },
)

watch(
  upGroups,
  () => {
    captureUpAnchor()
    scheduleUpAnchorRestore()
  },
  { flush: 'pre' },
)
</script>

<template>
  <div class="side-nav library-sidebar">
    <header class="side-head">
      <div class="side-brand">
        <div class="side-title-row">
          <h2 class="side-title">笔记库</h2>
          <span class="side-total">{{ notes.length }} 篇</span>
        </div>
      </div>
      <div class="side-head-actions">
        <button type="button" class="side-tool" title="新建文件夹 (Ctrl+Shift+N)" @click="createFolder()">
          <FolderPlus :size="15" :stroke-width="1.7" />
        </button>
        <button type="button" class="side-tool" title="更多笔记库操作" @click="openHeaderMenu">
          <MoreHorizontal :size="16" :stroke-width="1.7" />
        </button>
      </div>
    </header>

    <div class="side-filter-wrap">
      <Search class="search-icon" :size="14" :stroke-width="1.7" aria-hidden="true" />
      <input
        ref="searchInput"
        v-model="query"
        class="side-filter"
        type="search"
        placeholder="搜索标题、路径或正文…"
        aria-label="搜索笔记"
        @keydown.esc.prevent.stop="query = ''"
        @keydown.down.prevent="moveSearch(1)"
        @keydown.up.prevent="moveSearch(-1)"
        @keydown.enter.prevent="openActiveSearch()"
      />
      <button v-if="query" type="button" class="side-clear" title="清除搜索" aria-label="清除搜索" @click="query = ''">
        <X :size="13" :stroke-width="1.8" />
      </button>
    </div>

    <div v-if="!filtering" class="side-view-bar">
      <div class="side-view-switch" role="tablist" aria-label="笔记库视图">
        <button
          type="button"
          :class="{ 'is-active': grouping === 'folder' }"
          :aria-selected="grouping === 'folder'"
          role="tab"
          @click="setGrouping('folder')"
        >
          <FileText :size="13" :stroke-width="1.8" />文件
        </button>
        <button
          type="button"
          :class="{ 'is-active': grouping === 'up' }"
          :aria-selected="grouping === 'up'"
          role="tab"
          @click="setGrouping('up')"
        >
          <Users :size="13" :stroke-width="1.8" />UP 主
        </button>
        <button
          type="button"
          :class="{ 'is-active': grouping === 'recent' }"
          :aria-selected="grouping === 'recent'"
          role="tab"
          title="按更新时间从新到旧"
          @click="setGrouping('recent')"
        >
          <Clock3 :size="13" :stroke-width="1.8" />更新
        </button>
      </div>
      <div class="side-utility">
        <div v-if="grouping === 'folder'" class="side-sort-wrap" @click.stop>
          <button type="button" class="side-utility-btn" :title="SORT_HINT[sort]" @click="toggleSortPop">
            <Clock3 v-if="sort === 'time'" :size="13" :stroke-width="1.8" />
            <ArrowDownAZ v-else-if="sort === 'name-asc'" :size="13" :stroke-width="1.8" />
            <ArrowUpAZ v-else :size="13" :stroke-width="1.8" />
            <span>{{ SORT_LABEL[sort] }}</span>
            <ChevronDown :size="11" :stroke-width="1.8" />
          </button>
          <div v-if="sortOpen" class="side-sort-pop" role="menu" aria-label="排序方式" @click.stop>
            <button type="button" role="menuitem" :class="{ 'is-active': sort === 'time' }" @click="setSort('time')">
              <Clock3 :size="13" /><span>最近更新</span><Check v-if="sort === 'time'" :size="12" />
            </button>
            <button type="button" role="menuitem" :class="{ 'is-active': sort === 'name-asc' }" @click="setSort('name-asc')">
              <ArrowDownAZ :size="13" /><span>名称 A → Z</span><Check v-if="sort === 'name-asc'" :size="12" />
            </button>
            <button type="button" role="menuitem" :class="{ 'is-active': sort === 'name-desc' }" @click="setSort('name-desc')">
              <ArrowUpAZ :size="13" /><span>名称 Z → A</span><Check v-if="sort === 'name-desc'" :size="12" />
            </button>
          </div>
        </div>
        <button
          v-if="grouping === 'up'"
          type="button"
          class="side-utility-btn side-up-order"
          :title="upOrder === 'desc' ? '视频时间：新到旧' : '视频时间：旧到新'"
          @click="toggleUpOrder"
        >
          <Clock3 :size="13" :stroke-width="1.8" />
          <span>视频时间</span>
          <ChevronDown :size="11" :stroke-width="1.8" :class="{ 'is-flipped': upOrder === 'asc' }" />
        </button>
        <button
          v-if="grouping === 'folder'"
          type="button"
          class="side-utility-btn side-utility-icon side-expand-all"
          :title="allCollapsed ? '展开所有文件夹' : '收起所有文件夹'"
          :aria-label="allCollapsed ? '展开所有文件夹' : '收起所有文件夹'"
          @click="toggleAll"
        >
          <ChevronDown v-if="allCollapsed" :size="14" :stroke-width="1.8" />
          <ChevronRight v-else :size="14" :stroke-width="1.8" />
        </button>
        <button
          type="button"
          class="side-utility-btn side-utility-icon"
          :class="{ 'is-spinning': refreshing }"
          title="刷新笔记库"
          aria-label="刷新笔记库"
          :disabled="refreshing"
          @click="refreshLibrary"
        >
          <RotateCw :size="13" :stroke-width="1.8" />
        </button>
      </div>
    </div>

    <div
      ref="treeScrollRef"
      class="tree-scroll side-scroll"
      :class="{ 'is-virtual-tree': grouping === 'folder' && !filtering && !newOnly }"
      @scroll.passive="onTreeScroll"
      @dragover="onTreeDragOver"
      @click.self="clearSelection"
      @contextmenu.prevent.self="openMenu($event, { kind: 'root', relPath: '', name: '笔记库' })"
    >
      <div v-if="!filtering && !treeReady" class="side-tree-skeleton" aria-hidden="true">
        <div class="side-tree-skeleton-head"><i /></div>
        <div v-for="row in 12" :key="row" class="side-tree-skeleton-row"><i /></div>
      </div>

      <section v-if="treeReady && !filtering && !newOnly && grouping === 'folder' && pinnedNotes.length" class="pinned" aria-label="收藏">
        <div class="section-label">
          <button type="button" class="section-toggle" :aria-expanded="pinnedOpen" @click="togglePinnedOpen">
            <ChevronDown v-if="pinnedOpen" :size="12" :stroke-width="1.8" />
            <ChevronRight v-else :size="12" :stroke-width="1.8" />
            <span>收藏</span>
          </button>
          <span class="section-count">{{ pinnedNotes.length }}</span>
        </div>
        <template v-if="pinnedOpen">
          <div
            v-for="note in pinnedNotes"
            :key="`p:${note.id}`"
            class="tree-row note-row pinned-note-row"
            :class="{ 'is-active': note.id === activeId, 'is-cut': cutKeySet.has(`n:${note.id}`) }"
            role="treeitem"
            tabindex="0"
            :draggable="true"
            @click="openNote(note)"
            @keydown.enter.prevent="openNote(note)"
            @contextmenu.prevent.stop="openMenu($event, { kind: 'note', relPath: note.relPath, name: baseName(note.relPath), noteId: note.id }, `n:${note.id}`)"
            @dragstart="onDragStart($event, { kind: 'note', relPath: note.relPath, name: baseName(note.relPath), noteId: note.id }, `n:${note.id}`)"
            @dragend="onDragEnd"
          >
            <span class="tree-lead"><Pin :size="13" :stroke-width="1.8" class="tree-pin" /></span>
            <span class="tree-text"><span class="tree-title" :title="note.title">{{ note.title }}</span></span>
            <span class="tree-meta">
              <span v-if="isNew(note)" class="tree-new" title="尚未查看" aria-label="尚未查看"></span>
              <span v-if="note.annotationCount" class="tree-anno">{{ note.annotationCount }}</span>
            </span>
            <span class="tree-actions">
              <button type="button" class="tree-action" title="取消收藏" @click.stop="togglePin(note.id)">
                <Pin :size="13" :stroke-width="1.8" />
              </button>
              <button
                type="button"
                class="tree-action"
                title="更多操作"
                @click.stop="openMenu($event, { kind: 'note', relPath: note.relPath, name: baseName(note.relPath), noteId: note.id }, `n:${note.id}`)"
              >
                <MoreHorizontal :size="14" :stroke-width="1.8" />
              </button>
            </span>
          </div>
        </template>
      </section>

      <div v-if="filtering" class="side-search">
        <div class="side-search-bar">
          <span class="side-search-count">
            {{ searchLoading ? '正在搜索…' : `${searchResults.length} 条结果` }}
          </span>
          <span class="side-search-hint">含正文</span>
        </div>

        <div v-if="searchLoading" class="side-search-skeleton" aria-hidden="true">
          <i v-for="row in 4" :key="row"></i>
        </div>

        <div v-else-if="searchResults.length" class="search-groups">
          <section v-for="group in searchGroups" :key="group.path || '__root'" class="search-group">
            <button
              type="button"
              class="search-group-head"
              :aria-expanded="!searchCollapsed.has(group.path)"
              :title="group.path || '笔记库根目录'"
              @click="toggleSearchGroup(group.path)"
            >
              <ChevronDown v-if="!searchCollapsed.has(group.path)" :size="12" :stroke-width="1.8" />
              <ChevronRight v-else :size="12" :stroke-width="1.8" />
              <span class="search-group-name">{{ group.path || '根目录' }}</span>
              <span class="search-group-count">{{ group.notes.length }}</span>
            </button>
            <template v-if="!searchCollapsed.has(group.path)">
              <div
                v-for="note in group.notes"
                :id="`side-search-${note.id}`"
                :key="note.id"
                class="tree-row note-row search-row"
                :class="{ 'is-search-active': searchActiveIndex === searchIndex(note) }"
                role="button"
                tabindex="0"
                @click="openNote(note)"
                @keydown.enter.prevent="openNote(note)"
                @keydown.down.prevent="moveSearch(1)"
                @keydown.up.prevent="moveSearch(-1)"
                @keydown.esc.prevent="query = ''"
                @mouseenter="searchActiveIndex = searchIndex(note)"
                @contextmenu.prevent.stop="openMenu($event, { kind: 'note', relPath: note.relPath, name: baseName(note.relPath), noteId: note.id }, `n:${note.id}`)"
              >
                <span class="tree-text"><span class="tree-title" :title="note.title">{{ note.title }}</span></span>
                <span class="tree-meta">
                  <span v-if="isNew(note)" class="tree-new" title="尚未查看" aria-label="尚未查看"></span>
                  <span v-if="note.annotationCount" class="tree-anno">{{ note.annotationCount }}</span>
                </span>
                <span class="tree-actions">
                  <button
                    type="button"
                    class="tree-action"
                    title="更多操作"
                    @click.stop="openMenu($event, { kind: 'note', relPath: note.relPath, name: baseName(note.relPath), noteId: note.id }, `n:${note.id}`)"
                  >
                    <MoreHorizontal :size="14" :stroke-width="1.8" />
                  </button>
                </span>
              </div>
            </template>
          </section>
        </div>

        <div v-else class="search-empty">
          <EmptyIllustration variant="search" />
          <p>没有找到「{{ query.trim() }}」</p>
          <span>试试更短的关键词，或正文里的原句。</span>
          <button type="button" @click="query = ''">清除搜索</button>
        </div>
      </div>

      <div v-if="treeReady && !filtering && grouping === 'folder'" class="tree-section-head">
        <button v-if="!newOnly" type="button" class="section-toggle" :aria-expanded="!allCollapsed" @click="toggleAll">
          <ChevronDown v-if="!allCollapsed" :size="12" :stroke-width="1.8" />
          <ChevronRight v-else :size="12" :stroke-width="1.8" />
          <span>全部文件</span>
        </button>
        <span v-else class="section-title">未读笔记</span>
        <span class="section-count">{{ newOnly ? newNotes.length : notes.length }}</span>
        <button
          v-if="newNotes.length && !newOnly"
          type="button"
          class="side-unread-filter"
          title="只看未读笔记"
          @click="toggleNewOnly"
        >
          <span class="side-new-dot" aria-hidden="true"></span>
          未读 {{ newNotes.length }}
        </button>
        <button
          v-else-if="newOnly"
          type="button"
          class="side-unread-filter is-active"
          title="显示全部文件"
          @click="toggleNewOnly"
        >
          显示全部
          <X :size="11" :stroke-width="1.8" />
        </button>
      </div>

      <div
        v-if="treeReady && newOnly && !filtering"
        ref="newListRef"
        class="side-search side-newlist"
      >
        <div
          v-for="note in newNotes"
          :key="`new:${note.id}`"
          :data-key="`new:${note.id}`"
          class="tree-row note-row newlist-row"
          role="treeitem"
          tabindex="0"
          @click="openNote(note)"
          @keydown.enter.prevent="openNote(note)"
          @contextmenu.prevent.stop="openMenu($event, { kind: 'note', relPath: note.relPath, name: baseName(note.relPath), noteId: note.id }, `n:${note.id}`)"
        >
          <span class="tree-text"><span class="tree-title" :title="note.title">{{ note.title }}</span></span>
          <span class="tree-meta"><span class="side-newlist-path">{{ parentOf(note.relPath) || '笔记库' }}</span></span>
          <span class="tree-actions">
            <button type="button" class="tree-action" title="更多操作" @click.stop="openMenu($event, { kind: 'note', relPath: note.relPath, name: baseName(note.relPath), noteId: note.id }, `n:${note.id}`)">
              <MoreHorizontal :size="14" :stroke-width="1.8" />
            </button>
          </span>
        </div>
        <div v-if="!newNotes.length" class="side-empty side-empty-rich">
          <EmptyIllustration variant="unread" />
          <b>没有未读笔记</b>
          <span>新加入或还没看过的笔记会出现在这里。</span>
          <button type="button" @click="toggleNewOnly">显示全部文件</button>
        </div>
      </div>

      <div
        v-if="treeReady && !filtering && !newOnly && grouping === 'folder'"
        ref="treeRef"
        class="tree-body"
        role="tree"
        aria-label="笔记库"
        :style="{ height: `${totalHeight}px` }"
      >
        <div class="tree-window" :style="{ top: `${windowOffset}px` }">
          <template v-for="row in windowRows" :key="row.key">
            <template v-if="row.folder">
              <div v-if="renaming?.relPath === row.folder.path" class="rename-row folder-rename" :style="indent(row.depth)">
                <input
                  :ref="setRenameInput"
                  v-model="renameValue"
                  class="rename-input"
                  aria-label="重命名文件夹"
                  @keydown.enter.prevent="commitRename"
                  @keydown.esc.prevent="cancelRename"
                  @blur="commitRename"
                />
              </div>
              <div
                v-else
                class="tree-row folder-row"
                :class="{ 'is-empty': isFolderEmpty(row.folder), 'is-collapsed': !isFolderEmpty(row.folder) && collapsed.has(row.folder.path), 'is-drop': dropTarget === row.folder.path, 'is-selected': isSelected(row.key) && modifierSelection, 'is-cut': cutKeySet.has(row.key) }"
                :style="indent(row.depth)"
                role="treeitem"
                :aria-expanded="isFolderEmpty(row.folder) ? undefined : !collapsed.has(row.folder.path)"
                :title="isFolderEmpty(row.folder) ? '空文件夹 · 暂无笔记' : undefined"
                :aria-selected="isSelected(row.key) && modifierSelection"
                :aria-level="row.depth + 1"
                :data-key="row.key"
                :data-folder="row.folder.path"
                :tabindex="treeTabStopKey === row.key ? 0 : -1"
                draggable="true"
                @focus="focusedKey = row.key"
                @click="onRowClick($event, row)"
                @keydown="onRowKeydown($event, row)"
                @contextmenu.stop="openMenu($event, { kind: 'folder', relPath: row.folder.path, name: row.folder.name }, row.key)"
                @dragstart="onDragStart($event, { kind: 'folder', relPath: row.folder.path, name: row.folder.name }, row.key)"
                @dragend="onDragEnd"
                @dragover="onDragOver($event, row.folder.path)"
                @dragleave="onDragLeave(row.folder.path)"
                @drop="onDrop($event, row.folder.path)"
              >
                <span class="tree-icon" aria-hidden="true">
                  <FolderOpen
                    v-if="!isFolderEmpty(row.folder) && !collapsed.has(row.folder.path)"
                    :size="15"
                    :stroke-width="1.7"
                    class="tree-folder-glyph"
                  />
                  <Folder v-else :size="15" :stroke-width="1.7" class="tree-folder-glyph" />
                </span>
                <span class="tree-name">{{ row.folder.name }}</span>
                <span v-if="dropTarget === row.folder.path" class="drop-chip">移入</span>
                <span v-else-if="isFolderEmpty(row.folder)" class="tree-meta">
                  <span class="tree-empty-tag" aria-label="空文件夹，暂无笔记">空</span>
                </span>
                <span class="tree-actions">
                  <button type="button" class="tree-action" title="在此新建笔记" @click.stop="createNote(row.folder.path)">
                    <FilePlus2 :size="13" :stroke-width="1.8" />
                  </button>
                  <button type="button" class="tree-action" title="更多操作" @click.stop="openMenu($event, { kind: 'folder', relPath: row.folder.path, name: row.folder.name }, row.key)">
                    <MoreHorizontal :size="14" :stroke-width="1.8" />
                  </button>
                </span>
              </div>
            </template>

            <template v-else-if="row.note">
              <div v-if="renaming?.relPath === row.note.relPath" class="rename-row note-rename" :style="indent(row.depth)">
                <input
                  :ref="setRenameInput"
                  v-model="renameValue"
                  class="rename-input"
                  aria-label="重命名笔记"
                  @keydown.enter.prevent="commitRename"
                  @keydown.esc.prevent="cancelRename"
                  @blur="commitRename"
                />
              </div>
              <div
                v-else
                class="tree-row note-row"
                :class="{ 'is-active': row.note.id === activeId, 'is-selected': isSelected(row.key), 'is-cut': cutKeySet.has(row.key), 'is-dragging': drag?.targets.some((target) => target.relPath === row.note?.relPath) }"
                :style="indent(row.depth)"
                role="treeitem"
                :aria-selected="row.note.id === activeId || isSelected(row.key)"
                :aria-level="row.depth + 1"
                :data-key="row.key"
                :tabindex="treeTabStopKey === row.key ? 0 : -1"
                draggable="true"
                @focus="focusedKey = row.key"
                @click="onRowClick($event, row)"
                @keydown="onRowKeydown($event, row)"
                @contextmenu.stop="openMenu($event, { kind: 'note', relPath: row.note.relPath, name: baseName(row.note.relPath), noteId: row.note.id }, row.key)"
                @dragstart="onDragStart($event, { kind: 'note', relPath: row.note.relPath, name: baseName(row.note.relPath), noteId: row.note.id }, row.key)"
                @dragend="onDragEnd"
              >
                <span class="tree-text">
                  <span class="tree-title" :title="row.note.title">{{ row.note.title }}</span>
                </span>
                <span class="tree-meta">
                  <Pin v-if="isPinned(row.note.id)" :size="11" :stroke-width="1.8" class="tree-pin" title="已收藏" />
                  <span v-if="isNew(row.note)" class="tree-new" title="尚未查看" aria-label="尚未查看"></span>
                  <span v-if="row.note.annotationCount" class="tree-anno" :title="`${row.note.annotationCount} 处标注`">{{ row.note.annotationCount }}</span>
                </span>
                <span class="tree-actions">
                  <button type="button" class="tree-action" :title="isPinned(row.note.id) ? '取消收藏' : '收藏'" @click.stop="togglePin(row.note.id)">
                    <Pin :size="13" :stroke-width="1.8" />
                  </button>
                  <button type="button" class="tree-action" title="更多操作" @click.stop="openMenu($event, { kind: 'note', relPath: row.note.relPath, name: baseName(row.note.relPath), noteId: row.note.id }, row.key)">
                    <MoreHorizontal :size="14" :stroke-width="1.8" />
                  </button>
                </span>
              </div>
            </template>
          </template>
        </div>
      </div>

      <div v-if="treeReady && !filtering && !newOnly && grouping === 'folder' && !rows.length" class="side-empty side-empty-rich">
        <EmptyIllustration variant="folder" />
        <b>这里还没有笔记</b>
        <span>新建一篇，或把现有的笔记拖进来。</span>
        <button type="button" @click="createNote()">新建第一篇</button>
      </div>

      <div
        v-if="drag && drag.targets.some((target) => parentOf(target.relPath))"
        class="drop-root"
        :class="{ 'is-over': dropTarget === '' }"
        @dragover.stop="onDragOver($event, '')"
        @dragleave="onDragLeave('')"
        @drop="onDrop($event, '')"
      >
        <FolderInput :size="14" :stroke-width="1.8" />
        拖到这里移到笔记库根目录
      </div>

      <div v-if="treeReady && !filtering && !newOnly && grouping === 'up'" class="up-view">
        <div class="tree-section-head up-section-head">
          <span class="section-title">全部 UP 主</span>
          <span class="section-count">{{ upGroups.length }}</span>
        </div>
        <section v-for="group in upGroups" :key="group.name" class="up-group" :class="{ 'is-collapsed': upCollapsed.has(group.name) }">
          <button
            type="button"
            class="up-head"
            :aria-expanded="!upCollapsed.has(group.name)"
            :aria-label="`${group.name}，${group.count} 篇`"
            :title="upCollapsed.has(group.name) ? `展开 ${group.name}` : `收起 ${group.name}`"
            @click="toggleUpGroup(group.name)"
          >
            <span class="tree-icon up-icon" aria-hidden="true"><UserRound :size="15" :stroke-width="1.7" /></span>
            <span class="up-name" :title="group.name">{{ group.name }}</span>
            <span v-if="upCollapsed.has(group.name)" class="up-count">{{ group.count }} 篇</span>
            <ChevronDown :size="12" :stroke-width="1.8" class="up-caret" />
          </button>
          <template v-if="!upCollapsed.has(group.name)">
            <div
              v-for="note in group.notes"
              :key="note.id"
              class="tree-row note-row up-row"
              :data-key="`n:${note.id}`"
              :class="{ 'is-active': note.id === activeId }"
              role="treeitem"
              tabindex="0"
              @click="openNote(note)"
              @keydown.enter.prevent="openNote(note)"
              @contextmenu.prevent.stop="openMenu($event, { kind: 'note', relPath: note.relPath, name: baseName(note.relPath), noteId: note.id }, `n:${note.id}`)"
            >
              <span class="tree-text"><span class="tree-title" :title="note.title">{{ note.title }}</span></span>
              <span class="tree-meta">
                <span v-if="isNew(note)" class="tree-new" title="尚未查看" aria-label="尚未查看"></span>
                <span v-if="note.annotationCount" class="tree-anno">{{ note.annotationCount }}</span>
              </span>
              <span class="tree-actions">
                <button type="button" class="tree-action" title="更多操作" @click.stop="openMenu($event, { kind: 'note', relPath: note.relPath, name: baseName(note.relPath), noteId: note.id }, `n:${note.id}`)">
                  <MoreHorizontal :size="14" :stroke-width="1.8" />
                </button>
              </span>
            </div>
          </template>
        </section>
        <div v-if="!upGroups.length" class="side-empty side-empty-rich">
          <EmptyIllustration variant="up" />
          <b>还没有 UP 主的笔记</b>
          <span>带有来源信息的笔记会按 UP 主归类到这里。</span>
        </div>
      </div>

      <div v-if="treeReady && !filtering && grouping === 'recent'" class="recent-view">
        <div class="tree-section-head recent-section-head">
          <span class="section-title">最近更新</span>
          <span class="section-count">{{ recentNotes.length }}</span>
          <span class="recent-order-hint" title="按文件更新时间从新到旧">
            <Clock3 :size="11" :stroke-width="1.8" aria-hidden="true" />新 → 旧
          </span>
        </div>
        <div v-if="recentNotes.length" class="recent-list" role="tree" aria-label="按更新时间排序的笔记">
          <div
            v-for="note in recentNotes"
            :key="`recent:${note.id}`"
            :data-key="`n:${note.id}`"
            :data-note-id="note.id"
            :data-mtime="note.mtime"
            class="tree-row note-row recent-row"
            :class="{ 'is-active': note.id === activeId }"
            role="treeitem"
            tabindex="0"
            @click="openNote(note)"
            @keydown.enter.prevent="openNote(note)"
            @contextmenu.prevent.stop="openMenu($event, { kind: 'note', relPath: note.relPath, name: baseName(note.relPath), noteId: note.id }, `n:${note.id}`)"
          >
            <span class="tree-text">
              <span class="tree-title" :title="note.title">{{ note.title }}</span>
            </span>
            <span class="tree-meta recent-meta">
              <span v-if="isNew(note)" class="tree-new" title="尚未查看" aria-label="尚未查看"></span>
              <span class="recent-time" :title="formatUpdatedTitle(note.mtime)">{{ formatUpdatedAt(note.mtime) }}</span>
            </span>
            <span class="tree-actions">
              <button type="button" class="tree-action" :title="isPinned(note.id) ? '取消收藏' : '收藏'" @click.stop="togglePin(note.id)">
                <Pin :size="13" :stroke-width="1.8" />
              </button>
              <button
                type="button"
                class="tree-action"
                title="更多操作"
                @click.stop="openMenu($event, { kind: 'note', relPath: note.relPath, name: baseName(note.relPath), noteId: note.id }, `n:${note.id}`)"
              >
                <MoreHorizontal :size="14" :stroke-width="1.8" />
              </button>
            </span>
          </div>
        </div>
        <div v-else class="side-empty side-empty-rich">
          <EmptyIllustration variant="recent" />
          <b>还没有笔记</b>
          <span>新建或导入后的笔记会按更新时间排在这里。</span>
          <button type="button" @click="createNote()">新建第一篇</button>
        </div>
      </div>
    </div>

    <div v-if="selectedCount > 1" class="selection-bar">
      <span class="selection-summary"><Check :size="13" :stroke-width="2" />已选 {{ selectedCount }} 项</span>
      <button type="button" @click="startMove(selectedTargets)">移动</button>
      <button type="button" class="danger" @click="remove(selectedTargets)">删除</button>
      <button type="button" class="selection-clear" title="取消选择" aria-label="取消选择" @click="clearSelection">
        <X :size="13" :stroke-width="1.9" />
      </button>
    </div>

    <div v-if="clipboardEntries" class="clip-strip">
      <ClipboardPaste :size="13" :stroke-width="1.8" aria-hidden="true" />
      <span :title="clipboardEntries.targets.map((target) => target.name).join('、')">
        {{ clipboardEntries.mode === 'copy' ? '已复制' : '已剪切' }}
        {{ selectionLabel(clipboardEntries.targets) }}
      </span>
      <button type="button" class="clip-paste" @click="pasteInto(contextFolder)">粘贴到此</button>
      <button
        type="button"
        class="clip-cancel"
        title="清空剪贴板"
        aria-label="清空剪贴板"
        @click="clipboardEntries = null"
      >
        <X :size="12" :stroke-width="1.9" />
      </button>
    </div>

    <footer
      class="side-statusbar"
      :class="{ 'is-indexing': indexVisible, 'is-error': indexError }"
      :style="{ '--index-progress': String(indexProgress) }"
      :title="indexError ? indexDetail : ''"
    >
      <span class="side-sync-state" :title="indexError ? indexDetail : (library.vault ?? '')">
        <span class="side-vault-dot" :class="{ 'is-busy': indexVisible, 'is-error': indexError }"></span>
        {{ indexVisible ? indexPhase : '已同步' }}
      </span>
      <button
        v-if="indexError"
        type="button"
        class="side-status-link"
        title="在设置中查看索引错误"
        @click="router.push('/settings/storage')"
      >查看</button>
      <span v-else class="side-status-meta">{{ indexVisible ? indexDetail : `${notes.length} 篇` }}</span>
    </footer>

    <Teleport to="body">
      <div
        v-if="menu"
        class="ctx"
        :style="{ left: `${menu.x}px`, top: `${menu.y}px` }"
        role="menu"
        aria-label="条目操作"
        @click.stop
        @keydown="onMenuKeydown"
      >
        <template v-if="menu.targets.length > 1">
          <div class="ctx-head">{{ menu.targets.length }} 个项目</div>
          <button type="button" role="menuitem" @click="duplicateTargets(menu.targets)">
            <CopyPlus :size="14" :stroke-width="1.7" />创建副本<span class="ctx-key">Ctrl D</span>
          </button>
          <button type="button" role="menuitem" @click="copyEntries(menu.targets, 'copy')">
            <Copy :size="14" :stroke-width="1.7" />复制<span class="ctx-key">Ctrl C</span>
          </button>
          <button type="button" role="menuitem" @click="copyEntries(menu.targets, 'cut')">
            <Scissors :size="14" :stroke-width="1.7" />剪切<span class="ctx-key">Ctrl X</span>
          </button>
          <div class="ctx-sep" />
          <button type="button" role="menuitem" @click="startMove(menu.targets)">
            <FolderInput :size="14" :stroke-width="1.7" />移动到…
          </button>
          <button type="button" role="menuitem" @click="copyPaths(menu.targets)">
            <Copy :size="14" :stroke-width="1.7" />复制路径
          </button>
          <div class="ctx-sep" />
          <button type="button" role="menuitem" class="danger" @click="remove(menu.targets)">
            <Trash2 :size="14" :stroke-width="1.7" />删除
          </button>
        </template>
        <template v-else-if="menu.target.kind === 'root'">
          <div class="ctx-head">笔记库</div>
          <button type="button" role="menuitem" @click="createNote('')">
            <FilePlus2 :size="14" :stroke-width="1.7" />新建笔记
          </button>
          <button type="button" role="menuitem" @click="createFolder('')">
            <FolderPlus :size="14" :stroke-width="1.7" />新建文件夹
          </button>
          <div class="ctx-sep" />
          <button type="button" role="menuitem" :disabled="!hasClipboard" @click="pasteInto('')">
            <ClipboardPaste :size="14" :stroke-width="1.7" />粘贴<span class="ctx-key">Ctrl V</span>
          </button>
          <div class="ctx-sep" />
          <button type="button" role="menuitem" @click="refreshLibrary">
            <RotateCw :size="14" :stroke-width="1.7" />刷新列表
          </button>
          <button type="button" role="menuitem" @click="revealTarget(menu.target)">
            <ExternalLink :size="14" :stroke-width="1.7" />在资源管理器中打开
          </button>
          <button type="button" role="menuitem" @click="toggleAll(); closeMenu()">
            <ChevronDown :size="14" :stroke-width="1.7" />{{ allCollapsed ? '展开全部' : '收起全部' }}
          </button>
        </template>
        <template v-else-if="menuNote()">
          <div class="ctx-head" :title="menuNoteMeta()?.title">{{ menuNote()?.name }}</div>
          <button type="button" role="menuitem" @click="openNoteFromMenu(menuNoteMeta())">
            <FileText :size="14" :stroke-width="1.7" />打开
          </button>
          <button type="button" role="menuitem" @click="startRename(menuNote()!)">
            <FileText :size="14" :stroke-width="1.7" />重命名<span class="ctx-key">F2</span>
          </button>
          <button v-if="menuNote()?.noteId" type="button" role="menuitem" @click="togglePin(menuNote()!.noteId!); closeMenu()">
            <Pin :size="14" :stroke-width="1.7" />{{ isPinned(menuNote()!.noteId!) ? '取消收藏' : '收藏' }}<span class="ctx-key">P</span>
          </button>
          <div class="ctx-sep" />
          <button type="button" role="menuitem" @click="duplicateTargets(menu.targets)">
            <CopyPlus :size="14" :stroke-width="1.7" />创建副本<span class="ctx-key">Ctrl D</span>
          </button>
          <button type="button" role="menuitem" @click="copyEntries(menu.targets, 'copy')">
            <Copy :size="14" :stroke-width="1.7" />复制<span class="ctx-key">Ctrl C</span>
          </button>
          <button type="button" role="menuitem" @click="copyEntries(menu.targets, 'cut')">
            <Scissors :size="14" :stroke-width="1.7" />剪切<span class="ctx-key">Ctrl X</span>
          </button>
          <button
            type="button"
            role="menuitem"
            :disabled="!hasClipboard"
            @click="pasteInto(parentOf(menuNote()!.relPath))"
          >
            <ClipboardPaste :size="14" :stroke-width="1.7" />粘贴到此处<span class="ctx-key">Ctrl V</span>
          </button>
          <div class="ctx-sep" />
          <button type="button" role="menuitem" @click="startMove(menu.targets)">
            <FolderInput :size="14" :stroke-width="1.7" />移动到…<span class="ctx-key">M</span>
          </button>
          <button type="button" role="menuitem" @click="copyPaths(menu.targets)">
            <Copy :size="14" :stroke-width="1.7" />复制路径
          </button>
          <button type="button" role="menuitem" @click="revealTarget(menuNote()!)">
            <ExternalLink :size="14" :stroke-width="1.7" />在资源管理器中显示
          </button>
          <div class="ctx-sep" />
          <button type="button" role="menuitem" class="danger" @click="remove(menu.targets)">
            <Trash2 :size="14" :stroke-width="1.7" />删除<span class="ctx-key">Del</span>
          </button>
        </template>
        <template v-else-if="menuFolder()">
          <div class="ctx-head">{{ menuFolder()?.name }}</div>
          <button
            v-if="!isFolderEmpty(menuFolderNode)"
            type="button"
            role="menuitem"
            @click="toggleFolder(menuFolder()!.relPath); closeMenu()"
          >
            <FolderOpen :size="14" :stroke-width="1.7" />{{ collapsed.has(menuFolder()!.relPath) ? '展开' : '收起' }}
          </button>
          <button v-else type="button" role="menuitem" disabled title="空文件夹，暂无笔记可展开">
            <Folder :size="14" :stroke-width="1.7" />空文件夹 · 暂无笔记
          </button>
          <button type="button" role="menuitem" @click="createNote(menuFolder()!.relPath)">
            <FilePlus2 :size="14" :stroke-width="1.7" />在此新建笔记
          </button>
          <button type="button" role="menuitem" @click="createFolder(menuFolder()!.relPath)">
            <FolderPlus :size="14" :stroke-width="1.7" />在此新建文件夹
          </button>
          <div class="ctx-sep" />
          <button type="button" role="menuitem" @click="startRename(menuFolder()!)">
            <FileText :size="14" :stroke-width="1.7" />重命名<span class="ctx-key">F2</span>
          </button>
          <button type="button" role="menuitem" @click="duplicateTargets(menu.targets)">
            <CopyPlus :size="14" :stroke-width="1.7" />创建副本<span class="ctx-key">Ctrl D</span>
          </button>
          <button type="button" role="menuitem" @click="copyEntries(menu.targets, 'copy')">
            <Copy :size="14" :stroke-width="1.7" />复制<span class="ctx-key">Ctrl C</span>
          </button>
          <button type="button" role="menuitem" @click="copyEntries(menu.targets, 'cut')">
            <Scissors :size="14" :stroke-width="1.7" />剪切<span class="ctx-key">Ctrl X</span>
          </button>
          <button
            type="button"
            role="menuitem"
            :disabled="!hasClipboard"
            @click="pasteInto(menuFolder()!.relPath)"
          >
            <ClipboardPaste :size="14" :stroke-width="1.7" />粘贴到此处<span class="ctx-key">Ctrl V</span>
          </button>
          <div class="ctx-sep" />
          <button type="button" role="menuitem" @click="startMove(menu.targets)">
            <FolderInput :size="14" :stroke-width="1.7" />移动到…<span class="ctx-key">M</span>
          </button>
          <button type="button" role="menuitem" @click="copyPaths(menu.targets)">
            <Copy :size="14" :stroke-width="1.7" />复制路径
          </button>
          <button type="button" role="menuitem" @click="revealTarget(menuFolder()!)">
            <ExternalLink :size="14" :stroke-width="1.7" />在资源管理器中显示
          </button>
          <div class="ctx-sep" />
          <button type="button" role="menuitem" class="danger" @click="remove(menu.targets)">
            <Trash2 :size="14" :stroke-width="1.7" />删除<span class="ctx-key">Del</span>
          </button>
        </template>
      </div>
    </Teleport>

    <div v-if="pendingDelete?.length" class="confirm-backdrop" @click.self="pendingDelete = null">
      <div
        ref="deleteDialogRef"
        class="confirm"
        role="dialog"
        aria-modal="true"
        aria-labelledby="delete-title"
        tabindex="-1"
        @keydown="onDeleteDialogKeydown"
      >
        <div class="dialog-icon danger"><Trash2 :size="18" :stroke-width="1.7" /></div>
        <p id="delete-title" class="confirm-title">
          {{ pendingDelete.length === 1 ? `把「${pendingDelete[0].name}」移到回收站？` : `删除 ${pendingDelete.length} 个项目？` }}
        </p>
        <p class="confirm-note">删除会直接作用到笔记库文件，8 秒内可在左下角撤销。</p>
        <ul v-if="pendingDelete.length > 1" class="confirm-list">
          <li v-for="target in pendingDelete.slice(0, 4)" :key="target.relPath">{{ target.name }}</li>
          <li v-if="pendingDelete.length > 4">…以及另外 {{ pendingDelete.length - 4 }} 项</li>
        </ul>
        <div class="confirm-actions">
          <button type="button" class="cancel" @click="pendingDelete = null">取消</button>
          <button type="button" class="danger" @click="confirmDelete">移到回收站</button>
        </div>
      </div>
    </div>

    <div v-if="moving?.length" class="confirm-backdrop" @click.self="moving = null">
      <div
        ref="moveDialogRef"
        class="confirm move-confirm"
        role="dialog"
        aria-modal="true"
        aria-labelledby="move-title"
        tabindex="-1"
        @keydown="onMoveDialogKeydown"
      >
        <div class="dialog-icon"><FolderInput :size="18" :stroke-width="1.7" /></div>
        <p id="move-title" class="confirm-title">
          {{ moving.length === 1 ? `把「${moving[0].name}」移动到…` : `移动 ${moving.length} 个项目到…` }}
        </p>
        <p class="confirm-note">选择目标文件夹。移动后会同步改写库内的 WikiLink 与相对链接。</p>
        <div class="move-list">
          <button v-for="choice in moveChoices" :key="choice.path || 'root'" type="button" @click="commitMove(choice.path)">
            <span class="move-indent" :style="{ width: `${choice.depth * 14}px` }"></span>
            <Folder :size="14" :stroke-width="1.7" />
            <span class="move-path">{{ choice.label }}</span>
            <span class="move-count">{{ choice.count }}</span>
          </button>
          <p v-if="!moveChoices.length" class="side-empty">没有可用的目标文件夹</p>
        </div>
        <div class="confirm-actions">
          <button type="button" class="cancel" @click="moving = null">取消</button>
        </div>
      </div>
    </div>

    <div v-if="toast" class="toast" role="status">
      <span>{{ toast.text }}</span>
      <button v-if="toast.undo" type="button" @click="runUndo">撤销</button>
    </div>
  </div>
</template>
