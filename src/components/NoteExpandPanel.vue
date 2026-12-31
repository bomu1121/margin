<script setup lang="ts">
import { computed, nextTick, onBeforeUnmount, onMounted, reactive, ref, watch } from 'vue'

import {
  ArrowDown,
  ArrowLeft,
  ArrowUp,
  ArrowUpRight,
  Check,
  ChevronDown,
  ChevronRight,
  Circle,
  CircleAlert,
  CircleCheck,
  CircleDot,
  CornerDownRight,
  Ellipsis,
  Filter,
  FolderInput,
  GitBranch,
  ListTree,
  LoaderCircle,
  LocateFixed,
  Pencil,
  Plus,
  Quote,
  RefreshCw,
  RotateCcw,
  Search,
  Sparkles,
  Square,
  Trash2,
  Unlink,
  X,
} from 'lucide-vue-next'

import * as api from '../lib/api'
import { refreshNotes } from '../stores/library'
import type {
  ExpandNode,
  ExpandSearchHit,
  ExpandSeed,
  ExpandTree,
  ProductionJob,
} from '../types'

const props = defineProps<{
  noteId: string
  notePath: string
  noteTitle: string
  seed?: ExpandSeed | null
}>()

const emit = defineEmits<{
  open: [id: string]
  source: [payload: { id: string; quote: string }]
  removed: [fallbackId: string]
  renamed: [payload: { id: string; title: string }]
}>()

interface ActiveJob {
  id: string
  parentId: string
  parentTitle: string
  title: string
  status: string
  progress: number
  currentStep: string
  noteId: string
  error: string
  createdAt: number
  busy: boolean
}

interface Notice {
  id: number
  text: string
  tone: 'info' | 'error'
  actionLabel: string
  undo: (() => Promise<void>) | null
  busy: boolean
}

type SheetMode = 'write' | 'ai'

const STORE_MODE = 'yebian.expand.mode.v1'
const STORE_FILTER = 'yebian.expand.unresolved.v1'
const STORE_COLLAPSED = 'yebian.expand.collapsed.v1.'
const ROOT_TARGET = '__root__'

function readStored(key: string, fallback: string): string {
  try {
    return window.localStorage.getItem(key) ?? fallback
  } catch {
    return fallback
  }
}

function writeStored(key: string, value: string): void {
  try {
    window.localStorage.setItem(key, value)
  } catch {
    // Storage can be unavailable; preferences fall back to the session.
  }
}

function jobIsRunning(status: string): boolean {
  return status === 'queued' || status === 'pending' || status === 'running'
}

let disposed = false
let treeSeq = 0
let searchSeq = 0
let noticeSeq = 0
let noticeTimer = 0
let searchTimer = 0
let pollTimer = 0
let unlisten: (() => void) | null = null
let lastTreeLoad = 0
let loadedCollapseRoot = ''
let dialogTrigger: HTMLElement | null = null
let menuTrigger: HTMLElement | null = null
let sheetTrigger: HTMLElement | null = null
let lastAppliedSeedKey = -1
let keepTreeOnNav = false
let pendingTreeScroll = false
let stayTreeTimer = 0

// ---- tree -----------------------------------------------------------------

const tree = ref<ExpandTree | null>(null)
const treeLoading = ref(false)
const treeError = ref('')
const staleError = ref('')

const view = ref<'focus' | 'full'>('focus')
const query = ref('')
const searchHits = ref<ExpandSearchHit[]>([])
const searchBusy = ref(false)
const searchError = ref('')
const searchInput = ref<HTMLInputElement | null>(null)
const panelEl = ref<HTMLElement | null>(null)
const onlyUnresolved = ref(readStored(STORE_FILTER, '0') === '1')
const collapsedIds = ref<Set<string>>(new Set())
const actionBusy = ref(false)

const initialLoading = computed(() => treeLoading.value && !tree.value && !treeError.value)
const nodes = computed<ExpandNode[]>(() => tree.value?.nodes ?? [])
const nodeMap = computed(() => {
  const map = new Map<string, ExpandNode>()
  for (const node of nodes.value) {
    if (!map.has(node.id)) map.set(node.id, node)
  }
  return map
})
const current = computed<ExpandNode | null>(
  () => nodes.value.find((node) => node.isCurrent) ?? null,
)
const stateLabelText = (state: string): string =>
  state === 'resolved' ? '已解决' : state === 'progress' ? '记录中' : '待回答'
const stateLabel = (node: ExpandNode): string => stateLabelText(node.state)
function stateIcon(node: ExpandNode) {
  return node.state === 'resolved' ? CircleCheck : node.state === 'progress' ? CircleDot : Circle
}

function compareSiblings(left: ExpandNode, right: ExpandNode): number {
  const rank = (node: ExpandNode): number => (node.order > 0 ? 1 : 0)
  return (
    rank(left) - rank(right) ||
    left.order - right.order ||
    left.createdAt - right.createdAt ||
    left.title.localeCompare(right.title, 'zh')
  )
}

const childrenMap = computed(() => {
  const map = new Map<string, ExpandNode[]>()
  for (const node of nodes.value) {
    const parentId = node.parentId?.trim() ?? ''
    if (!parentId || parentId === node.id) continue
    const list = map.get(parentId) ?? []
    list.push(node)
    map.set(parentId, list)
  }
  for (const list of map.values()) list.sort(compareSiblings)
  return map
})

const topLevelNodes = computed(() => {
  const top = nodes.value.filter((node) => {
    const parentId = node.parentId?.trim() ?? ''
    return !parentId || parentId === node.id || !nodeMap.value.has(parentId)
  })
  return top.sort(compareSiblings)
})

const orderedNodes = computed<{ node: ExpandNode; depth: number }[]>(() => {
  const rows: { node: ExpandNode; depth: number }[] = []
  const seen = new Set<string>()
  const visit = (node: ExpandNode, depth: number): void => {
    if (seen.has(node.id) || depth > 64) return
    seen.add(node.id)
    rows.push({ node, depth })
    for (const child of childrenMap.value.get(node.id) ?? []) visit(child, depth + 1)
  }
  for (const node of topLevelNodes.value) visit(node, 0)
  return rows
})

const ancestors = computed<ExpandNode[]>(() => {
  const cur = current.value
  if (!cur) return []
  const list: ExpandNode[] = []
  const seen = new Set<string>([cur.id])
  let parentId = cur.parentId?.trim() ?? ''
  while (parentId && !seen.has(parentId)) {
    seen.add(parentId)
    const parent = nodeMap.value.get(parentId)
    if (!parent) break
    list.push(parent)
    parentId = parent.parentId?.trim() ?? ''
  }
  return list.reverse()
})

const crumbItems = computed<({ kind: 'node'; node: ExpandNode } | { kind: 'gap'; key: string })[]>(() => {
  const list = ancestors.value
  if (list.length <= 2) return list.map((node) => ({ kind: 'node' as const, node }))
  return [
    { kind: 'node' as const, node: list[0] },
    { kind: 'gap' as const, key: 'gap' },
    { kind: 'node' as const, node: list[list.length - 1] },
  ]
})

const directChildren = computed<ExpandNode[]>(() => {
  const cur = current.value
  if (!cur) return []
  return childrenMap.value.get(cur.id) ?? []
})

const unresolvedDirect = computed(
  () => directChildren.value.filter((node) => node.state !== 'resolved').length,
)

const subtitle = computed(() => {
  if (!tree.value) return treeLoading.value ? '正在读取…' : ''
  const total = directChildren.value.length
  if (!total) return '还没有子问题'
  const unresolved = unresolvedDirect.value
  return `${total} 个子问题 · ${unresolved ? `${unresolved} 个未解决` : '全部已解决'}`
})

const origin = computed<{ title: string; linkId: string; sourceId: string } | null>(() => {
  const cur = current.value
  const outline = tree.value
  if (!cur || !outline) return null
  const parentId = cur.parentId?.trim() ?? ''
  const rootId = outline.rootId?.trim() ?? ''
  const isRoot = (!parentId || parentId === cur.id) && (!rootId || rootId === cur.id)
  if (isRoot) return null
  const parent = parentId ? nodeMap.value.get(parentId) : undefined
  const rootNode = rootId && rootId !== cur.id ? nodeMap.value.get(rootId) : undefined
  const linkId = parent?.id || rootNode?.id || ''
  const title = parent?.title || outline.rootTitle || rootNode?.title || '父笔记'
  return { title, linkId, sourceId: parent?.id || linkId }
})

function childCount(node: ExpandNode): number {
  return childrenMap.value.get(node.id)?.length ?? 0
}

function descendantIds(nodeId: string): Set<string> {
  const result = new Set<string>()
  const stack = [...(childrenMap.value.get(nodeId) ?? [])]
  while (stack.length) {
    const node = stack.pop()!
    if (result.has(node.id) || node.id === nodeId) continue
    result.add(node.id)
    stack.push(...(childrenMap.value.get(node.id) ?? []))
  }
  return result
}

function hasParent(node: ExpandNode | null | undefined): boolean {
  if (!node) return false
  const parentId = node.parentId?.trim() ?? ''
  return Boolean(parentId && parentId !== node.id)
}

function childMeta(node: ExpandNode): string {
  const parts = [stateLabel(node)]
  const kids = childCount(node)
  if (kids > 0) parts.push(`${kids} 个子问题`)
  const extra = node.question && node.question !== node.title ? node.question : ''
  if (extra) parts.push(extra)
  return parts.join(' · ')
}

function childAria(node: ExpandNode): string {
  const kids = childCount(node)
  const extra = node.question && node.question !== node.title ? `，${node.question}` : ''
  return `${stateLabel(node)}${kids ? `，${kids} 个子问题` : ''}${extra}。打开《${node.title}》`
}

// ---- collapsed / filter persistence ---------------------------------------

function syncCollapsedForRoot(rootId: string): void {
  const key = rootId || 'tree'
  if (key === loadedCollapseRoot) return
  loadedCollapseRoot = key
  const raw = readStored(STORE_COLLAPSED + key, '')
  if (!raw) {
    collapsedIds.value = new Set()
    return
  }
  try {
    const parsed = JSON.parse(raw)
    collapsedIds.value = new Set(Array.isArray(parsed) ? parsed.filter((id) => typeof id === 'string') : [])
  } catch {
    collapsedIds.value = new Set()
  }
}

function saveCollapsed(): void {
  writeStored(STORE_COLLAPSED + (loadedCollapseRoot || 'tree'), JSON.stringify([...collapsedIds.value]))
}

function toggleCollapsed(nodeId: string): void {
  const next = new Set(collapsedIds.value)
  if (next.has(nodeId)) next.delete(nodeId)
  else next.add(nodeId)
  collapsedIds.value = next
  saveCollapsed()
}

function toggleFilter(): void {
  onlyUnresolved.value = !onlyUnresolved.value
  writeStored(STORE_FILTER, onlyUnresolved.value ? '1' : '0')
}

const visibleIds = computed<Set<string> | null>(() => {
  if (!onlyUnresolved.value) return null
  const set = new Set<string>()
  for (const node of nodes.value) {
    if (node.state === 'resolved') continue
    let cursor: ExpandNode | undefined = node
    let guard = 0
    while (cursor && guard < 64) {
      if (set.has(cursor.id)) break
      set.add(cursor.id)
      guard += 1
      cursor = nodeMap.value.get(cursor.parentId?.trim() ?? '')
    }
  }
  return set
})

/** Indent columns stop growing here; deeper rows keep their level in the meta line. */
const TREE_MAX_INDENT = 6
/** Indent column width, handed to the style block as `--ex-tree-step`. */
const TREE_STEP = 18

interface TreeGuide {
  kind: 'line' | 'blank' | 'elbow'
  /** The elbow keeps its stem below the node because a sibling follows. */
  tail: boolean
  /** This branch sits on the root -> current path. */
  path: boolean
  /** The stem below the elbow still carries the path into the node's own subtree. */
  pathTail: boolean
}

interface TreeRow {
  node: ExpandNode
  depth: number
  hasChildren: boolean
  guides: TreeGuide[]
}

const fullRows = computed<TreeRow[]>(() => {
  const rows: TreeRow[] = []
  const visible = visibleIds.value
  const seen = new Set<string>()
  const pathIds = new Set<string>()
  for (const node of ancestors.value) pathIds.add(node.id)
  const currentId = current.value?.id ?? ''
  if (current.value) pathIds.add(current.value.id)

  // `tails[j]` tells whether the ancestor at depth j + 1 still has a sibling
  // below it, so its trunk keeps running through this row. `pathCols[j]` tells
  // whether that same ancestor sits on the root -> current path.
  const visit = (node: ExpandNode, depth: number, tails: boolean[], tail: boolean, pathCols: boolean[]): void => {
    if (seen.has(node.id) || depth > 64) return
    seen.add(node.id)
    const kids = (childrenMap.value.get(node.id) ?? []).filter((kid) => !visible || visible.has(kid.id))
    const onPath = pathIds.has(node.id)
    // The path only runs *through* strict ancestors; the current node ends it.
    const pathBelow = onPath && node.id !== currentId
    const guides: TreeGuide[] = []
    if (depth > 0) {
      const columns = Math.min(depth, TREE_MAX_INDENT)
      const ownColumn = columns - 1
      // Past the indent cap every deeper level shares the last column, so its
      // stem has to continue while any clipped ancestor still has a sibling.
      const clippedTail = depth > TREE_MAX_INDENT && tails.slice(ownColumn).some(Boolean)
      for (let col = 0; col < ownColumn; col += 1) {
        guides.push({ kind: tails[col] ? 'line' : 'blank', tail: false, path: Boolean(pathCols[col]), pathTail: false })
      }
      const elbowTail = tail || clippedTail
      guides.push({ kind: 'elbow', tail: elbowTail, path: onPath, pathTail: elbowTail && pathBelow })
    }
    rows.push({ node, depth, hasChildren: kids.length > 0, guides })
    if (kids.length && !collapsedIds.value.has(node.id)) {
      const childTails = depth === 0 ? tails : [...tails, tail]
      const childPath = depth === 0 ? pathCols : [...pathCols, pathBelow]
      for (let index = 0; index < kids.length; index += 1) {
        visit(kids[index]!, depth + 1, childTails, index < kids.length - 1, childPath)
      }
    }
  }
  for (const node of topLevelNodes.value) {
    if (!visible || visible.has(node.id)) visit(node, 0, [], false, [])
  }
  return rows
})

const filteredCount = computed(() =>
  visibleIds.value ? nodes.value.filter((node) => visibleIds.value!.has(node.id)).length : nodes.value.length,
)

const fullStat = computed(() => {
  if (!onlyUnresolved.value) return `${nodes.value.length} 个节点`
  return `${filteredCount.value} 个未解决 · 共 ${nodes.value.length} 个`
})

// ---- loading --------------------------------------------------------------

async function loadTree(silent = false): Promise<void> {
  if (!props.noteId || disposed) return
  const seq = ++treeSeq
  if (!silent) {
    treeLoading.value = true
    treeError.value = ''
    staleError.value = ''
  }
  try {
    const result = await api.productionExpandTree(props.noteId, props.notePath)
    if (seq !== treeSeq || disposed) return
    tree.value = result
    treeError.value = ''
    staleError.value = ''
    lastTreeLoad = Date.now()
    syncCollapsedForRoot(result.rootId)
    if (!silent && view.value === 'full' && pendingTreeScroll) {
      pendingTreeScroll = false
      revealCurrent()
      queueCurrentScroll('smooth')
    }
  } catch (cause) {
    if (seq !== treeSeq || disposed) return
    const message = api.errorText(cause)
    if (tree.value) staleError.value = message
    else treeError.value = message
  } finally {
    if (seq === treeSeq) treeLoading.value = false
  }
}

async function refreshNotesQuietly(): Promise<void> {
  try {
    await refreshNotes()
  } catch {
    // The list catches its own errors; the tree still works without it.
  }
}

// ---- navigation -----------------------------------------------------------

function onOpen(id: string): void {
  if (!id || id === current.value?.id) return
  if (view.value === 'full') {
    // Keep the tree open while hopping between nodes inside it; the view
    // re-centres on the newly current node once its tree arrives.
    keepTreeOnNav = true
    window.clearTimeout(stayTreeTimer)
    stayTreeTimer = window.setTimeout(() => {
      keepTreeOnNav = false
    }, 2500)
  }
  emit('open', id)
}

function openHit(hit: ExpandSearchHit): void {
  if (hit.isCurrent) return
  onOpen(hit.id)
}

function goToSource(node: ExpandNode): void {
  const quote = node.quote?.trim()
  if (!quote) return
  let targetId = node.parentId?.trim() ?? ''
  if (!nodeMap.value.has(targetId)) targetId = tree.value?.rootId?.trim() || targetId
  if (!targetId) return
  emit('source', { id: targetId, quote })
}

// ---- menu -----------------------------------------------------------------

const menu = ref<{ node: ExpandNode; top: number; left: number } | null>(null)
const menuEl = ref<HTMLElement | null>(null)

function closeMenu(restoreFocus = false): void {
  if (!menu.value) return
  menu.value = null
  const trigger = menuTrigger
  menuTrigger = null
  if (restoreFocus && trigger && trigger.isConnected) {
    void nextTick(() => trigger.focus({ preventScroll: true }))
  }
}

async function openNodeMenu(event: Event, node: ExpandNode): Promise<void> {
  const trigger = event.currentTarget as HTMLElement | null
  const rect = trigger?.getBoundingClientRect() ?? { right: 24, bottom: 24, top: 24 }
  menuTrigger = trigger
  const width = 232
  const left = Math.max(8, Math.min(rect.right - width, window.innerWidth - width - 8))
  menu.value = { node, top: rect.bottom + 4, left }
  await nextTick()
  const el = menuEl.value
  if (el) {
    const height = el.offsetHeight
    const top = Math.max(8, Math.min(rect.bottom + 4, window.innerHeight - height - 8))
    if (menu.value) {
      const fallbackTop = rect.top - height - 4
      menu.value.top = rect.bottom + 4 + height > window.innerHeight - 8 ? Math.max(8, fallbackTop) : top
    }
    const first = el.querySelector<HTMLButtonElement>('[role="menuitem"]:not(:disabled)')
    first?.focus({ preventScroll: true })
  }
}

function onMenuKeydown(event: KeyboardEvent): void {
  if (!menu.value) return
  if (event.key === 'Escape') {
    event.preventDefault()
    event.stopPropagation()
    closeMenu(true)
    return
  }
  if (event.key === 'Tab') {
    closeMenu(false)
    return
  }
  if (!['ArrowDown', 'ArrowUp', 'Home', 'End'].includes(event.key)) return
  const items = [...(menuEl.value?.querySelectorAll<HTMLButtonElement>('[role="menuitem"]:not(:disabled)') ?? [])]
  if (!items.length) return
  event.preventDefault()
  const index = items.indexOf(document.activeElement as HTMLButtonElement)
  let next = 0
  if (event.key === 'ArrowDown') next = index < 0 ? 0 : (index + 1) % items.length
  else if (event.key === 'ArrowUp') next = index <= 0 ? items.length - 1 : index - 1
  else if (event.key === 'End') next = items.length - 1
  items[next]?.focus()
}

function onDocPointerDown(event: PointerEvent): void {
  if (!menu.value) return
  const target = event.target as Node | null
  if (target && menuEl.value?.contains(target)) return
  if (target && menuTrigger?.contains(target)) return
  closeMenu(false)
}

function onWindowScrollOrResize(): void {
  if (menu.value) closeMenu(false)
}

// ---- dialog helpers -------------------------------------------------------

const renameDialog = ref<{ node: ExpandNode; value: string; error: string; busy: boolean } | null>(null)
const moveDialog = ref<{ node: ExpandNode; targetId: string; error: string; busy: boolean } | null>(null)
const deleteDialog = ref<{ node: ExpandNode; cascade: boolean; error: string; busy: boolean } | null>(null)
const dialogEl = ref<HTMLElement | null>(null)
const renameInput = ref<HTMLInputElement | null>(null)

function closeActiveDialog(force = false): void {
  const busy = Boolean(renameDialog.value?.busy || moveDialog.value?.busy || deleteDialog.value?.busy)
  if (busy && !force) return
  renameDialog.value = null
  moveDialog.value = null
  deleteDialog.value = null
  const trigger = dialogTrigger
  dialogTrigger = null
  if (trigger && trigger.isConnected) {
    void nextTick(() => trigger.focus({ preventScroll: true }))
  }
}

function openDialogWithFocus(kind: 'rename' | 'move' | 'delete', node: ExpandNode): void {
  dialogTrigger = menuTrigger || (document.activeElement as HTMLElement | null)
  closeMenu(false)
  if (kind === 'rename') {
    renameDialog.value = { node, value: node.title, error: '', busy: false }
    void nextTick(() => {
      const input = renameInput.value
      if (!input) return
      input.focus({ preventScroll: true })
      input.setSelectionRange(input.value.length, input.value.length)
    })
  } else if (kind === 'move') {
    moveDialog.value = { node, targetId: '', error: '', busy: false }
    void nextTick(() => dialogEl.value?.focus({ preventScroll: true }))
  } else {
    deleteDialog.value = { node, cascade: false, error: '', busy: false }
    void nextTick(() => dialogEl.value?.focus({ preventScroll: true }))
  }
}

function onDialogKeydown(event: KeyboardEvent): void {
  if (event.key === 'Escape') {
    event.preventDefault()
    event.stopPropagation()
    closeActiveDialog()
    return
  }
  if (event.key !== 'Tab') return
  const root = dialogEl.value
  if (!root) return
  const focusables = [...root.querySelectorAll<HTMLElement>(
    'button:not(:disabled), input:not(:disabled), textarea:not(:disabled), [href], [tabindex]:not([tabindex="-1"])',
  )].filter((el) => el.offsetParent !== null)
  if (!focusables.length) {
    event.preventDefault()
    root.focus()
    return
  }
  const first = focusables[0]
  const last = focusables[focusables.length - 1]
  const active = document.activeElement as HTMLElement | null
  if (event.shiftKey && (active === first || active === root)) {
    event.preventDefault()
    last.focus()
  } else if (!event.shiftKey && active === last) {
    event.preventDefault()
    first.focus()
  }
}

const moveCandidates = computed<{ node: ExpandNode; depth: number }[]>(() => {
  const dialog = moveDialog.value
  if (!dialog) return []
  const blocked = descendantIds(dialog.node.id)
  blocked.add(dialog.node.id)
  return orderedNodes.value.filter((row) => !blocked.has(row.node.id))
})

const moveIsNoop = computed(() => {
  const dialog = moveDialog.value
  if (!dialog) return true
  const target = dialog.targetId === ROOT_TARGET ? '' : dialog.targetId
  return !target || target === (dialog.node.parentId?.trim() ?? '')
})

const dialogChildCount = computed(() => {
  const node = deleteDialog.value?.node
  if (!node) return { direct: 0, total: 0 }
  const total = descendantIds(node.id).size
  return { direct: childCount(node), total }
})

async function openRename(node: ExpandNode): Promise<void> {
  openDialogWithFocus('rename', node)
}

function submitRename(): void {
  void runRename()
}

async function runRename(): Promise<void> {
  const dialog = renameDialog.value
  if (!dialog || dialog.busy) return
  const title = dialog.value.split(/\s+/).filter(Boolean).join(' ').trim()
  if (!title) {
    dialog.error = '标题不能为空'
    return
  }
  if (title.length > 120) {
    dialog.error = '标题最多 120 字'
    return
  }
  if (title === dialog.node.title) {
    closeActiveDialog()
    return
  }
  const node = dialog.node
  const oldTitle = node.title
  dialog.busy = true
  dialog.error = ''
  try {
    const canonical = await api.productionExpandRename(node.id, node.relPath, title)
    renameDialog.value = null
    const trigger = dialogTrigger
    dialogTrigger = null
    if (trigger && trigger.isConnected) void nextTick(() => trigger.focus({ preventScroll: true }))
    if (node.isCurrent) emit('renamed', { id: node.id, title: canonical })
    await refreshNotesQuietly()
    await loadTree(true)
    setNotice('已重命名', {
      actionLabel: '撤销',
      undo: async () => {
        await api.productionExpandRename(node.id, node.relPath, oldTitle)
        if (node.isCurrent) emit('renamed', { id: node.id, title: oldTitle })
        await refreshNotesQuietly()
        await loadTree(true)
      },
    })
  } catch (cause) {
    if (renameDialog.value) {
      dialog.busy = false
      dialog.error = api.errorText(cause)
    }
  }
}

function moveDialogChanged(): void {
  const dialog = moveDialog.value
  if (dialog) dialog.error = ''
}

function submitMove(): void {
  void runMove()
}

async function runMove(): Promise<void> {
  const dialog = moveDialog.value
  if (!dialog || dialog.busy || moveIsNoop.value) return
  const node = dialog.node
  const oldParentId = node.parentId?.trim() ?? ''
  const oldParentPath = oldParentId ? nodeMap.value.get(oldParentId)?.relPath ?? '' : ''
  const oldSiblingIds = oldParentId ? (childrenMap.value.get(oldParentId) ?? []).map((item) => item.id) : []
  const newParentId = dialog.targetId === ROOT_TARGET ? '' : dialog.targetId
  const newParent = newParentId ? nodeMap.value.get(newParentId) : undefined
  if (newParentId && !newParent) {
    dialog.error = '找不到新的父笔记，请关闭后重试'
    return
  }
  dialog.busy = true
  dialog.error = ''
  try {
    await api.productionExpandReparent({
      noteId: node.id,
      notePath: node.relPath,
      newParentId,
      newParentPath: newParent?.relPath ?? '',
    })
    const targetTitle = newParent?.title ?? ''
    moveDialog.value = null
    const trigger = dialogTrigger
    dialogTrigger = null
    if (trigger && trigger.isConnected) void nextTick(() => trigger.focus({ preventScroll: true }))
    await refreshNotesQuietly()
    await loadTree(true)
    setNotice(newParentId ? `已移动到《${targetTitle}》` : '已设为独立知识树', {
      actionLabel: '撤销',
      undo: async () => {
        await api.productionExpandReparent({
          noteId: node.id,
          notePath: node.relPath,
          newParentId: oldParentId,
          newParentPath: oldParentPath,
        })
        if (oldParentId && oldSiblingIds.includes(node.id)) {
          try {
            await api.productionExpandReorder(oldParentId, oldSiblingIds)
          } catch {
            // Siblings changed since; the node stays under its old parent at the end.
          }
        }
        await refreshNotesQuietly()
        await loadTree(true)
      },
    })
  } catch (cause) {
    if (moveDialog.value) {
      dialog.busy = false
      dialog.error = api.errorText(cause)
    }
  }
}

function deleteDialogChanged(): void {
  const dialog = deleteDialog.value
  if (dialog) dialog.error = ''
}

function submitDelete(): void {
  void runDelete()
}

async function runDelete(): Promise<void> {
  const dialog = deleteDialog.value
  if (!dialog || dialog.busy) return
  const node = dialog.node
  const cascade = dialog.cascade
  const parent = node.parentId ? nodeMap.value.get(node.parentId) : undefined
  const oldChildIds = cascade ? [] : (childrenMap.value.get(node.id) ?? []).map((item) => item.id)
  dialog.busy = true
  dialog.error = ''
  try {
    const result = await api.productionExpandDelete(node.id, node.relPath, cascade)
    deleteDialog.value = null
    const trigger = dialogTrigger
    dialogTrigger = null
    if (trigger && trigger.isConnected) void nextTick(() => trigger.focus({ preventScroll: true }))
    const count = result.deleted.length
    const text = cascade
      ? `已移入回收站，共 ${count} 篇笔记`
      : result.promoted.length
        ? `已移入回收站；${result.promoted.length} 个子问题已升为独立知识树`
        : '已移入回收站'
    setNotice(text, {
      duration: 14000,
      actionLabel: '撤销',
      undo: async () => {
        if (cascade) {
          for (const entry of [...result.deleted].reverse()) {
            await api.restoreEntry(entry.trashPath, entry.relPath)
          }
        } else {
          const target = result.deleted[0]
          if (target) await api.restoreEntry(target.trashPath, target.relPath)
          for (const child of result.promoted) {
            await api.productionExpandReparent({
              noteId: child.id,
              notePath: child.relPath,
              newParentId: child.previousParentId,
              newParentPath: target?.relPath ?? node.relPath,
            })
          }
          if (oldChildIds.length) {
            try {
              await api.productionExpandReorder(node.id, oldChildIds)
            } catch {
              // Children changed since; leave restored children in place.
            }
          }
        }
        await refreshNotesQuietly()
        await loadTree(true)
      },
    })
    await refreshNotesQuietly()
    if (node.isCurrent) {
      const parentSurvives =
        parent && !result.deleted.some((entry) => entry.relPath === parent.relPath) ? parent.id : ''
      const fallback = parentSurvives || result.promoted[0]?.id || ''
      emit('removed', fallback)
    } else {
      await loadTree(true)
    }
  } catch (cause) {
    if (deleteDialog.value) {
      dialog.busy = false
      dialog.error = api.errorText(cause)
    }
  }
}

// ---- direct node actions --------------------------------------------------

async function runAction(task: () => Promise<void>): Promise<void> {
  if (actionBusy.value) return
  actionBusy.value = true
  try {
    await task()
  } catch (cause) {
    setNotice(api.errorText(cause), { tone: 'error' })
  } finally {
    actionBusy.value = false
  }
}

function siblingsOf(node: ExpandNode): ExpandNode[] {
  const parentId = node.parentId?.trim() ?? ''
  return parentId ? childrenMap.value.get(parentId) ?? [] : []
}

function canMoveUp(node: ExpandNode): boolean {
  return siblingsOf(node).findIndex((item) => item.id === node.id) > 0
}

function canMoveDown(node: ExpandNode): boolean {
  const list = siblingsOf(node)
  const index = list.findIndex((item) => item.id === node.id)
  return index >= 0 && index < list.length - 1
}

function moveSibling(node: ExpandNode, direction: -1 | 1): void {
  closeMenu(false)
  void runAction(async () => {
    const parentId = node.parentId?.trim() ?? ''
    const siblings = siblingsOf(node)
    const ids = siblings.map((item) => item.id)
    const index = ids.indexOf(node.id)
    const swapWith = index + direction
    if (!parentId || index < 0 || swapWith < 0 || swapWith >= ids.length) return
    const reordered = [...ids]
    ;[reordered[index], reordered[swapWith]] = [reordered[swapWith], reordered[index]]
    await api.productionExpandReorder(parentId, reordered)
    await loadTree(true)
    setNotice(direction < 0 ? '已上移' : '已下移', {
      actionLabel: '撤销',
      undo: async () => {
        await api.productionExpandReorder(parentId, ids)
        await loadTree(true)
      },
    })
  })
}

function toggleResolved(node: ExpandNode): void {
  closeMenu(false)
  const nextResolved = node.state !== 'resolved'
  void runAction(async () => {
    await api.productionExpandSetStatus(node.id, node.relPath, nextResolved)
    await loadTree(true)
    setNotice(nextResolved ? '已标记为已解决' : '已重新打开', {
      actionLabel: '撤销',
      undo: async () => {
        await api.productionExpandSetStatus(node.id, node.relPath, !nextResolved)
        await loadTree(true)
      },
    })
  })
}

function detachNode(node: ExpandNode): void {
  closeMenu(false)
  void runAction(async () => {
    const oldParentId = node.parentId?.trim() ?? ''
    const oldParentPath = oldParentId ? nodeMap.value.get(oldParentId)?.relPath ?? '' : ''
    const oldSiblingIds = oldParentId ? (childrenMap.value.get(oldParentId) ?? []).map((item) => item.id) : []
    await api.productionExpandReparent({
      noteId: node.id,
      notePath: node.relPath,
      newParentId: '',
      newParentPath: '',
    })
    await refreshNotesQuietly()
    await loadTree(true)
    setNotice('已设为独立知识树', {
      actionLabel: '撤销',
      undo: async () => {
        await api.productionExpandReparent({
          noteId: node.id,
          notePath: node.relPath,
          newParentId: oldParentId,
          newParentPath: oldParentPath,
        })
        if (oldParentId && oldSiblingIds.includes(node.id)) {
          try {
            await api.productionExpandReorder(oldParentId, oldSiblingIds)
          } catch {
            // Siblings changed since; the node stays under its old parent at the end.
          }
        }
        await refreshNotesQuietly()
        await loadTree(true)
      },
    })
  })
}

// ---- notice / toast -------------------------------------------------------

const notice = ref<Notice | null>(null)

function dismissNotice(): void {
  window.clearTimeout(noticeTimer)
  notice.value = null
}

function setNotice(
  text: string,
  options: { tone?: 'info' | 'error'; actionLabel?: string; undo?: () => Promise<void>; duration?: number } = {},
): void {
  window.clearTimeout(noticeTimer)
  const id = ++noticeSeq
  notice.value = {
    id,
    text,
    tone: options.tone ?? 'info',
    actionLabel: options.actionLabel ?? '',
    undo: options.undo ?? null,
    busy: false,
  }
  const duration = options.duration ?? (options.tone === 'error' ? 12000 : 9000)
  noticeTimer = window.setTimeout(() => {
    if (notice.value?.id === id) notice.value = null
  }, duration)
}

async function runNoticeAction(): Promise<void> {
  const active = notice.value
  if (!active || active.busy) return
  if (!active.undo) {
    dismissNotice()
    return
  }
  active.busy = true
  try {
    await active.undo()
    if (notice.value?.id === active.id) dismissNotice()
  } catch (cause) {
    window.clearTimeout(noticeTimer)
    if (notice.value?.id === active.id) {
      notice.value = {
        ...active,
        tone: 'error',
        text: `撤销没有完成：${api.errorText(cause)}`,
        actionLabel: '',
        undo: null,
        busy: false,
      }
      noticeTimer = window.setTimeout(() => {
        if (notice.value?.id === active.id) notice.value = null
      }, 14000)
    }
  }
}

// ---- add sheet ------------------------------------------------------------

const sheet = reactive({
  open: false,
  parentId: '',
  parentPath: '',
  parentTitle: '',
  title: '',
  quote: '',
  blockId: '',
  mode: 'write' as SheetMode,
  busy: false,
  error: '',
  dupAck: false,
  requestKey: '',
})
const savedMode = ref<SheetMode>(readStored(STORE_MODE, 'write') === 'ai' ? 'ai' : 'write')
const questionInput = ref<HTMLTextAreaElement | null>(null)
const addButton = ref<HTMLButtonElement | null>(null)

const sheetLimit = computed(() => (sheet.mode === 'write' ? 120 : 600))
// Let the field accept a little past the limit so an over-long paste is
// explained by the counter/warning instead of being silently cut off.
const sheetInputCap = computed(() => (sheet.mode === 'write' ? 240 : 600))
const questionLength = computed(() => sheet.title.length)
const sheetTooLong = computed(() => sheet.mode === 'write' && questionLength.value > 120)

function normalizeTerm(value: string): string {
  return value.toLowerCase().replace(/[\s\p{P}\p{S}]+/gu, '')
}

function termMatches(queryTerm: string, other: string): boolean {
  if (!other) return false
  if (queryTerm === other) return true
  return Math.min(queryTerm.length, other.length) >= 4 && (queryTerm.includes(other) || other.includes(queryTerm))
}

const duplicateNode = computed<ExpandNode | null>(() => {
  const q = normalizeTerm(sheet.title)
  if (q.length < 2) return null
  for (const node of nodes.value) {
    if (node.id === sheet.parentId) continue
    if (termMatches(q, normalizeTerm(node.title)) || termMatches(q, normalizeTerm(node.question))) return node
  }
  return null
})

const canSubmit = computed(() => {
  if (sheet.busy) return false
  const hasTitle = Boolean(sheet.title.trim())
  if (sheet.mode === 'write') {
    if (!hasTitle || sheetTooLong.value) return false
  } else if (!hasTitle && !sheet.quote.trim()) {
    return false
  }
  if (duplicateNode.value && !sheet.dupAck) return false
  return true
})

const submitLabel = computed(() => {
  if (sheet.busy) return sheet.mode === 'write' ? '正在创建…' : '正在开始…'
  if (sheet.mode === 'write') return '创建并打开'
  return sheet.title.trim() ? '让 AI 成稿' : '围绕这段成稿'
})

function makeRequestKey(): string {
  return `expand-${Date.now().toString(36)}-${Math.random().toString(36).slice(2, 10)}`
}

function currentIdentity(): { id: string; relPath: string; title: string } {
  const cur = current.value
  if (cur) return { id: cur.id, relPath: cur.relPath, title: cur.title || props.noteTitle || '当前笔记' }
  return { id: props.noteId, relPath: props.notePath, title: props.noteTitle || tree.value?.rootTitle || '当前笔记' }
}

function resizeQuestion(): void {
  const el = questionInput.value
  if (!el) return
  el.style.height = 'auto'
  el.style.height = `${Math.min(Math.max(el.scrollHeight, 58), 132)}px`
}

function openSheet(
  parent: { id: string; relPath: string; title: string },
  seed?: { quote: string; blockId: string } | null,
  trigger?: HTMLElement | null,
): void {
  if (sheet.busy) return
  sheetTrigger = trigger ?? addButton.value ?? null
  sheet.open = true
  sheet.parentId = parent.id
  sheet.parentPath = parent.relPath
  sheet.parentTitle = parent.title
  sheet.title = ''
  sheet.quote = seed?.quote?.trim() ?? ''
  sheet.blockId = seed?.blockId?.trim() ?? ''
  sheet.mode = savedMode.value
  sheet.busy = false
  sheet.error = ''
  sheet.dupAck = false
  sheet.requestKey = makeRequestKey()
  void nextTick(() => {
    resizeQuestion()
    questionInput.value?.focus({ preventScroll: true })
  })
}

function openSheetForCurrent(): void {
  openSheet(currentIdentity(), null, addButton.value)
}

function openSheetForNode(node: ExpandNode): void {
  const trigger = menuTrigger
  closeMenu(false)
  openSheet({ id: node.id, relPath: node.relPath, title: node.title }, null, trigger)
}

function closeSheet(force = false): void {
  if (sheet.busy && !force) return
  if (!sheet.open) return
  sheet.open = false
  sheet.error = ''
  const trigger = sheetTrigger && sheetTrigger.isConnected ? sheetTrigger : addButton.value
  sheetTrigger = null
  if (trigger && trigger.isConnected) void nextTick(() => trigger.focus({ preventScroll: true }))
}

function setSheetMode(mode: SheetMode): void {
  if (sheet.busy || sheet.mode === mode) return
  sheet.mode = mode
  savedMode.value = mode
  writeStored(STORE_MODE, mode)
  sheet.error = ''
  sheet.dupAck = false
  void nextTick(() => {
    resizeQuestion()
    questionInput.value?.focus({ preventScroll: true })
  })
}

function removeQuote(): void {
  if (sheet.busy) return
  sheet.quote = ''
  sheet.blockId = ''
  void nextTick(() => questionInput.value?.focus({ preventScroll: true }))
}

function viewSourceFromSheet(): void {
  if (!sheet.quote.trim() || !sheet.parentId) return
  const id = sheet.parentId
  const quote = sheet.quote.trim()
  closeSheet(true)
  emit('source', { id, quote })
}

function openDuplicate(): void {
  const hit = duplicateNode.value
  if (!hit) return
  closeSheet(true)
  if (hit.id !== current.value?.id) onOpen(hit.id)
}

function applySeed(seed: ExpandSeed | null | undefined): void {
  if (!seed) return
  const key = Number(seed.key)
  if (Number.isFinite(key) && key === lastAppliedSeedKey) return
  const quote = seed?.quote?.trim() ?? ''
  if (!quote || sheet.busy) return
  if (Number.isFinite(key)) lastAppliedSeedKey = key
  openSheet(currentIdentity(), { quote, blockId: seed?.blockId ?? '' }, addButton.value)
}

function submitSheet(): void {
  void runSubmitSheet()
}

async function runSubmitSheet(): Promise<void> {
  if (!canSubmit.value) return
  const mode = sheet.mode
  const parentId = sheet.parentId
  const parentPath = sheet.parentPath
  const parentTitle = sheet.parentTitle
  const title = sheet.title.trim()
  const quote = sheet.quote.trim()
  const blockId = quote ? sheet.blockId.trim() : ''
  sheet.busy = true
  sheet.error = ''
  if (mode === 'write') {
    try {
      const created = await api.productionExpandCreate({
        parentId,
        parentPath,
        title,
        question: title,
        quote,
        blockId,
        requestKey: sheet.requestKey,
      })
      sheet.busy = false
      sheet.open = false
      sheetTrigger = null
      await refreshNotesQuietly()
      setNotice(`已创建并打开《${created.title}》`, {
        duration: 12000,
        actionLabel: '撤销',
        undo: async () => {
          const parentTarget = created.parentId || parentId
          if (props.noteId === created.id && parentTarget) {
            // Leave the new note before deleting it. Otherwise the app's
            // "current note vanished" fallback races us to an unrelated note.
            emit('open', parentTarget)
            for (let attempt = 0; attempt < 40 && props.noteId === created.id; attempt += 1) {
              await new Promise((resolve) => window.setTimeout(resolve, 50))
            }
            if (props.noteId === created.id) {
              throw new Error('没能回到父笔记，撤销已取消；请手动打开父笔记后再撤销')
            }
          }
          await api.productionExpandDelete(created.id, created.relPath, false)
          await refreshNotesQuietly()
          await loadTree(true)
        },
      })
      emit('open', created.id)
    } catch (cause) {
      sheet.busy = false
      sheet.error = api.errorText(cause)
      void nextTick(() => resizeQuestion())
    }
    return
  }
  try {
    const job = await api.productionExpandStart({
      parentId,
      parentPath,
      question: title,
      quote,
      blockId,
    })
    sheet.busy = false
    sheet.open = false
    const trigger = sheetTrigger && sheetTrigger.isConnected ? sheetTrigger : addButton.value
    sheetTrigger = null
    if (trigger && trigger.isConnected) void nextTick(() => trigger.focus({ preventScroll: true }))
    upsertJob(job, parentId, parentTitle)
    void pollJob(job.id)
  } catch (cause) {
    sheet.busy = false
    sheet.error = api.errorText(cause)
    void nextTick(() => resizeQuestion())
  }
}

watch(
  () => sheet.title,
  () => {
    sheet.dupAck = false
    if (sheet.error) sheet.error = ''
    void nextTick(() => resizeQuestion())
  },
)

// ---- generation jobs ------------------------------------------------------

const jobs = ref<ActiveJob[]>([])
const visibleJobs = computed<ActiveJob[]>(() => {
  const running = jobs.value.filter((job) => jobIsRunning(job.status))
  const finished = jobs.value
    .filter((job) => !jobIsRunning(job.status))
    .sort((left, right) => right.createdAt - left.createdAt)
    .slice(0, 1)
  return [...running, ...finished]
})

function applyJob(target: ActiveJob, job: ProductionJob): void {
  target.title = job.title || target.title
  target.status = job.status
  target.progress = Number.isFinite(job.progress) ? job.progress : target.progress
  target.currentStep = job.currentStep || target.currentStep
  target.noteId = job.noteId || target.noteId
  target.error = job.error || ''
}

function upsertJob(job: ProductionJob, parentId: string, parentTitle: string): ActiveJob {
  const existing = jobs.value.find((item) => item.id === job.id)
  if (existing) {
    applyJob(existing, job)
    return existing
  }
  const entry: ActiveJob = {
    id: job.id,
    parentId: job.options?.expandParentId || parentId,
    parentTitle: job.options?.expandParentTitle || parentTitle || '当前笔记',
    title: job.title || job.options?.expandQuestion || '知识拓展',
    status: job.status,
    progress: Number.isFinite(job.progress) ? job.progress : 0,
    currentStep: job.currentStep || '',
    noteId: job.noteId || '',
    error: job.error || '',
    createdAt: Date.now(),
    busy: false,
  }
  jobs.value = [...jobs.value.slice(-5), entry]
  return entry
}

function onJobUpdate(job: ProductionJob): void {
  const target = jobs.value.find((item) => item.id === job.id)
  if (!target) return
  const wasRunning = jobIsRunning(target.status)
  applyJob(target, job)
  if (wasRunning && !jobIsRunning(target.status)) {
    target.busy = false
    if (job.status === 'success') {
      void refreshNotesQuietly()
      void loadTree(true)
    }
  }
}

async function pollJob(id: string): Promise<void> {
  const target = jobs.value.find((item) => item.id === id)
  if (!target || !jobIsRunning(target.status)) return
  try {
    const detail = await api.productionGet(id)
    if (detail?.job) onJobUpdate(detail.job)
  } catch {
    // The event channel may still deliver the update; the next tick retries.
  }
}

async function restoreJobs(): Promise<void> {
  try {
    const list = await api.productionList()
    for (const job of list) {
      if (job.templateId !== 'expand-note' || !jobIsRunning(job.status)) continue
      if (jobs.value.some((item) => item.id === job.id)) continue
      upsertJob(job, job.options?.expandParentId || '', job.options?.expandParentTitle || '')
      void pollJob(job.id)
    }
  } catch {
    // Job history is optional; the tree keeps working without it.
  }
}

async function stopJob(job: ActiveJob): Promise<void> {
  if (job.busy || !jobIsRunning(job.status)) return
  job.busy = true
  try {
    await api.productionCancel(job.id)
    void pollJob(job.id)
  } catch (cause) {
    job.busy = false
    setNotice(api.errorText(cause), { tone: 'error' })
  }
}

async function retryJob(job: ActiveJob): Promise<void> {
  if (job.busy) return
  job.busy = true
  try {
    const next = await api.productionRetry(job.id)
    applyJob(job, next)
    job.busy = false
    void pollJob(job.id)
  } catch (cause) {
    job.busy = false
    setNotice(api.errorText(cause), { tone: 'error' })
  }
}

function dismissJob(job: ActiveJob): void {
  if (jobIsRunning(job.status) || job.busy) return
  jobs.value = jobs.value.filter((item) => item.id !== job.id)
}

function openJobNote(job: ActiveJob): void {
  if (!job.noteId) return
  onOpen(job.noteId)
}

// ---- search ---------------------------------------------------------------

async function runSearch(term: string): Promise<void> {
  const seq = ++searchSeq
  searchBusy.value = true
  searchError.value = ''
  try {
    const hits = await api.productionExpandSearch(props.noteId, props.notePath, term)
    if (seq !== searchSeq || disposed) return
    searchHits.value = hits
  } catch (cause) {
    if (seq !== searchSeq) return
    searchError.value = api.errorText(cause)
    searchHits.value = []
  } finally {
    if (seq === searchSeq) searchBusy.value = false
  }
}

watch(query, (value) => {
  window.clearTimeout(searchTimer)
  const term = value.trim()
  if (!term) {
    searchSeq += 1
    searchHits.value = []
    searchBusy.value = false
    searchError.value = ''
    return
  }
  searchBusy.value = true
  searchError.value = ''
  searchTimer = window.setTimeout(() => void runSearch(term), 180)
})

function clearSearch(): void {
  window.clearTimeout(searchTimer)
  searchSeq += 1
  query.value = ''
  searchHits.value = []
  searchError.value = ''
  searchBusy.value = false
}

function stopStayInTree(): void {
  keepTreeOnNav = false
  window.clearTimeout(stayTreeTimer)
  stayTreeTimer = 0
}

/** Expand the path to the current note, and the note itself, so its branch is visible. */
function revealCurrent(): void {
  const cur = current.value
  if (!cur) return
  const hidden = [...ancestors.value, cur].filter((node) => collapsedIds.value.has(node.id))
  if (!hidden.length) return
  const next = new Set(collapsedIds.value)
  for (const node of hidden) next.delete(node.id)
  collapsedIds.value = next
  saveCollapsed()
}

/** Centre the current row inside the rail scroller, leaving the sticky toolbar alone. */
function queueCurrentScroll(mode: 'auto' | 'smooth'): void {
  void nextTick(() => {
    window.requestAnimationFrame(() => {
      if (disposed) return
      const panel = panelEl.value
      const row = panel?.querySelector<HTMLElement>('.ex-frow.is-current')
      if (!panel || !row) return
      let scroller = panel.parentElement
      while (scroller) {
        const overflowY = window.getComputedStyle(scroller).overflowY
        if (overflowY === 'auto' || overflowY === 'scroll' || overflowY === 'overlay') break
        scroller = scroller.parentElement
      }
      if (!scroller) return
      const box = scroller.getBoundingClientRect()
      const rowBox = row.getBoundingClientRect()
      const toolbar = panel.querySelector<HTMLElement>('.ex-full-toolbar')
      // Once scrolled, the sticky toolbar covers the top of the scrollport;
      // centre the row in what is left of it.
      const sticky = toolbar ? toolbar.offsetHeight : 0
      const visibleHeight = box.height - sticky
      if (visibleHeight <= 0) return
      const contentCenter = rowBox.top + rowBox.height / 2 - box.top + scroller.scrollTop
      const max = Math.max(0, scroller.scrollHeight - scroller.clientHeight)
      const top = Math.round(Math.max(0, Math.min(max, contentCenter - sticky - visibleHeight / 2)))
      if (Math.abs(top - scroller.scrollTop) < 4) return
      const reduce = window.matchMedia('(prefers-reduced-motion: reduce)').matches
      scroller.scrollTo({ top, behavior: mode === 'smooth' && !reduce ? 'smooth' : 'auto' })
    })
  })
}

function openFullView(event?: Event): void {
  const trigger = event?.currentTarget as HTMLElement | null
  if (trigger) fullTrigger = trigger
  stopStayInTree()
  pendingTreeScroll = false
  view.value = 'full'
  clearSearch()
  revealCurrent()
  queueCurrentScroll('auto')
}

let fullTrigger: HTMLElement | null = null

function openSearchView(event?: Event): void {
  const trigger = event?.currentTarget as HTMLElement | null
  if (trigger) fullTrigger = trigger
  stopStayInTree()
  pendingTreeScroll = false
  view.value = 'full'
  clearSearch()
  void nextTick(() => {
    searchInput.value?.focus({ preventScroll: true })
  })
}

function backToFocus(): void {
  stopStayInTree()
  pendingTreeScroll = false
  view.value = 'focus'
  clearSearch()
  const trigger = fullTrigger
  fullTrigger = null
  void nextTick(() => {
    if (trigger && trigger.isConnected) trigger.focus({ preventScroll: true })
    else if (view.value === 'focus') {
      const fallback = document.querySelector<HTMLElement>('.ex-head-tools button[data-expand-open]')
      fallback?.focus({ preventScroll: true })
    }
  })
}

// ---- lifecycle ------------------------------------------------------------

function resetForNote(): void {
  closeMenu(false)
  closeActiveDialog(true)
  if (sheet.open && !sheet.busy) closeSheet(true)
  // Opening a node from the full tree keeps the tree on screen and re-centres
  // on the new node once its outline arrives.
  const stayInTree = view.value === 'full' && keepTreeOnNav
  stopStayInTree()
  pendingTreeScroll = stayInTree
  if (!stayInTree) view.value = 'focus'
  clearSearch()
  tree.value = null
  treeError.value = ''
  staleError.value = ''
}

watch(
  () => [props.noteId, props.notePath],
  () => {
    resetForNote()
    void loadTree()
  },
)

watch(
  () => props.seed?.key,
  () => applySeed(props.seed),
)

function onWindowFocus(): void {
  if (disposed || !tree.value || sheet.busy || document.hidden) return
  if (Date.now() - lastTreeLoad < 4000) return
  void loadTree(true)
}

onMounted(() => {
  disposed = false
  window.addEventListener('pointerdown', onDocPointerDown, true)
  window.addEventListener('scroll', onWindowScrollOrResize, true)
  window.addEventListener('resize', onWindowScrollOrResize)
  window.addEventListener('focus', onWindowFocus)
  document.addEventListener('visibilitychange', onWindowFocus)
  pollTimer = window.setInterval(() => {
    for (const job of jobs.value) {
      if (jobIsRunning(job.status)) void pollJob(job.id)
    }
  }, 2500)
  void api
    .onProductionUpdate(onJobUpdate)
    .then((off) => {
      if (disposed) off()
      else unlisten = off
    })
    .catch(() => {})
  void loadTree()
  void restoreJobs()
  applySeed(props.seed)
})

onBeforeUnmount(() => {
  disposed = true
  treeSeq += 1
  searchSeq += 1
  window.clearInterval(pollTimer)
  window.clearTimeout(searchTimer)
  window.clearTimeout(noticeTimer)
  window.clearTimeout(stayTreeTimer)
  stayTreeTimer = 0
  unlisten?.()
  unlisten = null
  window.removeEventListener('pointerdown', onDocPointerDown, true)
  window.removeEventListener('scroll', onWindowScrollOrResize, true)
  window.removeEventListener('resize', onWindowScrollOrResize)
  window.removeEventListener('focus', onWindowFocus)
  document.removeEventListener('visibilitychange', onWindowFocus)
})
</script>

<template>
  <section ref="panelEl" class="expand-panel" aria-label="知识拓展">
    <header class="ex-top">
      <template v-if="view === 'focus'">
        <div class="ex-head">
          <div class="ex-head-main">
            <div class="ex-head-title">
              <GitBranch :size="16" aria-hidden="true" />
              <h2>知识树</h2>
            </div>
            <p class="ex-head-sub">{{ subtitle }}</p>
          </div>
          <div v-if="tree && !initialLoading" class="ex-head-tools">
            <button type="button" class="ex-tool" data-expand-open="search" @click="openSearchView($event)">
              <Search :size="15" aria-hidden="true" /><span>搜索</span>
            </button>
            <button type="button" class="ex-tool" data-expand-open="full" @click="openFullView($event)">
              <ListTree :size="15" aria-hidden="true" /><span>完整树</span>
            </button>
          </div>
        </div>
      </template>
      <template v-else>
        <div class="ex-full-head">
          <button type="button" class="ex-back" @click="backToFocus">
            <ArrowLeft :size="16" aria-hidden="true" /><span>回到当前</span>
          </button>
          <div class="ex-full-heading">
            <h2>完整树</h2>
            <span v-if="tree" class="ex-full-head-count">{{ nodes.length }} 个节点</span>
          </div>
        </div>
      </template>
    </header>

    <div v-if="view === 'full' && tree" class="ex-full-toolbar">
      <div class="ex-search">
        <Search :size="16" class="ex-search-icon" aria-hidden="true" />
        <input
          ref="searchInput"
          v-model="query"
          type="search"
          class="ex-search-input"
          placeholder="搜索问题标题或正文"
          aria-label="在知识树中搜索"
          autocomplete="off"
          spellcheck="false"
        />
        <button v-if="query" type="button" class="ex-icon-btn ex-search-clear" aria-label="清空搜索" @click="clearSearch">
          <X :size="16" aria-hidden="true" />
        </button>
      </div>
      <div class="ex-full-tools">
        <button
          type="button"
          class="ex-filter-btn"
          :class="{ 'is-active': onlyUnresolved }"
          :aria-pressed="onlyUnresolved"
          @click="toggleFilter"
        >
          <Filter :size="15" aria-hidden="true" /><span>只看未解决</span>
        </button>
        <span class="ex-full-stat">{{ fullStat }}</span>
      </div>
    </div>

    <div class="ex-content">
      <div v-if="staleError && tree" class="ex-stale" role="alert">
        <CircleAlert :size="16" aria-hidden="true" />
        <span>没有刷新成功：{{ staleError }}</span>
        <button type="button" class="ex-link-btn" @click="loadTree(true)">重试</button>
      </div>

      <section v-if="visibleJobs.length" class="ex-jobs" aria-label="生成任务">
        <article
          v-for="job in visibleJobs"
          :key="job.id"
          class="ex-job"
          :class="{ 'is-done': job.status === 'success', 'is-error': job.status === 'error' }"
          aria-live="polite"
        >
          <div class="ex-job-head">
            <span class="ex-job-title">
              <LoaderCircle v-if="jobIsRunning(job.status)" :size="16" class="ex-spin" aria-hidden="true" />
              <Check v-else-if="job.status === 'success'" :size="16" aria-hidden="true" />
              <CircleAlert v-else-if="job.status === 'error'" :size="16" aria-hidden="true" />
              <Square v-else :size="15" aria-hidden="true" />
              <span>{{ job.title }}</span>
            </span>
            <button
              v-if="job.status === 'success' && job.noteId"
              type="button"
              class="ex-job-open"
              @click="openJobNote(job)"
            >
              <span>打开</span><ArrowUpRight :size="15" aria-hidden="true" />
            </button>
            <button
              v-else-if="!jobIsRunning(job.status)"
              type="button"
              class="ex-icon-btn"
              aria-label="关闭任务提示"
              @click="dismissJob(job)"
            >
              <X :size="16" aria-hidden="true" />
            </button>
          </div>
          <p v-if="jobIsRunning(job.status)" class="ex-job-meta">
            <span>为《{{ job.parentTitle }}》成稿 · {{ job.currentStep || '正在生成' }} {{ job.progress }}%</span>
            <button type="button" class="ex-job-stop" :disabled="job.busy" @click="stopJob(job)">
              <LoaderCircle v-if="job.busy" :size="14" class="ex-spin" aria-hidden="true" />
              <Square v-else :size="13" aria-hidden="true" />
              <span>{{ job.busy ? '正在停止…' : '停止' }}</span>
            </button>
          </p>
          <div
            v-if="jobIsRunning(job.status)"
            class="ex-job-bar"
            role="progressbar"
            :aria-valuenow="Math.max(0, Math.min(100, job.progress))"
            aria-valuemin="0"
            aria-valuemax="100"
            aria-label="成稿进度"
          >
            <span :style="{ width: `${Math.max(0, Math.min(100, job.progress))}%` }"></span>
          </div>
          <div v-else-if="job.status === 'success'" class="ex-job-meta is-done">
            <span>新笔记已写入《{{ job.parentTitle }}》的知识树。</span>
          </div>
          <div v-else-if="job.status === 'error'" class="ex-job-meta is-error">
            <span>{{ job.error || '生成失败，可以重试。' }}</span>
            <button type="button" class="ex-job-retry" :disabled="job.busy" @click="retryJob(job)">
              <LoaderCircle v-if="job.busy" :size="14" class="ex-spin" aria-hidden="true" />
              <RotateCcw v-else :size="14" aria-hidden="true" />
              <span>{{ job.busy ? '正在重试…' : '重试' }}</span>
            </button>
          </div>
          <p v-else class="ex-job-meta">已停止；未完成的笔记不会入库。</p>
        </article>
      </section>

      <div v-if="initialLoading" class="ex-skeleton" role="status" aria-live="polite" aria-busy="true">
        <span class="ex-sr-only">正在加载知识树</span>
        <div v-for="n in 4" :key="n" class="ex-skel-row" aria-hidden="true">
          <span class="ex-skel-icon"></span>
          <span class="ex-skel-lines">
            <span class="ex-skel-line" :style="{ width: n % 2 ? '68%' : '52%' }"></span>
            <span class="ex-skel-line is-short"></span>
          </span>
        </div>
      </div>

      <div v-else-if="treeError && !tree" class="ex-state" role="alert">
        <CircleAlert :size="24" aria-hidden="true" />
        <p class="ex-state-text">{{ treeError }}</p>
        <button type="button" class="ex-btn is-primary" @click="loadTree()">
          <RefreshCw :size="15" aria-hidden="true" /><span>重试</span>
        </button>
      </div>

      <template v-else-if="tree">
        <!-- Focus view: path, provenance, current note and its direct children -->
        <template v-if="view === 'focus'">
          <nav v-if="ancestors.length" class="ex-crumbs" aria-label="所在路径">
            <template v-for="item in crumbItems" :key="item.kind === 'node' ? item.node.id : item.key">
              <button
                v-if="item.kind === 'node'"
                type="button"
                class="ex-crumb"
                :title="item.node.title"
                @click="onOpen(item.node.id)"
              >
                <span class="ex-crumb-label">{{ item.node.title }}</span>
              </button>
              <span v-else class="ex-crumb-gap" aria-hidden="true">…</span>
              <ChevronRight class="ex-crumb-sep" :size="14" aria-hidden="true" />
            </template>
            <span class="ex-crumb-current" aria-current="page">{{ current?.title || noteTitle }}</span>
          </nav>

          <div v-if="current" class="ex-current" :class="{ 'is-resolved': current.state === 'resolved' }">
            <div class="ex-current-top">
              <span class="ex-current-label">当前笔记</span>
              <button
                type="button"
                class="ex-icon-btn ex-current-more"
                :aria-label="`《${current.title}》的更多操作`"
                @click="openNodeMenu($event, current)"
              >
                <Ellipsis :size="18" aria-hidden="true" />
              </button>
            </div>
            <div class="ex-current-title-row">
              <component
                :is="stateIcon(current)"
                class="ex-state-icon"
                :class="`is-${current.state}`"
                :size="20"
                aria-hidden="true"
              />
              <h3 class="ex-current-title">{{ current.title || noteTitle }}</h3>
            </div>
            <div class="ex-current-meta">
              <span class="ex-chip" :class="`is-${current.state}`">{{ stateLabel(current) }}</span>
              <span v-if="current.question && current.question !== current.title" class="ex-current-q">{{ current.question }}</span>
            </div>
          </div>

          <section v-if="current && origin" class="ex-origin" aria-label="来源">
            <div class="ex-origin-row">
              <CornerDownRight :size="15" class="ex-origin-icon" aria-hidden="true" />
              <span class="ex-origin-from">来自</span>
              <button
                v-if="origin.linkId"
                type="button"
                class="ex-origin-link"
                :title="origin.title"
                @click="onOpen(origin.linkId)"
              >
                《{{ origin.title }}》
              </button>
              <span v-else class="ex-origin-static">《{{ origin.title }}》</span>
            </div>
            <div v-if="current.quote" class="ex-origin-quote">
              <blockquote>{{ current.quote }}</blockquote>
              <button
                v-if="origin.sourceId"
                type="button"
                class="ex-origin-jump"
                @click="goToSource(current)"
              >
                <LocateFixed :size="14" aria-hidden="true" /><span>回到原文位置</span>
              </button>
            </div>
          </section>

          <div class="ex-section-head">
            <h3>子问题</h3>
            <span v-if="directChildren.length" class="ex-section-count">{{ directChildren.length }}</span>
          </div>

          <ul v-if="directChildren.length" class="ex-children" aria-label="子问题">
            <li v-for="child in directChildren" :key="child.id" class="ex-child">
              <button
                type="button"
                class="ex-child-main"
                :aria-label="childAria(child)"
                @click="onOpen(child.id)"
              >
                <component
                  :is="stateIcon(child)"
                  class="ex-state-icon"
                  :class="`is-${child.state}`"
                  :size="19"
                  aria-hidden="true"
                />
                <span class="ex-child-text">
                  <span class="ex-child-title">{{ child.title }}</span>
                  <span class="ex-child-meta">{{ childMeta(child) }}</span>
                </span>
              </button>
              <button
                type="button"
                class="ex-more"
                :aria-label="`《${child.title}》的更多操作`"
                @click="openNodeMenu($event, child)"
              >
                <Ellipsis :size="18" aria-hidden="true" />
              </button>
            </li>
          </ul>
          <div v-else class="ex-empty">
            <p class="ex-empty-title">还没有子问题</p>
            <p class="ex-empty-hint">在正文里选中一段再点「拓展」，或在下方添加一个问题。</p>
          </div>
        </template>

        <!-- Full tree view -->
        <template v-else>
          <ul v-if="query.trim()" class="ex-results" aria-label="搜索结果">
            <li v-if="searchBusy && !searchHits.length" class="ex-results-status">
              <LoaderCircle :size="16" class="ex-spin" aria-hidden="true" /><span>正在搜索…</span>
            </li>
            <li v-else-if="searchError" class="ex-results-status is-error" role="alert">
              <span>{{ searchError }}</span>
            </li>
            <li v-else-if="!searchHits.length" class="ex-results-status">
              <span>没有找到包含「{{ query.trim() }}」的子问题。</span>
            </li>
            <li v-for="hit in searchHits" :key="hit.id" class="ex-result">
              <button
                type="button"
                class="ex-result-main"
                :disabled="hit.isCurrent"
                :aria-label="`${hit.title}，${stateLabelText(hit.state)}${hit.isCurrent ? '，当前笔记' : ''}`"
                @click="openHit(hit)"
              >
                <span class="ex-result-title">{{ hit.title }}</span>
                <span v-if="hit.snippet && hit.snippet !== hit.title" class="ex-result-snippet">{{ hit.snippet }}</span>
                <span class="ex-result-meta">
                  {{ stateLabelText(hit.state) }} · {{ hit.matchedIn === 'body' ? '正文命中' : '标题命中' }}
                  <template v-if="hit.isCurrent"> · 当前笔记</template>
                </span>
              </button>
            </li>
          </ul>
          <template v-else>
            <div v-if="!fullRows.length" class="ex-empty">
              <p class="ex-empty-title">没有被未解决的问题</p>
              <button type="button" class="ex-btn" @click="toggleFilter">查看全部节点</button>
            </div>
            <ul v-else class="ex-full-list" :style="{ '--ex-tree-step': `${TREE_STEP}px` }" aria-label="完整知识树">
              <li
                v-for="row in fullRows"
                :key="row.node.id"
                class="ex-frow"
                :class="{ 'is-current': row.node.isCurrent, 'is-leaf': !row.hasChildren }"
              >
                <span v-if="row.guides.length" class="ex-guides" aria-hidden="true">
                  <span
                    v-for="(guide, gi) in row.guides"
                    :key="gi"
                    class="ex-guide"
                    :class="[`is-${guide.kind}`, { 'is-tail': guide.tail, 'is-path': guide.path, 'is-pathtail': guide.pathTail }]"
                  ></span>
                </span>
                <button
                  v-if="row.hasChildren"
                  type="button"
                  class="ex-chev"
                  :aria-expanded="!collapsedIds.has(row.node.id)"
                  :aria-label="`${collapsedIds.has(row.node.id) ? '展开' : '折叠'}《${row.node.title}》的子问题`"
                  @click="toggleCollapsed(row.node.id)"
                >
                  <ChevronRight v-if="collapsedIds.has(row.node.id)" :size="16" aria-hidden="true" />
                  <ChevronDown v-else :size="16" aria-hidden="true" />
                </button>
                <span v-else class="ex-chev ex-chev-leaf" aria-hidden="true">
                  <component :is="stateIcon(row.node)" class="ex-state-icon" :class="`is-${row.node.state}`" :size="16" />
                </span>
                <button
                  type="button"
                  class="ex-frow-main"
                  :disabled="row.node.isCurrent"
                  :aria-label="`${stateLabel(row.node)}，第 ${row.depth + 1} 层${childCount(row.node) ? `，${childCount(row.node)} 个子问题` : ''}。${row.node.isCurrent ? '当前笔记' : `打开《${row.node.title}》`}`"
                  @click="onOpen(row.node.id)"
                >
                  <span class="ex-frow-text">
                    <span class="ex-frow-title">
                      <component
                        v-if="row.hasChildren"
                        :is="stateIcon(row.node)"
                        class="ex-state-icon ex-frow-state"
                        :class="`is-${row.node.state}`"
                        :size="16"
                        aria-hidden="true"
                      />
                      <span>{{ row.node.title }}</span>
                    </span>
                    <span class="ex-frow-meta">
                      {{ stateLabel(row.node) }}
                      <template v-if="childCount(row.node)"> · {{ childCount(row.node) }} 个子问题</template>
                      <template v-if="row.node.isCurrent"> · 当前笔记</template>
                      <template v-if="row.depth > TREE_MAX_INDENT"> · 第 {{ row.depth + 1 }} 层</template>
                    </span>
                  </span>
                </button>
                <button
                  v-if="!row.node.isCurrent"
                  type="button"
                  class="ex-more ex-frow-more"
                  :aria-label="`《${row.node.title}》的更多操作`"
                  @click="openNodeMenu($event, row.node)"
                >
                  <Ellipsis :size="18" aria-hidden="true" />
                </button>
                <span v-else class="ex-frow-more ex-frow-more-spacer" aria-hidden="true"></span>
              </li>
            </ul>
          </template>
        </template>
      </template>
    </div>

    <div v-if="notice && !sheet.open" class="ex-notice" :class="`is-${notice.tone}`" :role="notice.tone === 'error' ? 'alert' : 'status'" aria-live="polite">
      <span class="ex-notice-text">{{ notice.text }}</span>
      <button
        v-if="notice.actionLabel"
        type="button"
        class="ex-notice-action"
        :disabled="notice.busy"
        @click="runNoticeAction"
      >
        <LoaderCircle v-if="notice.busy" :size="15" class="ex-spin" aria-hidden="true" />
        <span>{{ notice.busy ? '正在撤销…' : notice.actionLabel }}</span>
      </button>
      <button type="button" class="ex-icon-btn ex-notice-close" aria-label="关闭提示" @click="dismissNotice">
        <X :size="16" aria-hidden="true" />
      </button>
    </div>

    <div class="ex-dock" :class="{ 'is-sheet': sheet.open }">
      <template v-if="!sheet.open">
        <button ref="addButton" type="button" class="ex-add-btn" @click="openSheetForCurrent">
          <Plus :size="18" aria-hidden="true" /><span>添加子问题</span>
        </button>
      </template>
      <form v-else class="ex-sheet" novalidate @submit.prevent="submitSheet" @keydown.esc.stop.prevent="closeSheet()">
        <div class="ex-sheet-head">
          <div class="ex-sheet-heading">
            <span class="ex-sheet-eyebrow">添加到</span>
            <span class="ex-sheet-parent" :title="sheet.parentTitle">《{{ sheet.parentTitle }}》</span>
          </div>
          <button
            type="button"
            class="ex-icon-btn"
            aria-label="关闭添加面板"
            :disabled="sheet.busy"
            @click="closeSheet()"
          >
            <X :size="18" aria-hidden="true" />
          </button>
        </div>

        <div class="ex-modes" role="radiogroup" aria-label="创建方式">
          <button
            type="button"
            role="radio"
            class="ex-mode"
            :class="{ 'is-active': sheet.mode === 'write' }"
            :aria-checked="sheet.mode === 'write'"
            :disabled="sheet.busy"
            @click="setSheetMode('write')"
          >
            <Pencil :size="15" aria-hidden="true" /><span>我来写</span>
          </button>
          <button
            type="button"
            role="radio"
            class="ex-mode"
            :class="{ 'is-active': sheet.mode === 'ai' }"
            :aria-checked="sheet.mode === 'ai'"
            :disabled="sheet.busy"
            @click="setSheetMode('ai')"
          >
            <Sparkles :size="15" aria-hidden="true" /><span>AI 成稿</span>
          </button>
        </div>
        <p class="ex-mode-hint">
          {{ sheet.mode === 'write' ? '立即建一篇空白子笔记并打开，正文由你来写。' : 'AI 写完整篇后再加入知识树，原笔记不改动。' }}
        </p>

        <div v-if="sheet.quote" class="ex-sheet-quote">
          <div class="ex-sheet-quote-head">
            <Quote :size="15" aria-hidden="true" /><span>引用原文</span>
            <span class="ex-sheet-quote-actions">
              <button v-if="sheet.parentId" type="button" class="ex-link-btn" :disabled="sheet.busy" @click="viewSourceFromSheet">查看原文</button>
              <button type="button" class="ex-icon-btn" aria-label="移除引用" :disabled="sheet.busy" @click="removeQuote">
                <X :size="15" aria-hidden="true" />
              </button>
            </span>
          </div>
          <blockquote>{{ sheet.quote }}</blockquote>
        </div>

        <label class="ex-field" for="expandQuestion">
          <span class="ex-field-label">{{ sheet.mode === 'write' ? '要拆出的子问题' : '想深入了解什么' }}</span>
          <textarea
            id="expandQuestion"
            ref="questionInput"
            v-model="sheet.title"
            rows="2"
            :maxlength="sheetInputCap"
            :disabled="sheet.busy"
            :placeholder="sheet.quote ? '围绕上面这段，想问什么？' : '写下一个具体、可回答的问题'"
            @input="resizeQuestion"
            @keydown.ctrl.enter.prevent="submitSheet"
            @keydown.meta.enter.prevent="submitSheet"
          ></textarea>
          <span class="ex-field-foot">
            <span>{{ sheet.mode === 'write' ? '标题最多 120 字' : '可留空，只围绕引用原文成稿' }}</span>
            <span class="ex-counter" :class="{ 'is-over': sheetTooLong }">{{ questionLength }}/{{ sheetLimit }}</span>
          </span>
        </label>
        <p v-if="sheetTooLong" class="ex-sheet-warn" role="alert">自己写时标题最多 120 字；更长的说明可以写进正文，或切到 AI 成稿。</p>

        <div v-if="duplicateNode && !sheet.dupAck" class="ex-dup" role="status">
          <p>树里已有相近的问题：<b>《{{ duplicateNode.title }}》</b></p>
          <div class="ex-dup-actions">
            <button type="button" class="ex-btn" @click="openDuplicate">打开已有</button>
            <button type="button" class="ex-btn is-ghost" @click="sheet.dupAck = true">仍然创建</button>
          </div>
        </div>

        <p v-if="sheet.error" class="ex-error" role="alert">{{ sheet.error }}</p>

        <button type="submit" class="ex-submit" :disabled="!canSubmit">
          <LoaderCircle v-if="sheet.busy" :size="18" class="ex-spin" aria-hidden="true" />
          <Plus v-else-if="sheet.mode === 'write'" :size="18" aria-hidden="true" />
          <Sparkles v-else :size="18" aria-hidden="true" />
          <span>{{ submitLabel }}</span>
        </button>
        <p class="ex-submit-hint">
          {{ sheet.mode === 'write' ? '保存为独立子笔记，原笔记不会被改动。' : '生成完成后会出现在当前父问题下面。' }}
        </p>
      </form>
    </div>

    <!-- Floating node menu -->
    <Teleport to="body">
      <div
        v-if="menu"
        ref="menuEl"
        class="ex-menu"
        role="menu"
        :aria-label="`《${menu.node.title}》的操作`"
        :style="{ top: `${menu.top}px`, left: `${menu.left}px` }"
        @keydown="onMenuKeydown"
      >
        <div class="ex-menu-head">{{ menu.node.title }}</div>
        <button type="button" role="menuitem" class="ex-menu-item" @click="openSheetForNode(menu.node)">
          <Plus :size="16" aria-hidden="true" /><span>添加子问题</span>
        </button>
        <button type="button" role="menuitem" class="ex-menu-item" @click="openRename(menu.node)">
          <Pencil :size="16" aria-hidden="true" /><span>重命名</span>
        </button>
        <template v-if="canMoveUp(menu.node) || canMoveDown(menu.node)">
          <button
            type="button"
            role="menuitem"
            class="ex-menu-item"
            :disabled="!canMoveUp(menu.node) || actionBusy"
            @click="moveSibling(menu.node, -1)"
          >
            <ArrowUp :size="16" aria-hidden="true" /><span>上移</span>
          </button>
          <button
            type="button"
            role="menuitem"
            class="ex-menu-item"
            :disabled="!canMoveDown(menu.node) || actionBusy"
            @click="moveSibling(menu.node, 1)"
          >
            <ArrowDown :size="16" aria-hidden="true" /><span>下移</span>
          </button>
        </template>
        <div class="ex-menu-sep" role="separator"></div>
        <button type="button" role="menuitem" class="ex-menu-item" :disabled="actionBusy" @click="toggleResolved(menu.node)">
          <component :is="menu.node.state === 'resolved' ? RotateCcw : CircleCheck" :size="16" aria-hidden="true" />
          <span>{{ menu.node.state === 'resolved' ? '重新打开' : '标记已解决' }}</span>
        </button>
        <button
          v-if="hasParent(menu.node)"
          type="button"
          role="menuitem"
          class="ex-menu-item"
          :disabled="actionBusy"
          @click="openDialogWithFocus('move', menu.node)"
        >
          <FolderInput :size="16" aria-hidden="true" /><span>移动到…</span>
        </button>
        <button
          v-if="hasParent(menu.node)"
          type="button"
          role="menuitem"
          class="ex-menu-item"
          :disabled="actionBusy"
          @click="detachNode(menu.node)"
        >
          <Unlink :size="16" aria-hidden="true" /><span>设为独立知识树</span>
        </button>
        <div class="ex-menu-sep" role="separator"></div>
        <button
          type="button"
          role="menuitem"
          class="ex-menu-item is-danger"
          :disabled="actionBusy"
          @click="openDialogWithFocus('delete', menu.node)"
        >
          <Trash2 :size="16" aria-hidden="true" /><span>移入回收站</span>
        </button>
      </div>
    </Teleport>

    <!-- Rename dialog -->
    <Teleport to="body">
      <div v-if="renameDialog" class="ex-backdrop" @click.self="closeActiveDialog()" @keydown="onDialogKeydown">
        <div ref="dialogEl" class="ex-modal" role="dialog" aria-modal="true" aria-labelledby="exRenameTitle" tabindex="-1">
          <h3 id="exRenameTitle" class="ex-modal-title">重命名子问题</h3>
          <p class="ex-modal-sub">只改标题，文件名和正文保持不变。</p>
          <label class="ex-field" for="exRenameInput">
            <span class="ex-field-label">标题</span>
            <input
              id="exRenameInput"
              ref="renameInput"
              v-model="renameDialog.value"
              class="ex-input"
              type="text"
              maxlength="120"
              autocomplete="off"
              :disabled="renameDialog.busy"
              @keydown.enter.prevent="submitRename"
            />
          </label>
          <p v-if="renameDialog.error" class="ex-error" role="alert">{{ renameDialog.error }}</p>
          <div class="ex-modal-actions">
            <button type="button" class="ex-btn" :disabled="renameDialog.busy" @click="closeActiveDialog()">取消</button>
            <button
              type="button"
              class="ex-btn is-primary"
              :disabled="renameDialog.busy || !renameDialog.value.trim()"
              @click="submitRename"
            >
              <LoaderCircle v-if="renameDialog.busy" :size="16" class="ex-spin" aria-hidden="true" />
              <span>{{ renameDialog.busy ? '正在保存…' : '保存' }}</span>
            </button>
          </div>
        </div>
      </div>
    </Teleport>

    <!-- Move dialog -->
    <Teleport to="body">
      <div v-if="moveDialog" class="ex-backdrop" @click.self="closeActiveDialog()" @keydown="onDialogKeydown">
        <div ref="dialogEl" class="ex-modal" role="dialog" aria-modal="true" aria-labelledby="exMoveTitle" tabindex="-1">
          <h3 id="exMoveTitle" class="ex-modal-title">移动《{{ moveDialog.node.title }}》</h3>
          <p class="ex-modal-sub">
            选择新的父问题；它自己的 {{ descendantIds(moveDialog.node.id).size }} 个子问题会一起移动。
          </p>
          <div class="ex-move-list" role="radiogroup" aria-label="新的父级">
            <label
              v-if="hasParent(moveDialog.node)"
              class="ex-radio"
              :class="{ 'is-selected': moveDialog.targetId === ROOT_TARGET }"
            >
              <input
                v-model="moveDialog.targetId"
                type="radio"
                name="exMoveTarget"
                :value="ROOT_TARGET"
                :disabled="moveDialog.busy"
                @change="moveDialogChanged"
              />
              <span class="ex-radio-text">
                <b>设为独立知识树</b>
                <small>不再隶属任何父问题</small>
              </span>
            </label>
            <label
              v-for="row in moveCandidates"
              :key="row.node.id"
              class="ex-radio"
              :class="{ 'is-selected': moveDialog.targetId === row.node.id }"
              :style="{ paddingLeft: `${12 + Math.min(row.depth, 4) * 14}px` }"
            >
              <input
                v-model="moveDialog.targetId"
                type="radio"
                name="exMoveTarget"
                :value="row.node.id"
                :disabled="moveDialog.busy"
                @change="moveDialogChanged"
              />
              <span class="ex-radio-text">
                <b>{{ row.node.title }}</b>
                <small>{{ row.node.isCurrent ? '当前笔记' : stateLabel(row.node) }}</small>
              </span>
            </label>
            <p v-if="!moveCandidates.length && !hasParent(moveDialog.node)" class="ex-move-empty">
              这棵树里没有其他可用的父节点。
            </p>
          </div>
          <p v-if="moveDialog.node.quote" class="ex-modal-note">
            <Quote :size="15" aria-hidden="true" />
            <span>原有的来源摘录会保留在这条子笔记里，新的父级不再绑定这段引用。</span>
          </p>
          <p v-if="moveDialog.error" class="ex-error" role="alert">{{ moveDialog.error }}</p>
          <div class="ex-modal-actions">
            <button type="button" class="ex-btn" :disabled="moveDialog.busy" @click="closeActiveDialog()">取消</button>
            <button
              type="button"
              class="ex-btn is-primary"
              :disabled="moveDialog.busy || moveIsNoop"
              @click="submitMove"
            >
              <LoaderCircle v-if="moveDialog.busy" :size="16" class="ex-spin" aria-hidden="true" />
              <span>{{ moveDialog.busy ? '正在移动…' : '移动' }}</span>
            </button>
          </div>
        </div>
      </div>
    </Teleport>

    <!-- Delete dialog -->
    <Teleport to="body">
      <div v-if="deleteDialog" class="ex-backdrop" @click.self="closeActiveDialog()" @keydown="onDialogKeydown">
        <div ref="dialogEl" class="ex-modal" role="dialog" aria-modal="true" aria-labelledby="exDeleteTitle" tabindex="-1">
          <h3 id="exDeleteTitle" class="ex-modal-title">
            {{ dialogChildCount.total ? '移入回收站？' : `移入回收站《${deleteDialog.node.title}》？` }}
          </h3>
          <p v-if="dialogChildCount.total" class="ex-modal-sub">
            《{{ deleteDialog.node.title }}》还有 {{ dialogChildCount.total }} 个子问题，请选择怎样处理它们。
          </p>
          <p v-else class="ex-modal-sub">这篇笔记会进入回收站，操作后可以立即撤销。</p>
          <div v-if="dialogChildCount.total" class="ex-move-list" role="radiogroup" aria-label="子问题处理方式">
            <label class="ex-radio" :class="{ 'is-selected': !deleteDialog.cascade }">
              <input v-model="deleteDialog.cascade" type="radio" name="exDeleteMode" :value="false" :disabled="deleteDialog.busy" @change="deleteDialogChanged" />
              <span class="ex-radio-text">
                <b>保留子问题，升为独立知识树</b>
                <small>{{ dialogChildCount.direct }} 个直接子问题成为新的树根，更深的层级保持不变。</small>
              </span>
            </label>
            <label class="ex-radio is-danger" :class="{ 'is-selected': deleteDialog.cascade }">
              <input v-model="deleteDialog.cascade" type="radio" name="exDeleteMode" :value="true" :disabled="deleteDialog.busy" @change="deleteDialogChanged" />
              <span class="ex-radio-text">
                <b>连同 {{ dialogChildCount.total }} 个子问题一起移入回收站</b>
                <small>共 {{ dialogChildCount.total + 1 }} 篇笔记进入回收站，撤销可全部恢复。</small>
              </span>
            </label>
          </div>
          <p v-if="deleteDialog.node.isCurrent" class="ex-modal-note">
            <CircleAlert :size="15" aria-hidden="true" />
            <span>这是当前打开的笔记，移入回收站后会跳到父笔记或新的树根。</span>
          </p>
          <p v-if="deleteDialog.error" class="ex-error" role="alert">{{ deleteDialog.error }}</p>
          <div class="ex-modal-actions">
            <button type="button" class="ex-btn" :disabled="deleteDialog.busy" @click="closeActiveDialog()">取消</button>
            <button
              type="button"
              class="ex-btn is-danger"
              :disabled="deleteDialog.busy"
              @click="submitDelete"
            >
              <LoaderCircle v-if="deleteDialog.busy" :size="16" class="ex-spin" aria-hidden="true" />
              <Trash2 v-else :size="16" aria-hidden="true" />
              <span>{{ deleteDialog.busy ? '正在移入…' : '移入回收站' }}</span>
            </button>
          </div>
        </div>
      </div>
    </Teleport>
  </section>
</template>

<style scoped>
/* Follow the host workbench system: quiet neutral surfaces, ink primary
   actions, 7px controls. Blue stays reserved for progress, links and focus. */
.expand-panel,
.ex-menu,
.ex-backdrop,
.ex-modal {
  --ex-t: background-color 0.13s ease, border-color 0.13s ease, color 0.13s ease,
    box-shadow 0.13s ease, opacity 0.13s ease, transform 0.13s cubic-bezier(0.22, 1, 0.36, 1);
}

.expand-panel {
  display: flex;
  flex: 1 0 auto;
  flex-direction: column;
  min-width: 0;
  color: var(--shell-ink);
  font-family: var(--shell-font);
  font-size: 13px;
  line-height: 1.5;
  -webkit-font-smoothing: antialiased;
  text-rendering: optimizeLegibility;
}

/* shell.css pads every .rail-body, which outranks facts.css'
   `.rail-body.is-expand { padding: 0 }`. The panel owns its own gutters
   (.ex-top / .ex-content / .ex-dock), so without this the rail is inset twice
   and the sticky dock leaves a strip of scrolled list visible beneath it. */
:global(.note-layout .rail-body.is-expand) {
  padding: 0;
}

.ex-top {
  flex: none;
  padding: 14px 16px 12px;
}

.ex-head {
  display: flex;
  align-items: flex-start;
  justify-content: space-between;
  gap: 10px;
}

.ex-head-main {
  min-width: 0;
}

.ex-head-title {
  display: flex;
  align-items: center;
  gap: 7px;
  color: var(--shell-ink);
}

.ex-head-title svg {
  flex: none;
  color: var(--shell-ink-2);
}

.ex-head-title h2,
.ex-full-heading h2 {
  margin: 0;
  color: var(--shell-ink);
  font-size: 14.5px;
  font-weight: 600;
  letter-spacing: 0;
  line-height: 1.4;
}

.ex-head-sub {
  margin: 3px 0 0 23px;
  color: var(--shell-ink-3);
  font-size: 12px;
  line-height: 1.5;
  font-variant-numeric: tabular-nums;
  text-wrap: balance;
}

.ex-head-tools {
  display: flex;
  flex: none;
  align-items: center;
  gap: 2px;
  margin-top: -7px;
  margin-right: -8px;
}

.ex-tool {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  gap: 4px;
  min-height: 40px;
  padding: 0 8px;
  border: 0;
  border-radius: 6px;
  background: transparent;
  color: var(--shell-ink-2);
  font: 500 12.5px/1.2 var(--shell-font);
  white-space: nowrap;
  cursor: pointer;
  transition: var(--ex-t);
}

.ex-tool svg {
  flex: none;
}

.ex-tool:hover {
  background: var(--shell-hover);
  color: var(--shell-ink);
}

.ex-tool:active {
  background: var(--shell-pressed);
}

.ex-content {
  display: flex;
  flex: 1 0 auto;
  flex-direction: column;
  gap: 12px;
  padding: 0 16px 18px;
  min-width: 0;
}

.ex-sr-only {
  position: absolute;
  width: 1px;
  height: 1px;
  overflow: hidden;
  clip: rect(0 0 0 0);
  white-space: nowrap;
}

/* ---- focus rings, header, crumbs ----------------------------------------- */

button:focus-visible,
input:focus-visible,
textarea:focus-visible,
[tabindex]:focus-visible {
  outline: 2px solid var(--blue);
  outline-offset: 2px;
}

.ex-icon-btn {
  display: inline-flex;
  flex: none;
  align-items: center;
  justify-content: center;
  width: 40px;
  height: 40px;
  padding: 0;
  border: 0;
  border-radius: 6px;
  background: transparent;
  color: var(--shell-ink-3);
  cursor: pointer;
  transition: var(--ex-t);
}

.ex-icon-btn svg {
  flex: none;
}

.ex-icon-btn:hover:not(:disabled) {
  background: var(--shell-hover);
  color: var(--shell-ink);
}

.ex-icon-btn:active:not(:disabled) {
  background: var(--shell-pressed);
}

.ex-icon-btn:disabled {
  opacity: 0.42;
  cursor: default;
}

.ex-crumbs {
  display: flex;
  flex-wrap: nowrap;
  align-items: center;
  gap: 0 4px;
  margin: -8px 0 -8px -8px;
  min-width: 0;
  color: var(--shell-ink-3);
  font-size: 12.5px;
}

.ex-crumb {
  display: inline-flex;
  /* Ancestors give up width before the current page does, so a long path
     stays on one line and every part that doesn't fit ends in an ellipsis. */
  flex: 0 20 auto;
  align-items: center;
  min-height: 40px;
  min-width: 64px;
  max-width: 170px;
  padding: 0 8px;
  border: 0;
  border-radius: 6px;
  background: transparent;
  color: var(--shell-ink-2);
  font: 500 12.5px/1.3 var(--shell-font);
  cursor: pointer;
  transition: var(--ex-t);
}

.ex-crumb:focus-visible {
  outline-offset: -2px;
}

/* The button is a flex box, so an ellipsis has to live on the text item
   itself; on the button it clips the anonymous flex item mid-glyph. */
.ex-crumb-label {
  min-width: 0;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.ex-crumb:hover {
  background: var(--shell-hover);
  color: var(--shell-ink);
}

.ex-crumb:active {
  background: var(--shell-pressed);
}

.ex-crumb-sep {
  flex: none;
  color: var(--shell-ink-3);
  opacity: 0.62;
}

.ex-crumb-gap {
  flex: none;
  padding: 0 2px;
  color: var(--shell-ink-3);
}

.ex-crumb-current {
  flex: 0 1 auto;
  min-width: 0;
  max-width: 100%;
  padding: 0 4px;
  overflow: hidden;
  color: var(--shell-ink);
  font-weight: 600;
  text-overflow: ellipsis;
  white-space: nowrap;
}

/* ---- current node -------------------------------------------------------- */

.ex-current {
  position: relative;
  display: flex;
  flex-direction: column;
  padding: 13px 10px 13px 14px;
  border: 1px solid var(--shell-border);
  border-radius: 8px;
  background: color-mix(in srgb, var(--shell-ink) 3.5%, var(--shell-surface));
  box-shadow:
    inset 2px 0 0 var(--blue),
    0 1px 2px color-mix(in srgb, var(--shell-ink) 4%, transparent);
}

.ex-current-top {
  display: flex;
  align-items: center;
  justify-content: space-between;
  min-height: 26px;
  /* Pull the 40px more button into the label row; the shallower bottom
     overhang keeps its hit area clear of the title's first line. */
  margin: -7px -6px -4px 0;
}

.ex-current-label {
  color: color-mix(in srgb, var(--shell-ink-2) 80%, var(--shell-ink-3));
  font-size: 11.5px;
  font-weight: 500;
  letter-spacing: 0.02em;
  line-height: 1.5;
}

.ex-current-more {
  width: 40px;
  height: 40px;
}

.ex-current-title-row {
  display: flex;
  align-items: flex-start;
  gap: 8px;
  margin-top: 4px;
  padding-right: 0;
}

.ex-current-title-row .ex-state-icon {
  margin-top: 1px;
}

.ex-current-title {
  margin: 0;
  min-width: 0;
  color: var(--shell-ink);
  font-size: 14px;
  font-weight: 600;
  line-height: 1.5;
  overflow-wrap: anywhere;
  text-wrap: pretty;
  display: -webkit-box;
  -webkit-box-orient: vertical;
  -webkit-line-clamp: 3;
  overflow: hidden;
}

.ex-current-meta {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 5px 8px;
  margin-top: 8px;
  padding-left: 28px;
}

.ex-chip {
  display: inline-flex;
  align-items: center;
  min-height: 20px;
  padding: 0 6px;
  border: 1px solid transparent;
  border-radius: 4px;
  font-size: 11.5px;
  font-weight: 500;
  line-height: 1;
  letter-spacing: 0.01em;
  white-space: nowrap;
}

.ex-chip.is-open {
  background: color-mix(in srgb, var(--shell-ink) 5%, transparent);
  color: var(--shell-ink-2);
}

.ex-chip.is-progress {
  background: color-mix(in srgb, var(--blue) 9%, transparent);
  color: color-mix(in srgb, var(--blue) 86%, var(--shell-ink));
}

.ex-chip.is-resolved {
  background: color-mix(in srgb, var(--green) 10%, transparent);
  color: color-mix(in srgb, var(--green) 84%, var(--shell-ink));
}

.ex-current-q {
  flex: 1 1 100%;
  min-width: 0;
  color: var(--shell-ink-2);
  font-size: 12.5px;
  line-height: 1.5;
  overflow-wrap: anywhere;
}

.ex-state-icon {
  flex: none;
  margin-top: 2px;
  color: var(--shell-ink-3);
}

.ex-state-icon.is-progress {
  color: var(--blue);
}

.ex-state-icon.is-resolved {
  color: var(--green);
}

/* ---- origin -------------------------------------------------------------- */

.ex-origin {
  display: flex;
  flex-direction: column;
  gap: 6px;
  min-width: 0;
  padding: 0 2px;
}

.ex-origin-row {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 3px;
  min-height: 24px;
  color: var(--shell-ink-3);
  font-size: 12.5px;
  line-height: 1.45;
}

.ex-origin-icon {
  flex: none;
  margin-right: 1px;
  color: var(--shell-ink-3);
}

.ex-origin-from {
  flex: none;
  color: var(--shell-ink-3);
}

.ex-origin-link {
  display: inline-flex;
  align-items: center;
  min-height: 40px;
  max-width: 100%;
  margin: -8px 0;
  padding: 0 4px;
  border: 0;
  border-radius: 5px;
  background: transparent;
  color: var(--blue);
  font: 500 12.5px/1.35 var(--shell-font);
  text-align: left;
  overflow-wrap: anywhere;
  cursor: pointer;
  transition: var(--ex-t);
}

.ex-origin-link:hover {
  background: color-mix(in srgb, var(--blue) 7%, transparent);
  text-decoration: underline;
  text-underline-offset: 3px;
}

.ex-origin-link:active {
  background: color-mix(in srgb, var(--blue) 12%, transparent);
}

.ex-origin-static {
  color: var(--shell-ink-2);
  font-size: 12.5px;
  font-weight: 500;
  overflow-wrap: anywhere;
}

.ex-origin-quote {
  padding-left: 11px;
  border-left: 2px solid var(--shell-border-strong);
}

.ex-origin-quote blockquote {
  margin: 0;
  color: var(--shell-ink-2);
  font-family: var(--serif);
  font-size: 13px;
  line-height: 1.65;
  overflow-wrap: anywhere;
  display: -webkit-box;
  -webkit-box-orient: vertical;
  -webkit-line-clamp: 4;
  overflow: hidden;
}

.ex-origin-jump {
  display: inline-flex;
  align-items: center;
  gap: 5px;
  min-height: 40px;
  margin: 1px 0 -8px -8px;
  padding: 0 8px;
  border: 0;
  border-radius: 6px;
  background: transparent;
  color: var(--blue);
  font: 500 12.5px/1.2 var(--shell-font);
  cursor: pointer;
  transition: var(--ex-t);
}

.ex-origin-jump svg {
  flex: none;
}

.ex-origin-jump:hover {
  background: color-mix(in srgb, var(--blue) 8%, transparent);
}

.ex-origin-jump:active {
  background: color-mix(in srgb, var(--blue) 13%, transparent);
}

/* ---- section + children -------------------------------------------------- */

.ex-section-head {
  display: flex;
  align-items: baseline;
  gap: 6px;
  margin-bottom: -6px;
  padding-top: 3px;
}

.ex-section-head h3 {
  margin: 0;
  color: color-mix(in srgb, var(--shell-ink-2) 78%, var(--shell-ink-3));
  font-size: 12px;
  font-weight: 600;
  letter-spacing: 0.02em;
}

.ex-section-count {
  color: color-mix(in srgb, var(--shell-ink-2) 70%, var(--shell-ink-3));
  font-family: var(--mono);
  font-size: 11.5px;
  font-variant-numeric: tabular-nums;
}

.ex-children {
  display: flex;
  flex-direction: column;
  gap: 1px;
  margin: 0;
  padding: 0;
  list-style: none;
}

.ex-child {
  display: flex;
  align-items: stretch;
  min-height: 50px;
  border-radius: 7px;
  transition: var(--ex-t);
}

.ex-child:hover {
  background: var(--shell-hover);
}

.ex-child-main {
  display: flex;
  flex: 1 1 auto;
  align-items: flex-start;
  gap: 9px;
  min-width: 0;
  min-height: 50px;
  padding: 9px 2px 9px 15px;
  border: 0;
  border-radius: 7px 0 0 7px;
  background: transparent;
  color: var(--shell-ink);
  font: inherit;
  text-align: left;
  cursor: pointer;
  transition: var(--ex-t);
}

.ex-child-main:active {
  background: var(--shell-pressed);
}

.ex-child-main:focus-visible {
  outline-offset: -2px;
}

.ex-child .ex-state-icon {
  margin-top: 0;
}

.ex-child-text {
  display: flex;
  flex: 1 1 auto;
  flex-direction: column;
  gap: 2px;
  min-width: 0;
}

.ex-child-title {
  color: var(--shell-ink);
  font-size: 13.5px;
  font-weight: 500;
  line-height: 1.45;
  overflow-wrap: anywhere;
  display: -webkit-box;
  -webkit-box-orient: vertical;
  -webkit-line-clamp: 2;
  overflow: hidden;
}

.ex-child-meta {
  color: color-mix(in srgb, var(--shell-ink-2) 70%, var(--shell-ink-3));
  font-size: 12px;
  line-height: 1.45;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
  font-variant-numeric: tabular-nums;
}

.ex-more {
  display: inline-flex;
  flex: none;
  align-items: center;
  justify-content: center;
  width: 40px;
  min-height: 40px;
  padding: 0;
  border: 0;
  border-radius: 6px;
  background: transparent;
  color: var(--shell-ink-3);
  cursor: pointer;
  opacity: 0.5;
  transition: var(--ex-t);
}

.ex-more svg {
  flex: none;
}

.ex-child .ex-more {
  align-self: center;
  margin-right: 5px;
}

.ex-child:hover .ex-more,
.ex-child:focus-within .ex-more,
.ex-frow:hover .ex-more,
.ex-frow:focus-within .ex-more {
  opacity: 1;
}

.ex-more:hover {
  background: var(--shell-hover);
  color: var(--shell-ink);
  opacity: 1;
}

.ex-more:active {
  background: var(--shell-pressed);
  opacity: 1;
}

.ex-empty {
  display: flex;
  flex-direction: column;
  align-items: flex-start;
  gap: 5px;
  padding: 16px 4px 6px;
}

.ex-empty-title {
  margin: 0;
  color: var(--shell-ink-2);
  font-size: 13.5px;
  font-weight: 500;
}

.ex-empty-hint {
  margin: 0;
  color: var(--shell-ink-3);
  font-size: 12.5px;
  line-height: 1.6;
}

.ex-empty .ex-btn {
  margin-top: 6px;
}

/* ---- loading / error ----------------------------------------------------- */

.ex-skeleton {
  display: flex;
  flex-direction: column;
  gap: 14px;
  padding-top: 6px;
}

.ex-skel-row {
  display: flex;
  align-items: flex-start;
  gap: 10px;
  min-height: 44px;
}

.ex-skel-icon {
  flex: none;
  width: 18px;
  height: 18px;
  margin-top: 2px;
  border-radius: 50%;
  background: color-mix(in srgb, var(--shell-ink) 8%, transparent);
  animation: ex-pulse 1.3s ease-in-out infinite;
}

.ex-skel-lines {
  display: flex;
  flex: 1 1 auto;
  flex-direction: column;
  gap: 7px;
}

.ex-skel-line {
  height: 12px;
  border-radius: 4px;
  background: color-mix(in srgb, var(--shell-ink) 8%, transparent);
  animation: ex-pulse 1.3s ease-in-out infinite;
}

.ex-skel-line.is-short {
  width: 34%;
  height: 10px;
  opacity: 0.7;
}

@keyframes ex-pulse {
  0%,
  100% {
    opacity: 0.55;
  }
  50% {
    opacity: 1;
  }
}

.ex-state {
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 10px;
  padding: 34px 12px 18px;
  color: var(--shell-ink-2);
  text-align: center;
}

.ex-state > svg {
  color: var(--shell-ink-3);
}

.ex-state-text {
  margin: 0;
  max-width: 280px;
  color: var(--shell-ink-2);
  font-size: 13.5px;
  line-height: 1.6;
}

.ex-stale {
  display: flex;
  align-items: center;
  gap: 4px;
  padding: 2px 2px 2px 10px;
  border: 1px solid color-mix(in srgb, var(--red) 24%, var(--shell-border));
  border-radius: 8px;
  background: color-mix(in srgb, var(--red) 6%, var(--shell-surface));
  color: var(--shell-ink-2);
  font-size: 12.5px;
  line-height: 1.5;
}

.ex-stale > svg {
  flex: none;
  color: var(--red);
}

.ex-stale > span {
  flex: 1 1 auto;
  min-width: 0;
  padding: 6px 0;
  overflow-wrap: anywhere;
}

.ex-link-btn {
  flex: none;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  min-height: 40px;
  padding: 0 8px;
  border: 0;
  border-radius: 6px;
  background: transparent;
  color: var(--blue);
  font: 500 12.5px/1.2 var(--shell-font);
  cursor: pointer;
  transition: var(--ex-t);
}

.ex-link-btn:hover:not(:disabled) {
  background: color-mix(in srgb, var(--blue) 8%, transparent);
}

.ex-link-btn:active:not(:disabled) {
  background: color-mix(in srgb, var(--blue) 14%, transparent);
}

.ex-link-btn:disabled {
  opacity: 0.5;
  cursor: default;
}

/* ---- buttons ------------------------------------------------------------- */

.ex-btn {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  gap: 6px;
  min-height: 40px;
  padding: 0 13px;
  border: 1px solid var(--shell-border-strong);
  border-radius: 7px;
  background: var(--shell-surface);
  color: var(--shell-ink);
  font: 500 13px/1.2 var(--shell-font);
  white-space: nowrap;
  cursor: pointer;
  transition: var(--ex-t);
}

.ex-btn svg {
  flex: none;
}

.ex-btn:hover:not(:disabled) {
  background: var(--shell-hover);
}

.ex-btn:active:not(:disabled) {
  background: var(--shell-pressed);
}

.ex-btn:disabled {
  opacity: 0.46;
  cursor: default;
}

.ex-btn.is-primary {
  border-color: var(--shell-ink);
  background: var(--shell-ink);
  color: var(--shell-surface);
}

.ex-btn.is-primary:hover:not(:disabled) {
  border-color: color-mix(in srgb, var(--shell-ink) 86%, #000);
  background: color-mix(in srgb, var(--shell-ink) 86%, #000);
}

.ex-btn.is-primary:active:not(:disabled) {
  background: color-mix(in srgb, var(--shell-ink) 78%, #000);
}

.ex-btn.is-danger {
  border-color: color-mix(in srgb, var(--red) 30%, var(--shell-border));
  background: color-mix(in srgb, var(--red) 7%, var(--shell-surface));
  color: color-mix(in srgb, var(--red) 86%, var(--shell-ink));
}

.ex-btn.is-danger:hover:not(:disabled) {
  border-color: color-mix(in srgb, var(--red) 42%, var(--shell-border));
  background: color-mix(in srgb, var(--red) 12%, var(--shell-surface));
}

.ex-btn.is-danger:active:not(:disabled) {
  background: color-mix(in srgb, var(--red) 16%, var(--shell-surface));
}

.ex-btn.is-ghost {
  border-color: transparent;
  background: transparent;
  color: var(--shell-ink-2);
}

.ex-btn.is-ghost:hover:not(:disabled) {
  background: var(--shell-hover);
  color: var(--shell-ink);
}

/* ---- jobs ---------------------------------------------------------------- */

.ex-jobs {
  display: flex;
  flex-direction: column;
  gap: 8px;
}

.ex-job {
  display: flex;
  flex-direction: column;
  gap: 6px;
  padding: 9px 6px 10px 12px;
  border: 1px solid var(--shell-border);
  border-radius: 8px;
  background: var(--shell-surface);
  box-shadow: 0 1px 2px color-mix(in srgb, #000 4%, transparent);
}

.ex-job.is-done {
  border-color: color-mix(in srgb, var(--green) 26%, var(--shell-border));
}

.ex-job.is-error {
  border-color: color-mix(in srgb, var(--red) 28%, var(--shell-border));
}

.ex-job-head {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 6px;
  min-height: 28px;
}

.ex-job-title {
  display: inline-flex;
  align-items: center;
  gap: 6px;
  min-width: 0;
  color: var(--shell-ink);
  font-size: 13px;
  font-weight: 600;
  line-height: 1.4;
}

.ex-job-title svg {
  flex: none;
  color: var(--blue);
}

.ex-job.is-done .ex-job-title svg {
  color: var(--green);
}

.ex-job.is-error .ex-job-title svg {
  color: var(--red);
}

.ex-job-title > span {
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.ex-job-open,
.ex-job-stop,
.ex-job-retry {
  display: inline-flex;
  flex: none;
  align-items: center;
  justify-content: center;
  gap: 4px;
  min-height: 40px;
  padding: 0 9px;
  border: 0;
  border-radius: 6px;
  background: transparent;
  color: var(--blue);
  font: 500 12.5px/1.2 var(--shell-font);
  white-space: nowrap;
  cursor: pointer;
  transition: var(--ex-t);
}

.ex-job-open:hover,
.ex-job-stop:hover:not(:disabled),
.ex-job-retry:hover:not(:disabled) {
  background: color-mix(in srgb, var(--blue) 8%, transparent);
}

.ex-job-open:active,
.ex-job-stop:active:not(:disabled) {
  background: color-mix(in srgb, var(--blue) 14%, transparent);
}

.ex-job-stop {
  color: var(--shell-ink-2);
}

.ex-job-stop:hover:not(:disabled) {
  background: var(--shell-hover);
  color: var(--shell-ink);
}

.ex-job-stop:active:not(:disabled) {
  background: var(--shell-pressed);
}

.ex-job-retry {
  color: var(--red);
}

.ex-job-retry:hover:not(:disabled) {
  background: color-mix(in srgb, var(--red) 8%, transparent);
}

.ex-job-retry:active:not(:disabled) {
  background: color-mix(in srgb, var(--red) 14%, transparent);
}

.ex-job-stop:disabled,
.ex-job-retry:disabled {
  opacity: 0.5;
  cursor: default;
}

.ex-job-meta {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  justify-content: space-between;
  gap: 2px 8px;
  margin: 0 6px 0 0;
  color: var(--shell-ink-2);
  font-size: 12.5px;
  line-height: 1.5;
}

.ex-job-meta.is-done {
  color: var(--shell-ink-2);
}

.ex-job-meta.is-error {
  color: var(--shell-ink-2);
  justify-content: space-between;
}

.ex-job-meta.is-error > span {
  flex: 1 1 140px;
  min-width: 0;
  color: color-mix(in srgb, var(--red) 84%, var(--shell-ink));
  overflow-wrap: anywhere;
}

.ex-job-bar {
  height: 3px;
  margin-right: 6px;
  overflow: hidden;
  border-radius: 2px;
  background: color-mix(in srgb, var(--shell-ink) 9%, transparent);
}

.ex-job-bar > span {
  display: block;
  height: 100%;
  border-radius: 2px;
  background: var(--blue);
  transition: width 0.25s var(--shell-ease);
}

.ex-spin {
  animation: ex-spin 0.9s linear infinite;
}

@keyframes ex-spin {
  to {
    transform: rotate(360deg);
  }
}

/* ---- full tree toolbar --------------------------------------------------- */

.ex-full-head {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 8px;
  min-height: 40px;
}

.ex-back {
  display: inline-flex;
  align-items: center;
  gap: 4px;
  min-height: 40px;
  margin: -6px 0 -6px -8px;
  padding: 0 10px 0 6px;
  border: 0;
  border-radius: 6px;
  background: transparent;
  color: var(--shell-ink-2);
  font: 500 13px/1.2 var(--shell-font);
  cursor: pointer;
  transition: var(--ex-t);
}

.ex-back svg {
  flex: none;
}

.ex-back:hover {
  background: var(--shell-hover);
  color: var(--shell-ink);
}

.ex-back:active {
  background: var(--shell-pressed);
}

.ex-full-heading {
  display: flex;
  align-items: baseline;
  gap: 7px;
  min-width: 0;
}

.ex-full-head-count {
  color: var(--shell-ink-3);
  font-family: var(--mono);
  font-size: 11.5px;
  font-variant-numeric: tabular-nums;
  white-space: nowrap;
}

.ex-full-toolbar {
  position: sticky;
  top: 0;
  z-index: 4;
  display: flex;
  flex-direction: column;
  gap: 6px;
  padding: 0 16px 10px;
  border-bottom: 1px solid var(--shell-border-light);
  background: var(--shell-surface);
}

.ex-search {
  position: relative;
  display: flex;
  align-items: center;
}

.ex-search-icon {
  position: absolute;
  left: 11px;
  color: var(--shell-ink-3);
  pointer-events: none;
}

.ex-search-input {
  box-sizing: border-box;
  width: 100%;
  height: 40px;
  padding: 0 40px 0 34px;
  border: 1px solid var(--shell-border);
  border-radius: 7px;
  background: var(--shell-surface);
  color: var(--shell-ink);
  font: 400 13px/1.4 var(--shell-font);
  -webkit-appearance: none;
  appearance: none;
  transition: var(--ex-t);
}

.ex-search-input::placeholder {
  color: var(--shell-ink-3);
  opacity: 1;
}

.ex-search-input::-webkit-search-cancel-button {
  display: none;
}

.ex-search-input:hover {
  border-color: var(--shell-border-strong);
}

.ex-search-input:focus,
.ex-search-input:focus-visible {
  outline: none;
  border-color: color-mix(in srgb, var(--blue) 55%, var(--shell-border));
  box-shadow: 0 0 0 3px color-mix(in srgb, var(--blue) 12%, transparent);
}

.ex-search-clear {
  position: absolute;
  right: 0;
  width: 40px;
  min-height: 40px;
  height: 40px;
}

.ex-full-tools {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 8px;
  min-height: 40px;
  margin-top: -2px;
}

.ex-filter-btn {
  display: inline-flex;
  align-items: center;
  gap: 5px;
  min-height: 40px;
  margin-left: -8px;
  padding: 0 9px;
  border: 1px solid transparent;
  border-radius: 6px;
  background: transparent;
  color: var(--shell-ink-2);
  font: 500 12.5px/1.2 var(--shell-font);
  cursor: pointer;
  transition: var(--ex-t);
}

.ex-filter-btn svg {
  flex: none;
}

.ex-filter-btn:hover {
  background: var(--shell-hover);
  color: var(--shell-ink);
}

.ex-filter-btn:active {
  background: var(--shell-pressed);
}

.ex-filter-btn.is-active {
  border-color: var(--shell-border-strong);
  background: var(--shell-selected);
  color: var(--shell-ink);
}

.ex-filter-btn.is-active:hover {
  background: var(--shell-pressed);
}

.ex-full-stat {
  color: var(--shell-ink-3);
  font-size: 12px;
  font-variant-numeric: tabular-nums;
  white-space: nowrap;
}

.ex-full-list {
  display: flex;
  flex-direction: column;
  /* No row gap: the trunk lines of the guide gutter must run unbroken. */
  gap: 0;
  margin: 0 -8px;
  padding: 0;
  list-style: none;
}

.ex-frow {
  --ex-guide-line: color-mix(in srgb, var(--shell-ink-3) 36%, transparent);
  --ex-guide-path: color-mix(in srgb, var(--blue) 68%, transparent);
  display: flex;
  align-items: stretch;
  min-height: 48px;
  border-radius: 7px;
  transition: var(--ex-t);
}

.ex-frow:hover {
  background: var(--shell-hover);
}

.ex-frow.is-current {
  background: var(--shell-selected);
  box-shadow: inset 2px 0 0 var(--blue);
}

.ex-frow.is-current:hover {
  background: var(--shell-selected);
}

/* Tree guide gutter: one 18px column per ancestor level (TREE_STEP). */
.ex-guides {
  display: flex;
  flex: none;
  align-self: stretch;
  pointer-events: none;
}

.ex-guide {
  position: relative;
  flex: none;
  align-self: stretch;
  width: var(--ex-tree-step, 18px);
  color: var(--ex-guide-line);
}

.ex-guide.is-path {
  color: var(--ex-guide-path);
}

.ex-guide.is-line::before {
  content: '';
  position: absolute;
  top: 0;
  bottom: 0;
  left: 8px;
  width: 1px;
  background: currentColor;
}

/* Elbow: stem from the row above turning right into this node. The stub
   reaches the leading glyph of the row: the chevron toggle on parents, the
   status glyph (which sits 40px further in) on leaves. */
.ex-guide.is-elbow::before {
  content: '';
  position: absolute;
  top: 0;
  bottom: 50%;
  left: 8px;
  right: -10px;
  border-left: 1px solid currentColor;
  border-bottom: 1px solid currentColor;
}

.ex-frow.is-leaf .ex-guide.is-elbow::before {
  right: -40px;
}

/* A following sibling keeps the stem running below the elbow. On the path it
   stays highlighted only while the path continues into the node's subtree;
   the current node and side branches end their colour at the elbow. */
.ex-guide.is-elbow.is-tail::after {
  content: '';
  position: absolute;
  top: 50%;
  bottom: 0;
  left: 8px;
  width: 1px;
  background: currentColor;
}

.ex-guide.is-elbow.is-tail.is-path:not(.is-pathtail)::after {
  background: var(--ex-guide-line);
}

.ex-chev {
  display: inline-flex;
  flex: none;
  align-items: center;
  justify-content: center;
  width: 40px;
  min-height: 48px;
  padding: 0;
  border: 0;
  border-radius: 7px;
  background: transparent;
  color: var(--shell-ink-3);
  cursor: pointer;
  transition: var(--ex-t);
}

.ex-chev svg {
  flex: none;
}

button.ex-chev {
  align-self: center;
  height: 40px;
  min-height: 40px;
  margin: 4px 0;
}

button.ex-chev:hover {
  background: var(--shell-hover);
  color: var(--shell-ink);
}

button.ex-chev:active {
  background: var(--shell-pressed);
}

.ex-chev-leaf {
  box-sizing: border-box;
  /* Line the status glyph up with the inline glyph of rows that own a
     chevron (40px toggle column + 2px title padding), so depth reads as a
     single indentation ladder across parents and leaves. */
  width: 62px;
  padding: 0 0 0 42px;
  justify-content: flex-start;
  cursor: default;
}

.ex-chev-leaf .ex-state-icon {
  margin-top: 0;
}

.ex-frow-main {
  display: flex;
  flex: 1 1 auto;
  align-items: center;
  min-width: 0;
  min-height: 48px;
  padding: 6px 2px;
  border: 0;
  border-radius: 0 7px 7px 0;
  background: transparent;
  color: var(--shell-ink);
  font: inherit;
  text-align: left;
  cursor: pointer;
  transition: var(--ex-t);
}

.ex-frow-main:disabled {
  cursor: default;
  opacity: 1;
}

.ex-frow-text {
  display: flex;
  flex: 1 1 auto;
  flex-direction: column;
  gap: 2px;
  min-width: 0;
}

.ex-frow-title {
  display: flex;
  align-items: flex-start;
  gap: 6px;
  min-width: 0;
  color: var(--shell-ink);
  font-size: 13.5px;
  font-weight: 500;
  line-height: 1.45;
}

.ex-frow-title > span {
  min-width: 0;
  overflow-wrap: anywhere;
  display: -webkit-box;
  -webkit-box-orient: vertical;
  -webkit-line-clamp: 2;
  overflow: hidden;
}

.ex-frow-state {
  margin-top: 2px;
}

.ex-frow-meta {
  color: var(--shell-ink-3);
  font-size: 12px;
  line-height: 1.45;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
  font-variant-numeric: tabular-nums;
}

.ex-frow-more {
  align-self: center;
  width: 40px;
  height: 40px;
  min-height: 40px;
  margin: 4px 2px 4px 0;
}

.ex-frow-more-spacer {
  flex: none;
  width: 42px;
}

.ex-results {
  display: flex;
  flex-direction: column;
  gap: 2px;
  margin: 0 -8px;
  padding: 0;
  list-style: none;
}

.ex-results-status {
  display: flex;
  align-items: center;
  gap: 8px;
  padding: 14px 10px;
  color: var(--shell-ink-2);
  font-size: 13px;
  line-height: 1.6;
}

.ex-results-status.is-error {
  color: color-mix(in srgb, var(--red) 86%, var(--shell-ink));
}

.ex-result {
  display: flex;
}

.ex-result-main {
  display: flex;
  flex: 1 1 auto;
  flex-direction: column;
  gap: 2px;
  width: 100%;
  min-height: 50px;
  padding: 8px 10px;
  border: 1px solid transparent;
  border-radius: 7px;
  background: transparent;
  color: var(--shell-ink);
  font: inherit;
  text-align: left;
  cursor: pointer;
  transition: var(--ex-t);
}

.ex-result-main:hover:not(:disabled) {
  background: var(--shell-hover);
}

.ex-result-main:active:not(:disabled) {
  background: var(--shell-pressed);
}

.ex-result-main:disabled {
  cursor: default;
  border-color: var(--shell-border);
  background: var(--shell-selected);
}

.ex-result-title {
  color: var(--shell-ink);
  font-size: 13.5px;
  font-weight: 500;
  line-height: 1.45;
  overflow-wrap: anywhere;
}

.ex-result-snippet {
  color: var(--shell-ink-2);
  font-size: 12.5px;
  line-height: 1.55;
  overflow-wrap: anywhere;
  display: -webkit-box;
  -webkit-box-orient: vertical;
  -webkit-line-clamp: 2;
  overflow: hidden;
}

.ex-result-meta {
  color: var(--shell-ink-3);
  font-size: 12px;
  line-height: 1.45;
  font-variant-numeric: tabular-nums;
}

/* ---- notice --------------------------------------------------------------- */

.ex-notice {
  position: sticky;
  bottom: 78px;
  z-index: 6;
  display: flex;
  align-items: center;
  gap: 2px;
  margin: 0 10px 8px;
  padding: 3px 2px 3px 12px;
  border: 1px solid var(--shell-border-strong);
  border-radius: 8px;
  background: var(--shell-surface);
  box-shadow: 0 1px 2px color-mix(in srgb, #000 5%, transparent),
    0 8px 22px color-mix(in srgb, #000 14%, transparent);
  color: var(--shell-ink);
  font-size: 12.5px;
  line-height: 1.45;
}

.ex-notice.is-error {
  border-color: color-mix(in srgb, var(--red) 36%, var(--shell-border));
}

.ex-notice-text {
  flex: 1 1 auto;
  min-width: 0;
  padding: 7px 0;
  overflow-wrap: anywhere;
}

.ex-notice-action {
  display: inline-flex;
  flex: none;
  align-items: center;
  gap: 4px;
  min-height: 40px;
  padding: 0 9px;
  border: 0;
  border-radius: 6px;
  background: transparent;
  color: var(--blue);
  font: 600 12.5px/1.2 var(--shell-font);
  cursor: pointer;
  transition: var(--ex-t);
}

.ex-notice-action:hover:not(:disabled) {
  background: color-mix(in srgb, var(--blue) 8%, transparent);
}

.ex-notice-action:active:not(:disabled) {
  background: color-mix(in srgb, var(--blue) 14%, transparent);
}

.ex-notice-action:disabled {
  opacity: 0.6;
  cursor: default;
}

.ex-notice-close {
  width: 40px;
  height: 40px;
  min-height: 40px;
}

/* ---- dock + sheet --------------------------------------------------------- */

.ex-dock {
  position: sticky;
  bottom: 0;
  z-index: 5;
  flex: none;
  margin-top: auto;
  padding: 10px 16px 12px;
  border-top: 1px solid var(--shell-border);
  background: var(--shell-surface);
}

.ex-add-btn {
  display: flex;
  align-items: center;
  justify-content: center;
  gap: 7px;
  width: 100%;
  min-height: 42px;
  padding: 0 16px;
  border: 1px solid var(--shell-ink);
  border-radius: 7px;
  background: var(--shell-ink);
  color: var(--shell-surface);
  font: 500 13.5px/1.2 var(--shell-font);
  cursor: pointer;
  transition: var(--ex-t);
}

.ex-add-btn svg {
  flex: none;
}

.ex-add-btn:hover:not(:disabled) {
  border-color: color-mix(in srgb, var(--shell-ink) 86%, #000);
  background: color-mix(in srgb, var(--shell-ink) 86%, #000);
}

.ex-add-btn:active:not(:disabled) {
  border-color: color-mix(in srgb, var(--shell-ink) 78%, #000);
  background: color-mix(in srgb, var(--shell-ink) 78%, #000);
  transform: translateY(0.5px);
}

.ex-add-btn:disabled {
  opacity: 0.46;
  cursor: default;
}

.ex-sheet {
  display: flex;
  flex-direction: column;
  gap: 8px;
  max-height: min(64vh, 520px);
  margin: -2px -2px 0;
  padding: 2px 2px 2px;
  overflow-y: auto;
  overscroll-behavior: contain;
}

.ex-sheet-head {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 6px;
  min-height: 32px;
}

.ex-sheet-heading {
  display: flex;
  align-items: baseline;
  gap: 5px;
  min-width: 0;
  color: var(--shell-ink-2);
  font-size: 12.5px;
}

.ex-sheet-eyebrow {
  flex: none;
  color: var(--shell-ink-3);
  font-size: 12px;
}

.ex-sheet-parent {
  min-width: 0;
  overflow: hidden;
  color: var(--shell-ink);
  font-size: 13.5px;
  font-weight: 600;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.ex-modes {
  display: grid;
  grid-template-columns: 1fr 1fr;
  gap: 2px;
  padding: 2px;
  border: 1px solid var(--shell-border);
  border-radius: 7px;
  background: color-mix(in srgb, var(--shell-ink) 4%, transparent);
}

.ex-mode {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  gap: 6px;
  min-height: 40px;
  padding: 0 8px;
  border: 1px solid transparent;
  border-radius: 5px;
  background: transparent;
  color: var(--shell-ink-2);
  font: 500 13px/1.2 var(--shell-font);
  cursor: pointer;
  transition: var(--ex-t);
}

.ex-mode svg {
  flex: none;
}

.ex-mode:hover:not(:disabled) {
  color: var(--shell-ink);
}

.ex-mode.is-active {
  border-color: var(--shell-border);
  background: var(--shell-surface);
  color: var(--shell-ink);
  box-shadow: 0 1px 2px color-mix(in srgb, #000 8%, transparent);
}

.ex-mode:disabled {
  opacity: 0.6;
  cursor: default;
}

.ex-mode-hint {
  margin: -2px 0 0;
  color: var(--shell-ink-3);
  font-size: 12px;
  line-height: 1.5;
}

.ex-sheet-quote {
  padding: 6px 6px 8px 11px;
  border-left: 2px solid var(--shell-border-strong);
  border-radius: 0 7px 7px 0;
  background: color-mix(in srgb, var(--shell-ink) 3%, transparent);
}

.ex-sheet-quote-head {
  display: flex;
  align-items: center;
  gap: 5px;
  min-height: 28px;
  color: var(--shell-ink-3);
  font-size: 12px;
  font-weight: 500;
}

.ex-sheet-quote-head > svg {
  flex: none;
  color: var(--shell-ink-3);
}

.ex-sheet-quote-actions {
  display: inline-flex;
  align-items: center;
  gap: 0;
  margin-left: auto;
}

.ex-sheet-quote-actions .ex-icon-btn {
  width: 40px;
  height: 40px;
  min-height: 40px;
  margin: -6px -4px -6px 0;
}

.ex-sheet-quote blockquote {
  margin: 2px 6px 0 0;
  color: var(--shell-ink-2);
  font-family: var(--serif);
  font-size: 13.5px;
  line-height: 1.65;
  overflow-wrap: anywhere;
  display: -webkit-box;
  -webkit-box-orient: vertical;
  -webkit-line-clamp: 4;
  overflow: hidden;
}

.ex-field {
  display: flex;
  flex-direction: column;
  gap: 5px;
  min-width: 0;
}

.ex-field-label {
  color: var(--shell-ink-2);
  font-size: 12.5px;
  font-weight: 500;
}

.ex-field textarea,
.ex-input {
  box-sizing: border-box;
  width: 100%;
  min-height: 40px;
  padding: 8px 10px;
  border: 1px solid var(--shell-border-strong);
  border-radius: 7px;
  background: var(--shell-surface);
  color: var(--shell-ink);
  font: 400 13px/1.55 var(--shell-font);
  transition: var(--ex-t);
}

.ex-field textarea {
  min-height: 64px;
  max-height: 140px;
  resize: none;
  overflow-y: auto;
}

.ex-field textarea::placeholder,
.ex-input::placeholder {
  color: var(--shell-ink-3);
  opacity: 0.9;
}

.ex-field textarea:hover:not(:disabled),
.ex-input:hover:not(:disabled) {
  border-color: color-mix(in srgb, var(--shell-ink) 26%, transparent);
}

.ex-field textarea:focus,
.ex-input:focus,
.ex-field textarea:focus-visible,
.ex-input:focus-visible {
  outline: none;
  border-color: color-mix(in srgb, var(--blue) 55%, var(--shell-border));
  box-shadow: 0 0 0 3px color-mix(in srgb, var(--blue) 12%, transparent);
}

.ex-field textarea:disabled,
.ex-input:disabled {
  opacity: 0.6;
  cursor: default;
}

.ex-field-foot {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 8px;
  color: var(--shell-ink-3);
  font-size: 11.5px;
  line-height: 1.45;
}

.ex-counter {
  font-family: var(--mono);
  font-variant-numeric: tabular-nums;
  white-space: nowrap;
}

.ex-counter.is-over {
  color: var(--red);
  font-weight: 600;
}

.ex-sheet-warn,
.ex-error {
  margin: 0;
  color: color-mix(in srgb, var(--red) 86%, var(--shell-ink));
  font-size: 12px;
  line-height: 1.5;
  overflow-wrap: anywhere;
}

.ex-dup {
  display: flex;
  flex-direction: column;
  gap: 4px;
  padding: 8px 10px;
  border: 1px solid color-mix(in srgb, var(--gold) 32%, var(--shell-border));
  border-radius: 8px;
  background: color-mix(in srgb, var(--gold) 7%, transparent);
}

.ex-dup p {
  margin: 0;
  color: var(--shell-ink);
  font-size: 12.5px;
  line-height: 1.55;
  overflow-wrap: anywhere;
}

.ex-dup p b {
  font-weight: 600;
}

.ex-dup-actions {
  display: flex;
  flex-wrap: wrap;
  gap: 6px;
}

.ex-dup-actions .ex-btn {
  min-height: 40px;
  padding: 0 11px;
  font-size: 12.5px;
  background: var(--shell-surface);
}

.ex-dup-actions .ex-btn.is-ghost {
  background: transparent;
}

.ex-dup-actions .ex-btn.is-ghost:hover:not(:disabled) {
  background: var(--shell-hover);
}

.ex-submit {
  display: flex;
  align-items: center;
  justify-content: center;
  gap: 7px;
  width: 100%;
  min-height: 42px;
  padding: 0 16px;
  border: 1px solid var(--shell-ink);
  border-radius: 7px;
  background: var(--shell-ink);
  color: var(--shell-surface);
  font: 500 13.5px/1.2 var(--shell-font);
  cursor: pointer;
  transition: var(--ex-t);
}

.ex-submit svg {
  flex: none;
}

.ex-submit:hover:not(:disabled) {
  border-color: color-mix(in srgb, var(--shell-ink) 86%, #000);
  background: color-mix(in srgb, var(--shell-ink) 86%, #000);
}

.ex-submit:active:not(:disabled) {
  background: color-mix(in srgb, var(--shell-ink) 78%, #000);
  transform: translateY(0.5px);
}

.ex-submit:disabled {
  border-color: var(--shell-border);
  background: color-mix(in srgb, var(--shell-ink) 6%, transparent);
  color: var(--shell-ink-3);
  cursor: default;
}

.ex-submit-hint {
  margin: -2px 0 0;
  color: var(--shell-ink-3);
  font-size: 11.5px;
  line-height: 1.45;
  text-align: center;
}

/* ---- teleported popovers / dialogs --------------------------------------- */

.ex-menu {
  position: fixed;
  z-index: 1200;
  display: flex;
  flex-direction: column;
  box-sizing: border-box;
  width: 232px;
  max-height: min(72vh, 480px);
  padding: 5px;
  overflow-y: auto;
  border: 1px solid var(--shell-border-strong);
  border-radius: 8px;
  background: var(--shell-surface);
  box-shadow: 0 10px 28px color-mix(in srgb, #000 14%, transparent);
  color: var(--shell-ink);
  font-family: var(--shell-font);
  font-size: 13px;
  transform-origin: top right;
  animation: ex-pop 0.16s var(--shell-ease);
}

.ex-menu-head {
  padding: 7px 9px 6px;
  overflow: hidden;
  color: var(--shell-ink-3);
  font-size: 11.5px;
  line-height: 1.4;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.ex-menu-item {
  display: flex;
  align-items: center;
  gap: 9px;
  width: 100%;
  min-height: 40px;
  padding: 0 9px;
  border: 0;
  border-radius: 6px;
  background: transparent;
  color: var(--shell-ink);
  font: 400 13px/1.3 var(--shell-font);
  text-align: left;
  cursor: pointer;
  transition: var(--ex-t);
}

.ex-menu-item svg {
  flex: none;
  color: var(--shell-ink-2);
}

.ex-menu-item:hover:not(:disabled) {
  background: var(--shell-hover);
}

.ex-menu-item:active:not(:disabled) {
  background: var(--shell-pressed);
}

.ex-menu-item:focus-visible {
  outline: 2px solid var(--blue);
  outline-offset: -2px;
}

.ex-menu-item:disabled {
  opacity: 0.42;
  cursor: default;
}

.ex-menu-item.is-danger,
.ex-menu-item.is-danger svg {
  color: var(--red);
}

.ex-menu-item.is-danger:hover:not(:disabled) {
  background: color-mix(in srgb, var(--red) 8%, transparent);
}

.ex-menu-item.is-danger:active:not(:disabled) {
  background: color-mix(in srgb, var(--red) 13%, transparent);
}

.ex-menu-sep {
  height: 1px;
  margin: 4px 6px;
  background: var(--shell-border);
}

.ex-backdrop {
  position: fixed;
  inset: 0;
  z-index: 1300;
  display: flex;
  align-items: center;
  justify-content: center;
  padding: 16px;
  background: color-mix(in srgb, #000 36%, transparent);
  animation: ex-fade 0.14s ease-out;
}

.ex-modal {
  display: flex;
  flex-direction: column;
  gap: 10px;
  box-sizing: border-box;
  width: min(400px, 100%);
  max-height: min(82vh, 640px);
  padding: 16px 18px 18px;
  overflow-y: auto;
  border: 1px solid var(--shell-border-strong);
  border-radius: 8px;
  background: var(--shell-surface);
  box-shadow: 0 18px 48px color-mix(in srgb, #000 22%, transparent);
  color: var(--shell-ink);
  font-family: var(--shell-font);
  font-size: 13.5px;
  line-height: 1.5;
  animation: ex-rise 0.18s var(--shell-ease);
}

.ex-modal:focus {
  outline: none;
}

.ex-modal-title {
  margin: 0;
  color: var(--shell-ink);
  font-size: 15px;
  font-weight: 600;
  line-height: 1.4;
  overflow-wrap: anywhere;
}

.ex-modal-sub {
  margin: -3px 0 0;
  color: var(--shell-ink-2);
  font-size: 12.5px;
  line-height: 1.55;
  overflow-wrap: anywhere;
}

.ex-move-list {
  display: flex;
  flex-direction: column;
  gap: 3px;
  max-height: min(44vh, 320px);
  margin: 0 -6px;
  padding: 2px;
  overflow-y: auto;
}

.ex-radio {
  display: flex;
  align-items: flex-start;
  gap: 9px;
  min-height: 42px;
  padding: 8px 9px;
  border: 1px solid transparent;
  border-radius: 6px;
  cursor: pointer;
  transition: var(--ex-t);
}

.ex-radio:hover {
  background: var(--shell-hover);
}

.ex-radio:active {
  background: var(--shell-pressed);
}

.ex-radio.is-selected {
  border-color: var(--shell-border-strong);
  background: color-mix(in srgb, var(--shell-ink) 5%, transparent);
}

.ex-radio.is-selected:hover {
  background: color-mix(in srgb, var(--shell-ink) 8%, transparent);
}

.ex-radio.is-danger.is-selected {
  border-color: color-mix(in srgb, var(--red) 34%, transparent);
  background: color-mix(in srgb, var(--red) 6%, transparent);
}

.ex-radio.is-danger.is-selected:hover {
  background: color-mix(in srgb, var(--red) 9%, transparent);
}

.ex-radio:has(input[type='radio']:focus-visible) {
  outline: 2px solid var(--blue);
  outline-offset: -2px;
}

.ex-radio input[type='radio'] {
  flex: none;
  width: 16px;
  height: 16px;
  margin: 2px 0 0;
  accent-color: var(--blue);
}

.ex-radio input[type='radio']:focus-visible {
  outline: none;
}

.ex-radio.is-danger input[type='radio'] {
  accent-color: var(--red);
}

.ex-radio-text {
  display: flex;
  flex: 1 1 auto;
  flex-direction: column;
  gap: 1px;
  min-width: 0;
}

.ex-radio-text b {
  color: var(--shell-ink);
  font-size: 13px;
  font-weight: 600;
  line-height: 1.45;
  overflow-wrap: anywhere;
}

.ex-radio-text small {
  color: var(--shell-ink-3);
  font-size: 12px;
  line-height: 1.5;
  overflow-wrap: anywhere;
}

.ex-move-empty {
  margin: 0;
  padding: 10px;
  color: var(--shell-ink-3);
  font-size: 12.5px;
}

.ex-modal-note {
  display: flex;
  align-items: flex-start;
  gap: 7px;
  margin: 0;
  padding: 8px 10px;
  border-radius: 6px;
  background: color-mix(in srgb, var(--shell-ink) 4%, transparent);
  color: var(--shell-ink-2);
  font-size: 12px;
  line-height: 1.55;
  overflow-wrap: anywhere;
}

.ex-modal-note svg {
  flex: none;
  margin-top: 2px;
  color: var(--shell-ink-3);
}

.ex-modal-actions {
  display: flex;
  justify-content: flex-end;
  gap: 8px;
  margin-top: 4px;
}

@keyframes ex-fade {
  from {
    opacity: 0;
  }
  to {
    opacity: 1;
  }
}

@keyframes ex-pop {
  from {
    opacity: 0;
    transform: translateY(4px) scale(0.985);
  }
  to {
    opacity: 1;
    transform: none;
  }
}

@keyframes ex-rise {
  from {
    opacity: 0;
    transform: translateY(8px) scale(0.985);
  }
  to {
    opacity: 1;
    transform: none;
  }
}

@media (max-width: 360px) {
  .ex-content {
    padding-left: 12px;
    padding-right: 12px;
  }
  .ex-top {
    padding-left: 12px;
    padding-right: 12px;
  }
  .ex-dock {
    padding-left: 12px;
    padding-right: 12px;
  }
}

@media (prefers-reduced-motion: reduce) {
  .expand-panel *,
  .ex-menu,
  .ex-menu *,
  .ex-backdrop,
  .ex-backdrop *,
  .ex-modal,
  .ex-modal * {
    animation: none !important;
    transition: none !important;
  }
}
</style>
