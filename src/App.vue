<script setup lang="ts">
import type { Component } from 'vue'
import { computed, nextTick, onBeforeUnmount, onMounted, ref, watch } from 'vue'
import type { UnlistenFn } from '@tauri-apps/api/event'
import { LogicalPosition } from '@tauri-apps/api/dpi'
import { getCurrentWindow } from '@tauri-apps/api/window'
import {
  Activity,
  Bookmark,
  CalendarRange,
  ChevronRight,
  Clapperboard,
  Cloud,
  CloudOff,
  Command as CommandIcon,
  Database,
  FolderOpen,
  GitBranch,
  GraduationCap,
  Landmark,
  ListVideo,
  Minus,
  Minimize2,
  MoonStar,
  MoreHorizontal,
  Network,
  NotebookText,
  PanelLeftClose,
  PanelLeftOpen,
  PanelRightClose,
  PanelRightOpen,
  Package,
  Puzzle,
  Search,
  Send,
  Settings,
  Square,
  StickyNote,
  Tags,
  X,
} from 'lucide-vue-next'
import { useRoute, useRouter } from 'vue-router'

import CommandPalette from './components/CommandPalette.vue'
import BrandMark from './components/BrandMark.vue'
import ConfirmDialog from './components/ConfirmDialog.vue'
import LibrarySidebar from './components/LibrarySidebar.vue'
import PluginConsent from './components/PluginConsent.vue'
import ProductionSidebar from './components/production/ProductionSidebar.vue'
import SyncStatusPopover from './components/SyncStatusPopover.vue'
import CommonPagesPaneView from './views/CommonPagesPaneView.vue'
import PackPaneView from './views/PackPaneView.vue'
import GitPaneView from './views/GitPaneView.vue'
import GroupFerryPaneView from './views/GroupFerryPaneView.vue'
import ResourceWorkbenchView from './views/ResourceWorkbenchView.vue'
import VibeFatherView from './views/VibeFatherView.vue'
import WatchPaneView from './views/WatchPaneView.vue'
import WeekPaneView from './views/WeekPaneView.vue'
import * as api from './lib/api'
import { pluginCanOpenWorkbench } from './lib/pluginWorkbench'
import { isVibeFatherModuleNote } from './lib/vibefather'
import {
  chooseVault,
  library,
  loadLibrary,
  noteById,
  setIndexStatus,
  reindexLibrary,
  refreshNotes,
} from './stores/library'
import { loadStudio } from './stores/studio'
import { initProductionUpdates, loadProduction } from './stores/production'
import { resolvedMode, setThemeMode } from './stores/appearance'
import { denyPendingNoteConsent } from './stores/pluginConsent'
import { loadPlugins, plugins } from './stores/plugins'

const route = useRoute()
const router = useRouter()
const appWindow = getCurrentWindow()

const SIDEBAR_MIN = 240
const SIDEBAR_MAX = 520
const LAST_NOTE_KEY = 'yebian.shell.last-note-id'
const viewportWidth = ref(window.innerWidth)

type NavItem = {
  id: string
  label: string
  to: string
  icon: Component
  key?: string
  pluginId?: string
}

const NAV_ITEMS: NavItem[] = [
  { id: 'note', label: '笔记', to: '/note', icon: NotebookText, key: 'Ctrl 1' },
  { id: 'graph', label: '图谱', to: '/graph', icon: Network, key: 'Ctrl 2' },
  { id: 'tags', label: '标签', to: '/tags', icon: Tags, key: 'Ctrl 3' },
  { id: 'sources', label: '史料', to: '/sources', icon: Landmark, key: 'Ctrl 4' },
  { id: 'studio', label: '制作', to: '/studio', icon: Clapperboard, key: 'Ctrl 5' },
  { id: 'plugins', label: '插件', to: '/plugins', icon: Puzzle, key: 'Ctrl 6' },
  { id: 'metrics', label: '资源', to: '/metrics', icon: Activity, key: 'Ctrl 7', pluginId: 'resourcepane.workbench' },
  { id: 'common', label: '常用', to: '/common', icon: Bookmark, key: 'Ctrl 8', pluginId: 'commonpages.workbench' },
  { id: 'pack', label: '打包', to: '/pack', icon: Package, key: 'Ctrl 9', pluginId: 'packrunner.workbench' },
  { id: 'watch', label: '待看', to: '/watch', icon: ListVideo, pluginId: 'biliwatch.workbench' },
  { id: 'gitpane', label: 'GitPane', to: '/gitpane', icon: GitBranch, pluginId: 'gitpane.workbench' },
  { id: 'weekpane', label: 'WeekPane', to: '/weekpane', icon: CalendarRange, pluginId: 'weekpane.workbench' },
  { id: 'groupferry', label: '群渡', to: '/groupferry', icon: Send, pluginId: 'groupferry.pane' },
  { id: 'vibefather', label: 'VibeFather 学习', to: '/vibefather', icon: GraduationCap },
]

// LibrarySidebar owns `yebian.sidebar.collapsed` for folder collapse state.
// The shell panel uses its own keys so the two states never overwrite each other.
const legacyFolderCollapse = window.localStorage.getItem('yebian.sidebar.collapsed')
if (legacyFolderCollapse === '0' || legacyFolderCollapse === '1') {
  window.localStorage.setItem('yebian.sidebar.collapsed', '[]')
}

function storedNumber(key: string, fallback: number, min: number, max: number): number {
  const value = Number(window.localStorage.getItem(key))
  return Number.isFinite(value) && value >= min && value <= max ? value : fallback
}

function sidebarMaxWidth(): number {
  if (viewportWidth.value <= 760) return 300
  // Keep the document above the same 352px floor Codex uses for its main
  // surface, then let the tree take the rest up to the 520px ceiling.
  return Math.min(
    SIDEBAR_MAX,
    Math.max(SIDEBAR_MIN, viewportWidth.value - 52 - 352 - 24),
  )
}

const sidebarPreferredWidth = ref(storedNumber(
  'yebian.shell.sidebar.width',
  274,
  SIDEBAR_MIN,
  SIDEBAR_MAX,
))
const sidebarWidth = computed(() => Math.min(sidebarPreferredWidth.value, sidebarMaxWidth()))
const sidebarCollapsed = ref(window.localStorage.getItem('yebian.shell.sidebar.collapsed') === '1')
const sidebarResizing = ref(false)
const sidebarAnimating = ref(false)
// The production workbench ships its own fixed navigation column; it must not
// inherit the library tree's draggable width, which is tuned for file rows and
// squeezes the workbench content column at 1440.
const STUDIO_SIDEBAR_WIDTH = 232
const bodyStyle = computed(() => ({
  '--shell-sidebar-width': `${isStudio.value ? STUDIO_SIDEBAR_WIDTH : sidebarWidth.value}px`,
}))
const isNarrow = computed(() => viewportWidth.value <= 760)

let sidebarStartX = 0
let sidebarStartWidth = 0
let sidebarAnimTarget: boolean | null = null
let sidebarAnimTimer: number | undefined
let sidebarAnimToken = 0
let resizeTimer: number | undefined
let unlistenVault: UnlistenFn | undefined
let unlistenIndex: UnlistenFn | undefined
let unlistenOpenNote: UnlistenFn | undefined
let unlistenWindowResize: UnlistenFn | undefined
let focusBeforeResize: HTMLElement | null = null
let syncStatusTimer: number | undefined

const syncFailure = ref('')
const menuOpen = ref(false)
const menuRoot = ref<HTMLElement | null>(null)
const accountMenuOpen = ref(false)
const accountMenuRoot = ref<HTMLElement | null>(null)
const syncMenuOpen = ref(false)
const commandOpen = ref(false)
const windowMaximized = ref(false)
const railOpen = ref(false)
const lastNoteId = ref(window.localStorage.getItem(LAST_NOTE_KEY) ?? '')

const currentId = computed(() =>
  route.name === 'note' ? String(route.params.id ?? '') : '',
)
const currentNote = computed(() => noteById(currentId.value))
const isNote = computed(() => route.name === 'note')
const isGraph = computed(() => route.name === 'graph')
const isCommon = computed(() => route.name === 'common')
const isStudio = computed(() => route.name === 'studio')
const isRun = computed(() => route.name === 'studio-run')
const isSettings = computed(() => route.name === 'settings')
const isPlugins = computed(() => route.name === 'plugins')
const isGitPane = computed(() => route.name === 'gitpane')
const isWeekPane = computed(() => route.name === 'weekpane')
const isGroupFerry = computed(() => route.name === 'groupferry')
const isMetrics = computed(() => route.name === 'metrics')
const isPack = computed(() => route.name === 'pack')
const isWatch = computed(() => route.name === 'watch')
const isVibeFather = computed(() => route.name === 'vibefather')
const mainLibraryNotes = computed(() => library.notes.filter((note) => !isVibeFatherModuleNote(note)))
const defaultLibraryNote = computed(() => mainLibraryNotes.value[0] ?? library.notes[0])

function pluginOf(pluginId: string) {
  return plugins.items.find((plugin) => plugin.id === pluginId) ?? null
}

function navItemAvailable(item: NavItem): boolean {
  if (!item.pluginId) return true
  return pluginCanOpenWorkbench(pluginOf(item.pluginId))
}

// Plugin availability resolves asynchronously. Keep every static entry ahead
// of plugin-dependent entries so late plugin buttons only append below them
// and never push a settled button down on first paint.
const visibleNavItems = computed(() => {
  const items = NAV_ITEMS.filter(navItemAvailable)
  return [
    ...items.filter((item) => !item.pluginId),
    ...items.filter((item) => item.pluginId),
  ]
})
// Re-creating the GitPane iframe is the only thing that still produced a
// visible flash on re-entry. Mount it on first visit, then only hide it: the
// plugin does no background polling and stops its clock while hidden.
const gitpaneMounted = ref(isGitPane.value)
watch(isGitPane, (on) => {
  if (on) gitpaneMounted.value = true
})
const weekpaneMounted = ref(isWeekPane.value)
watch(isWeekPane, (on) => {
  if (on) weekpaneMounted.value = true
})
const groupFerryMounted = ref(isGroupFerry.value)
watch(isGroupFerry, (on) => {
  if (on) groupFerryMounted.value = true
})
const commonpagesMounted = ref(isCommon.value)
watch(isCommon, (on) => {
  if (on) commonpagesMounted.value = true
})
const metricsMounted = ref(isMetrics.value)
watch(isMetrics, (on) => {
  if (on) metricsMounted.value = true
})
const packMounted = ref(isPack.value)
watch(isPack, (on) => {
  if (on) packMounted.value = true
})
const watchMounted = ref(isWatch.value)
watch(isWatch, (on) => {
  if (on) watchMounted.value = true
})
const hasSidebar = computed(() => isNote.value || isStudio.value)
// The library tree is expensive to mount: the virtual window patches over a
// thousand nodes in its first frame and then scrolls to the active note. Keep
// it alive once visited so returning from a plugin route is a visibility
// change, not a rebuild.
const librarySidebarMounted = ref(isNote.value)
watch(isNote, (on) => {
  if (on) librarySidebarMounted.value = true
})
const sidebarMounted = computed(() => librarySidebarMounted.value || isStudio.value)
const activeNav = computed(() => {
  if (isNote.value) return 'note'
  if (isCommon.value) return 'common'
  if (isPack.value) return 'pack'
  if (isWatch.value) return 'watch'
  if (isGraph.value) return 'graph'
  if (route.name === 'tags') return 'tags'
  if (route.name === 'sources' || route.name === 'source' || route.name === 'source-queue') return 'sources'
  if (isStudio.value || isRun.value) return 'studio'
  if (isGitPane.value) return 'gitpane'
  if (isWeekPane.value) return 'weekpane'
  if (isGroupFerry.value) return 'groupferry'
  if (isVibeFather.value) return 'vibefather'
  if (isPlugins.value) return 'plugins'
  if (route.name === 'metrics') return 'metrics'
  return ''
})
const crumb = computed(() =>
  isVibeFather.value
    ? 'VibeFather 学习'
    : isGitPane.value
    ? 'GitPane'
    : isWeekPane.value
      ? 'WeekPane'
    : isGroupFerry.value
      ? '群渡'
    : isCommon.value
      ? '常用'
    : isPack.value
      ? '打包'
    : isWatch.value
      ? '待看'
    : route.name === 'settings'
    ? '设置'
    : isPlugins.value
      ? '插件'
      : route.name === 'metrics'
        ? '资源与插件影响'
      : isStudio.value
        ? '制作台'
        : isRun.value
          ? '制作台 / 运行'
          : route.name === 'tags'
            ? '标签台'
            : isGraph.value
              ? '全库力场'
              : route.name === 'sources' || route.name === 'source' || route.name === 'source-queue'
                ? '史料库'
                : currentNote.value?.title ?? '笔记',
)
const noteLink = computed(() => {
  const preferred = currentId.value || lastNoteId.value
  if (preferred && library.notes.some((note) => note.id === preferred)) {
    return `/note/${preferred}`
  }
  return defaultLibraryNote.value ? `/note/${defaultLibraryNote.value.id}` : '/note'
})
const brandLabel = computed(() => (
  hasSidebar.value
    ? sidebarCollapsed.value ? '展开侧栏' : '收起侧栏'
    : '回到笔记'
))
const brandTitle = computed(() => (
  hasSidebar.value
    ? `${brandLabel.value} (Ctrl+B)`
    : brandLabel.value
))
const crumbParts = computed<Array<{ label: string; path?: string }>>(() => {
  if (isNote.value) {
    if (!currentNote.value) return [{ label: '笔记库', path: '' }, { label: '笔记' }]
    const segments = currentNote.value.relPath.replace(/\.md$/i, '').split('/').filter(Boolean)
    const title = segments.pop() ?? currentNote.value.title
    return [
      { label: '笔记库', path: '' },
      ...segments.map((segment, index) => ({
        label: segment,
        path: segments.slice(0, index + 1).join('/'),
      })),
      { label: title },
    ]
  }
  return [{ label: crumb.value }]
})
const vaultName = computed(() => {
  const clean = (library.vault ?? '').replace(/[\\/]+$/, '')
  return clean.split(/[\\/]/).filter(Boolean).pop() ?? '笔记库'
})
const vaultInitial = computed(() => vaultName.value.slice(0, 1) || '库')

watch(currentId, (id) => {
  if (!id) return
  lastNoteId.value = id
  try {
    window.localStorage.setItem(LAST_NOTE_KEY, id)
  } catch {
    /* Session memory still works when storage is unavailable. */
  }
})

watch(
  () => library.notes,
  (notes) => {
    if (route.name !== 'note' || !notes.length) return
    if (notes.some((note) => note.id === currentId.value)) return
    if (noteLink.value !== '/note') void router.replace(noteLink.value)
  },
)

watch(
  () => (route.name === 'note' ? String(route.params.id ?? '') : null),
  (id) => {
    if (id !== '') return
    void nextTick(() => {
      if (route.name !== 'note' || route.params.id) return
      if (noteLink.value !== '/note') void router.replace(noteLink.value)
    })
  },
  { immediate: true },
)

watch(
  () => route.name,
  (name) => {
    menuOpen.value = false
    accountMenuOpen.value = false
    syncMenuOpen.value = false
    commandOpen.value = false
    if (name === 'studio') {
      void drainPending()
      void loadStudio()
    }
  },
)

async function syncWindowState(): Promise<void> {
  try {
    windowMaximized.value = await appWindow.isMaximized()
  } catch {
    windowMaximized.value = false
  }
}

async function minimizeWindow(): Promise<void> {
  try {
    await appWindow.minimize()
  } catch (error) {
    console.warn('minimize window:', api.errorText(error))
  }
}

async function toggleWindowMaximize(): Promise<void> {
  try {
    await appWindow.toggleMaximize()
    await syncWindowState()
  } catch (error) {
    console.warn('maximize window:', api.errorText(error))
  }
}

async function closeWindow(): Promise<void> {
  try {
    await appWindow.close()
  } catch (error) {
    console.warn('close window:', api.errorText(error))
  }
}

function isTitlebarControl(target: EventTarget | null): boolean {
  return target instanceof Element && Boolean(target.closest(
    'button, input, textarea, select, a, [role="menu"], .shell-window-controls, .shell-menu-wrap',
  ))
}

let titlebarPointerId = -1
let titlebarPointerTarget: Element | null = null
let titlebarStartScreenX = 0
let titlebarStartScreenY = 0
let titlebarStartWindowX = 0
let titlebarStartWindowY = 0
let titlebarMoved = false
let titlebarFrame = 0
let titlebarNextX = 0
let titlebarNextY = 0
let titlebarSuppressClickUntil = 0
let titlebarRestoring = false
let titlebarLatestScreenX = 0
let titlebarLatestScreenY = 0
let titlebarStartReady = false
let titlebarOriginRequest = 0

function releaseTitlebarPointer(): void {
  if (titlebarPointerTarget && titlebarPointerId >= 0) {
    try {
      titlebarPointerTarget.releasePointerCapture(titlebarPointerId)
    } catch {
      /* Capture may already be gone after a native window move. */
    }
  }
  window.removeEventListener('pointermove', onTitlebarPointerMove)
  window.removeEventListener('pointerup', endTitlebarDrag)
  window.removeEventListener('pointercancel', endTitlebarDrag)
  if (titlebarFrame) cancelAnimationFrame(titlebarFrame)
  titlebarFrame = 0
  titlebarPointerId = -1
  titlebarPointerTarget = null
  titlebarStartReady = false
  titlebarOriginRequest += 1
  document.body.classList.remove('is-moving-window')
}

function applyTitlebarPosition(): void {
  titlebarFrame = 0
  void appWindow.setPosition(new LogicalPosition(titlebarNextX, titlebarNextY))
    .catch((error) => console.warn('move window:', api.errorText(error)))
}

async function resolveTitlebarOrigin(pointerId: number): Promise<void> {
  const request = ++titlebarOriginRequest
  let originX = window.screenX
  let originY = window.screenY
  try {
    const [position, scale] = await Promise.all([
      appWindow.outerPosition(),
      appWindow.scaleFactor(),
    ])
    if (request !== titlebarOriginRequest || pointerId !== titlebarPointerId) return
    originX = position.x / scale
    originY = position.y / scale
  } catch (error) {
    if (request !== titlebarOriginRequest || pointerId !== titlebarPointerId) return
    console.warn('read window position:', api.errorText(error))
  }
  titlebarStartWindowX = originX
  titlebarStartWindowY = originY
  titlebarStartReady = true
  if (!titlebarMoved) return
  if (windowMaximized.value) {
    void restoreMaximizedWindowForDrag()
    return
  }
  titlebarNextX = titlebarStartWindowX + (titlebarLatestScreenX - titlebarStartScreenX)
  titlebarNextY = titlebarStartWindowY + (titlebarLatestScreenY - titlebarStartScreenY)
  if (!titlebarFrame) titlebarFrame = requestAnimationFrame(applyTitlebarPosition)
}

async function restoreMaximizedWindowForDrag(): Promise<void> {
  if (titlebarRestoring) return
  titlebarRestoring = true
  const maximizedWidth = Math.max(1, window.outerWidth || window.innerWidth)
  // Keep the grab point at the same relative x across the restore, the way
  // Explorer and native app title bars behave.
  const grabRatio = Math.min(
    1,
    Math.max(0, (titlebarStartScreenX - titlebarStartWindowX) / maximizedWidth),
  )
  const grabOffsetY = Math.max(0, titlebarStartScreenY - titlebarStartWindowY)
  try {
    await appWindow.unmaximize()
    await syncWindowState()
    // WebView2 reports the restored window box one or two frames after the
    // native unmaximize call. Rebasing before that produces a visible jump.
    await new Promise<void>((resolve) => {
      requestAnimationFrame(() => requestAnimationFrame(() => resolve()))
    })
    const restoredWidth = Math.max(1, window.outerWidth || window.innerWidth)
    const nextX = titlebarLatestScreenX - grabRatio * restoredWidth
    const nextY = titlebarLatestScreenY - grabOffsetY
    titlebarStartScreenX = titlebarLatestScreenX
    titlebarStartScreenY = titlebarLatestScreenY
    titlebarStartWindowX = nextX
    titlebarStartWindowY = nextY
    titlebarNextX = nextX
    titlebarNextY = nextY
    await appWindow.setPosition(new LogicalPosition(nextX, nextY))
  } catch (error) {
    console.warn('restore window for drag:', api.errorText(error))
  } finally {
    titlebarRestoring = false
  }
}

function onTitlebarPointerMove(event: PointerEvent): void {
  if (event.pointerId !== titlebarPointerId) return
  titlebarLatestScreenX = event.screenX
  titlebarLatestScreenY = event.screenY
  if (titlebarRestoring) return
  const dx = event.screenX - titlebarStartScreenX
  const dy = event.screenY - titlebarStartScreenY
  if (!titlebarMoved) {
    if (Math.hypot(dx, dy) < 4) return
    titlebarMoved = true
    document.body.classList.add('is-moving-window')
    if (!titlebarStartReady) {
      void resolveTitlebarOrigin(event.pointerId)
      return
    }
    if (windowMaximized.value) {
      void restoreMaximizedWindowForDrag()
      return
    }
  }
  if (!titlebarStartReady) return
  titlebarNextX = titlebarStartWindowX + dx
  titlebarNextY = titlebarStartWindowY + dy
  if (!titlebarFrame) titlebarFrame = requestAnimationFrame(applyTitlebarPosition)
}

function beginTitlebarDrag(event: PointerEvent): void {
  if (event.button !== 0 || isTitlebarControl(event.target)) return
  releaseTitlebarPointer()
  titlebarPointerId = event.pointerId
  titlebarPointerTarget = event.currentTarget instanceof Element ? event.currentTarget : null
  titlebarStartScreenX = event.screenX
  titlebarStartScreenY = event.screenY
  titlebarMoved = false
  titlebarRestoring = false
  titlebarLatestScreenX = event.screenX
  titlebarLatestScreenY = event.screenY
  titlebarStartReady = false
  try {
    titlebarPointerTarget?.setPointerCapture(event.pointerId)
  } catch {
    /* Pointer capture is an enhancement; window listeners still receive moves. */
  }
  window.addEventListener('pointermove', onTitlebarPointerMove)
  window.addEventListener('pointerup', endTitlebarDrag)
  window.addEventListener('pointercancel', endTitlebarDrag)
}

function endTitlebarDrag(event: PointerEvent): void {
  if (event.pointerId !== titlebarPointerId) return
  if (titlebarMoved) {
    titlebarSuppressClickUntil = performance.now() + 300
    if (titlebarFrame) {
      cancelAnimationFrame(titlebarFrame)
      applyTitlebarPosition()
    }
  }
  releaseTitlebarPointer()
}

function onTitlebarDoubleClick(event: MouseEvent): void {
  if (isTitlebarControl(event.target) || performance.now() < titlebarSuppressClickUntil) return
  void toggleWindowMaximize()
}

function openCommandPalette(): void {
  menuOpen.value = false
  accountMenuOpen.value = false
  syncMenuOpen.value = false
  commandOpen.value = true
}

function closeCommandPalette(): void {
  commandOpen.value = false
}

function toggleThemeMode(): void {
  accountMenuOpen.value = false
  syncMenuOpen.value = false
  setThemeMode(resolvedMode.value === 'dark' ? 'light' : 'dark')
}

function openPaletteNote(id: string): void {
  commandOpen.value = false
  void router.push(`/note/${id}`)
}

async function runShellCommand(id: string): Promise<void> {
  commandOpen.value = false
  if (id === 'new-note') {
    await newNote()
  } else if (id === 'new-folder') {
    await newFolder()
  } else if (id === 'switch-vault') {
    await pickVault()
  } else if (id === 'reindex') {
    await doReindex()
  } else if (id === 'open-settings') {
    await go('/settings')
  } else if (id === 'open-common') {
    await go('/common')
  } else if (id === 'open-watch') {
    await go('/watch')
  } else if (id === 'open-whiteboard') {
    await openWhiteboard()
  } else if (id === 'toggle-theme') {
    toggleThemeMode()
  } else if (id === 'toggle-sidebar') {
    toggleSidebar()
  } else if (id === 'toggle-rail') {
    toggleRightRail()
  }
}

function onKeydown(event: KeyboardEvent): void {
  if (event.defaultPrevented) return
  const mod = event.metaKey || event.ctrlKey
  if (!mod) {
    if (event.key === 'Escape' && commandOpen.value) {
      commandOpen.value = false
      return
    }
    if (event.key === 'Escape' && accountMenuOpen.value) {
      accountMenuOpen.value = false
      return
    }
    if (event.key === 'Escape' && syncMenuOpen.value) {
      syncMenuOpen.value = false
      return
    }
    if (event.key === 'Escape' && menuOpen.value) {
      menuOpen.value = false
      return
    }
    if (event.key === 'Escape' && railOpen.value) {
      window.dispatchEvent(new Event('yb-toggle-rail'))
    }
    return
  }
  const key = event.key.toLowerCase()
  if (key === 'k') {
    event.preventDefault()
    if (commandOpen.value) commandOpen.value = false
    else openCommandPalette()
    return
  }
  if (key === 'n' && event.shiftKey && !event.altKey) {
    event.preventDefault()
    void newFolder()
    return
  }
  if (key === 'n' && !event.shiftKey && !event.altKey) {
    event.preventDefault()
    void newNote()
    return
  }
  if (key === 'b' && !event.shiftKey) {
    if (event.altKey) {
      event.preventDefault()
      void openWhiteboard()
      return
    }
    event.preventDefault()
    toggleSidebar()
    return
  }
  if (key === 'r' && event.altKey) {
    event.preventDefault()
    toggleRightRail()
    return
  }
  if (key === ',') {
    event.preventDefault()
    commandOpen.value = false
    void router.push('/settings')
    return
  }
  const number = Number(event.key)
  if (number >= 1 && number <= NAV_ITEMS.length) {
    const item = NAV_ITEMS[number - 1]
    if (!item || !navItemAvailable(item)) return
    event.preventDefault()
    void go(item.id === 'note' ? noteLink.value : item.to)
  }
}

// WebView2 has a known IME composition-window bug after a host resize
// (MicrosoftEdge/WebView2Feedback#5675). Blurring the focused field while the
// window resizes resets the composition window; focus is restored afterwards.
function onResize(): void {
  const width = window.innerWidth
  const height = window.innerHeight
  // Windows reports a tiny client area while minimized. Do not let that
  // transient frame clamp a manually widened sidebar to the narrow ceiling.
  if (width < 320 && height < 240) return
  viewportWidth.value = width
  const active = document.activeElement as HTMLElement | null
  if (!active) return
  if (active.tagName !== 'INPUT' && active.tagName !== 'TEXTAREA') return
  focusBeforeResize = active
  active.blur()
  window.clearTimeout(resizeTimer)
  resizeTimer = window.setTimeout(() => {
    if (focusBeforeResize && document.contains(focusBeforeResize)) {
      focusBeforeResize.focus({ preventScroll: true })
    }
    focusBeforeResize = null
  }, 160)
}

function persistSidebar(): void {
  window.localStorage.setItem('yebian.shell.sidebar.width', String(sidebarPreferredWidth.value))
  window.localStorage.setItem('yebian.shell.sidebar.collapsed', sidebarCollapsed.value ? '1' : '0')
}

function applySidebarWidth(value: number): void {
  sidebarPreferredWidth.value = Math.max(SIDEBAR_MIN, Math.min(sidebarMaxWidth(), Math.round(value)))
}

function stopSidebarMotion(): void {
  sidebarAnimToken += 1
  sidebarAnimTarget = null
  window.clearTimeout(sidebarAnimTimer)
  sidebarAnimTimer = undefined
  sidebarAnimating.value = false
}

function setSidebarCollapsed(collapsed: boolean, animate: boolean): void {
  if (!animate) {
    stopSidebarMotion()
    if (sidebarCollapsed.value !== collapsed) sidebarCollapsed.value = collapsed
    persistSidebar()
    return
  }
  if (sidebarCollapsed.value === collapsed && sidebarAnimTarget === null) return
  sidebarAnimTarget = collapsed
  if (!sidebarAnimating.value) {
    sidebarAnimating.value = true
    const token = ++sidebarAnimToken
    void nextTick(() => {
      if (token !== sidebarAnimToken || sidebarAnimTarget === null) return
      // Commit the transition property before the track changes so the first
      // toggled frame animates instead of snapping.
      void document.documentElement.offsetWidth
      sidebarCollapsed.value = sidebarAnimTarget
      persistSidebar()
    })
  } else {
    sidebarCollapsed.value = collapsed
    persistSidebar()
  }
  window.clearTimeout(sidebarAnimTimer)
  sidebarAnimTimer = window.setTimeout(() => {
    sidebarAnimating.value = false
    sidebarAnimTarget = null
    sidebarAnimTimer = undefined
  }, 280)
}

function toggleSidebar(): void {
  if (!hasSidebar.value) return
  setSidebarCollapsed(!(sidebarAnimTarget ?? sidebarCollapsed.value), true)
}

function onBrandClick(): void {
  if (hasSidebar.value) {
    toggleSidebar()
    return
  }
  void go(noteLink.value)
}

function resetSidebarWidth(): void {
  stopSidebarMotion()
  applySidebarWidth(274)
  persistSidebar()
}

function startSidebarResize(event: PointerEvent): void {
  event.preventDefault()
  if (sidebarCollapsed.value || !hasSidebar.value) return
  stopSidebarMotion()
  sidebarResizing.value = true
  sidebarStartX = event.clientX
  sidebarStartWidth = sidebarWidth.value
  document.body.classList.add('is-resizing-panel')
  window.addEventListener('pointermove', onSidebarMove)
  window.addEventListener('pointerup', onSidebarUp, { once: true })
  window.addEventListener('pointercancel', onSidebarUp, { once: true })
}

function onSidebarMove(event: PointerEvent): void {
  if (!sidebarResizing.value) return
  applySidebarWidth(sidebarStartWidth + event.clientX - sidebarStartX)
}

function onSidebarUp(): void {
  if (!sidebarResizing.value) return
  sidebarResizing.value = false
  document.body.classList.remove('is-resizing-panel')
  window.removeEventListener('pointermove', onSidebarMove)
  window.removeEventListener('pointercancel', onSidebarUp)
  persistSidebar()
}

function nudgeSidebar(event: KeyboardEvent, direction: number): void {
  if (sidebarCollapsed.value) return
  stopSidebarMotion()
  const step = event.shiftKey ? 32 : 8
  applySidebarWidth(sidebarWidth.value + direction * step)
  persistSidebar()
}

async function go(to: string): Promise<void> {
  menuOpen.value = false
  accountMenuOpen.value = false
  syncMenuOpen.value = false
  commandOpen.value = false
  await router.push(to)
}

async function newNote(): Promise<void> {
  menuOpen.value = false
  accountMenuOpen.value = false
  syncMenuOpen.value = false
  commandOpen.value = false
  if (!isNote.value) {
    await router.push(noteLink.value)
    await nextTick()
  }
  if (sidebarCollapsed.value) {
    setSidebarCollapsed(false, false)
  }
  window.setTimeout(() => window.dispatchEvent(new Event('yb-new-note')), 30)
}

async function newFolder(): Promise<void> {
  menuOpen.value = false
  accountMenuOpen.value = false
  syncMenuOpen.value = false
  commandOpen.value = false
  if (!isNote.value) {
    await router.push(noteLink.value)
    await nextTick()
  }
  if (sidebarCollapsed.value) {
    setSidebarCollapsed(false, false)
  }
  window.setTimeout(() => window.dispatchEvent(new Event('yb-new-folder')), 30)
}

function revealFolder(path: string): void {
  if (sidebarCollapsed.value) {
    setSidebarCollapsed(false, false)
  }
  window.setTimeout(() => {
    window.dispatchEvent(new CustomEvent('yb-reveal-folder', { detail: path }))
  }, 20)
}

function toggleRightRail(): void {
  menuOpen.value = false
  syncMenuOpen.value = false
  if (!isNote.value) return
  window.dispatchEvent(new Event('yb-toggle-rail'))
}

function onRailState(event: Event): void {
  const detail = (event as CustomEvent<{ open?: boolean }>).detail
  if (typeof detail?.open !== 'boolean') return
  railOpen.value = detail.open
}

function suppressRailTip(event: PointerEvent): void {
  const item = event.target instanceof Element
    ? event.target.closest<HTMLElement>('.shell-rail-item')
    : null
  if (item) item.dataset.tipMuted = 'true'
}

function releaseRailTip(event: PointerEvent): void {
  const item = event.target instanceof Element
    ? event.target.closest<HTMLElement>('.shell-rail-item')
    : null
  if (!item) return
  if (event.relatedTarget instanceof Node && item.contains(event.relatedTarget)) return
  delete item.dataset.tipMuted
}

function onDocPointerDown(event: PointerEvent): void {
  const target = event.target as Node | null
  if (menuOpen.value && !(menuRoot.value && target && menuRoot.value.contains(target))) {
    menuOpen.value = false
  }
  if (accountMenuOpen.value && !(accountMenuRoot.value && target && accountMenuRoot.value.contains(target))) {
    accountMenuOpen.value = false
  }
  if (syncMenuOpen.value && !(target instanceof Element && target.closest('.shell-sync-popover, .shell-rail-sync'))) {
    syncMenuOpen.value = false
  }
}

async function pickVault(): Promise<void> {
  menuOpen.value = false
  accountMenuOpen.value = false
  syncMenuOpen.value = false
  const changed = await chooseVault()
  if (changed && defaultLibraryNote.value) {
    void router.push(`/note/${defaultLibraryNote.value.id}`)
  }
}

async function doReindex(): Promise<void> {
  menuOpen.value = false
  accountMenuOpen.value = false
  syncMenuOpen.value = false
  await reindexLibrary()
}

async function openWhiteboard(): Promise<void> {
  menuOpen.value = false
  accountMenuOpen.value = false
  syncMenuOpen.value = false
  try {
    await api.openWhiteboard()
  } catch (cause) {
    console.warn('whiteboard:', api.errorText(cause))
  }
}

async function refreshSyncFailure(): Promise<void> {
  try {
    const state = await api.syncStatus()
    const message = state.configured ? state.lastError : ''
    // "同步已在进行中" is a transient overlap with a manual run, not a
    // failure the user needs to act on.
    syncFailure.value = message.includes('同步已在进行中') ? '' : message
  } catch {
    syncFailure.value = ''
  }
}

async function openSyncSettings(): Promise<void> {
  menuOpen.value = false
  accountMenuOpen.value = false
  syncMenuOpen.value = false
  await router.push('/settings/sync')
}

function onSyncClick(): void {
  menuOpen.value = false
  accountMenuOpen.value = false
  syncMenuOpen.value = !syncMenuOpen.value
}

async function drainPending(): Promise<void> {
  try {
    const report = await api.drainOutbox()
    if (report.published > 0) {
      await new Promise((resolve) => window.setTimeout(resolve, 250))
      await refreshNotes()
      if (isStudio.value) await loadStudio()
    }
    if (report.errors.length) console.warn('outbox:', report.errors)
  } catch (error) {
    console.warn('outbox drain failed:', api.errorText(error))
  }
}

onMounted(async () => {
  initProductionUpdates()
  void loadProduction()
  void loadPlugins()
  void refreshSyncFailure()
  syncStatusTimer = window.setInterval(() => void refreshSyncFailure(), 15_000)
  await loadLibrary()
  await drainPending()
  if (isStudio.value) await loadStudio()
  if (route.name === 'note' && !route.params.id && defaultLibraryNote.value) {
    void router.replace(`/note/${defaultLibraryNote.value.id}`)
  }
  unlistenVault = await api.onVaultChanged(async () => {
    await refreshNotes()
    await drainPending()
    if (isStudio.value) await loadStudio()
    if (currentId.value && !noteById(currentId.value) && defaultLibraryNote.value) {
      void router.replace(`/note/${defaultLibraryNote.value.id}`)
    }
  })
  unlistenOpenNote = await api.onOpenNote((noteId) => {
    if (noteId) void router.push(`/note/${noteId}`)
  })
  unlistenWindowResize = await appWindow.onResized(() => void syncWindowState())
  void syncWindowState()
  unlistenIndex = await api.onIndexStatus(async (status) => {
    setIndexStatus(status)
    if (status.state !== 'idle') return
    await refreshNotes()
    if (isStudio.value) await loadStudio()
    if (currentId.value && !noteById(currentId.value) && defaultLibraryNote.value) {
      void router.replace(`/note/${defaultLibraryNote.value.id}`)
    }
  })
  window.addEventListener('keydown', onKeydown)
  window.addEventListener('resize', onResize)
  window.addEventListener('yb-rail-state', onRailState)
  document.addEventListener('pointerdown', onDocPointerDown)
  window.dispatchEvent(new Event('yb-request-rail-state'))
})

onBeforeUnmount(() => {
  denyPendingNoteConsent()
  window.clearTimeout(sidebarAnimTimer)
  sidebarAnimToken += 1
  window.removeEventListener('pointermove', onSidebarMove)
  window.removeEventListener('pointercancel', onSidebarUp)
  document.body.classList.remove('is-resizing-panel')
  unlistenVault?.()
  unlistenIndex?.()
  unlistenOpenNote?.()
  unlistenWindowResize?.()
  window.removeEventListener('keydown', onKeydown)
  window.removeEventListener('resize', onResize)
  window.removeEventListener('yb-rail-state', onRailState)
  document.removeEventListener('pointerdown', onDocPointerDown)
  window.clearTimeout(resizeTimer)
  if (syncStatusTimer) window.clearInterval(syncStatusTimer)
})
</script>

<template>
  <div
    class="shell-app"
    :class="{
      'is-sidebar-collapsed': sidebarCollapsed,
      'no-sidebar': !hasSidebar,
      'is-sidebar-animating': sidebarAnimating,
      'is-narrow': isNarrow,
      'is-rail-open': railOpen,
      'is-studio': isStudio,
    }"
  >
    <header
      class="shell-titlebar"
      @pointerdown="beginTitlebarDrag"
      @dblclick="onTitlebarDoubleClick"
    >
      <div class="shell-titlebar-left">
        <button
          type="button"
          class="shell-brand"
          :class="{ 'is-collapsed': hasSidebar && sidebarCollapsed }"
          :aria-label="brandLabel"
          :aria-expanded="hasSidebar ? !sidebarCollapsed : undefined"
          :title="brandTitle"
          @click="onBrandClick"
        >
          <BrandMark :size="26" :mode="resolvedMode" />
        </button>
        <nav class="shell-crumbs" aria-label="当前位置">
          <template v-for="(part, index) in crumbParts" :key="`${part.label}-${index}`">
            <ChevronRight v-if="index" :size="11" aria-hidden="true" />
            <button
              v-if="index < crumbParts.length - 1 && part.path !== undefined"
              type="button"
              class="shell-crumb-part"
              :title="part.path ? `定位到 ${part.label}` : '笔记库根目录'"
              @click="revealFolder(part.path)"
            >
              {{ part.label }}
            </button>
            <span
              v-else
              class="shell-crumb-part"
              :class="{ 'is-current': index === crumbParts.length - 1 }"
              :title="part.label"
            >
              {{ part.label }}
            </span>
          </template>
        </nav>
      </div>

      <div class="shell-titlebar-right">
        <button type="button" class="shell-icon-btn" title="搜索与命令 (Ctrl+K)" aria-label="搜索与命令" @click="openCommandPalette">
          <Search :size="15" />
        </button>
        <button
          v-if="isNote"
          type="button"
          class="shell-icon-btn"
          :class="{ 'is-active': railOpen }"
          :title="railOpen ? '收起页边 (Ctrl+Alt+R)' : '展开页边 (Ctrl+Alt+R)'"
          :aria-label="railOpen ? '收起页边' : '展开页边'"
          @click="toggleRightRail"
        >
          <PanelRightClose v-if="railOpen" :size="15" />
          <PanelRightOpen v-else :size="15" />
        </button>
        <div ref="menuRoot" class="shell-menu-wrap">
          <button
            type="button"
            class="shell-icon-btn"
            :class="{ 'is-active': menuOpen }"
            title="更多"
            aria-label="更多操作"
            :aria-expanded="menuOpen"
            @click="menuOpen = !menuOpen"
          >
            <MoreHorizontal :size="16" />
          </button>
          <div v-if="menuOpen" class="shell-menu" role="menu" aria-label="更多操作">
            <div class="shell-menu-section">工作区</div>
            <button type="button" role="menuitem" @click="openCommandPalette">
              <CommandIcon :size="14" /><span>命令面板</span><kbd>Ctrl K</kbd>
            </button>
            <button type="button" role="menuitem" @click="pickVault">
              <FolderOpen :size="14" /><span>选择笔记库</span>
            </button>
            <button type="button" role="menuitem" @click="doReindex">
              <Database :size="14" /><span>重建索引</span>
            </button>
            <button type="button" role="menuitem" @click="openWhiteboard">
              <StickyNote :size="14" /><span>打开白板</span><kbd>Ctrl Alt B</kbd>
            </button>
            <div class="shell-menu-sep" />
            <div class="shell-menu-section">界面</div>
            <button type="button" role="menuitem" :disabled="!hasSidebar" @click="toggleSidebar">
              <PanelLeftClose v-if="!sidebarCollapsed" :size="14" />
              <PanelLeftOpen v-else :size="14" />
              <span>{{ sidebarCollapsed ? '展开侧栏' : '收起侧栏' }}</span><kbd>Ctrl B</kbd>
            </button>
            <button type="button" role="menuitem" :disabled="!isNote" @click="toggleRightRail">
              <PanelRightClose v-if="railOpen" :size="14" />
              <PanelRightOpen v-else :size="14" />
              <span>{{ railOpen ? '收起页边' : '展开页边' }}</span><kbd>Ctrl Alt R</kbd>
            </button>
            <button type="button" role="menuitem" @click="go('/settings')">
              <Settings :size="14" /><span>设置</span><kbd>Ctrl ,</kbd>
            </button>
          </div>
        </div>
      </div>
      <div class="shell-window-controls">
        <button type="button" class="shell-window-btn" title="最小化" aria-label="最小化窗口" @click="minimizeWindow">
          <Minus :size="14" />
        </button>
        <button
          type="button"
          class="shell-window-btn"
          :title="windowMaximized ? '还原' : '最大化'"
          :aria-label="windowMaximized ? '还原窗口' : '最大化窗口'"
          @click="toggleWindowMaximize"
        >
          <Minimize2 v-if="windowMaximized" :size="12" />
          <Square v-else :size="11" />
        </button>
        <button type="button" class="shell-window-btn is-close" title="关闭" aria-label="关闭窗口" @click="closeWindow">
          <X :size="14" />
        </button>
      </div>
    </header>

    <div class="shell-body" :style="bodyStyle">
      <nav
        class="shell-rail"
        aria-label="主导航"
        @pointerdown="suppressRailTip"
        @pointerout="releaseRailTip"
      >
        <div class="shell-rail-group">
          <button
            v-for="item in visibleNavItems"
            :key="item.id"
            type="button"
            class="shell-rail-item"
            :class="{ 'is-active': activeNav === item.id }"
            :aria-label="item.label"
            :aria-current="activeNav === item.id ? 'page' : undefined"
            @click="go(item.id === 'note' ? noteLink : item.to)"
          >
            <component :is="item.icon" :size="20" :stroke-width="1.7" />
            <span class="shell-rail-tip">{{ item.label }}<kbd v-if="item.key">{{ item.key }}</kbd></span>
          </button>
        </div>

        <div class="shell-rail-fill" />
        <div class="shell-rail-sep" />

        <button type="button" class="shell-rail-item" aria-label="打开白板" @click="openWhiteboard">
          <StickyNote :size="20" :stroke-width="1.7" />
          <span class="shell-rail-tip">白板<kbd>Ctrl Alt B</kbd></span>
        </button>
        <button
          type="button"
          class="shell-rail-item shell-rail-sync"
          :class="{ 'is-active': syncMenuOpen }"
          :aria-label="syncFailure ? `同步失败：${syncFailure}` : '同步状态'"
          aria-haspopup="dialog"
          :aria-expanded="syncMenuOpen"
          @click="onSyncClick"
        >
          <CloudOff v-if="syncFailure" :size="20" :stroke-width="1.7" />
          <Cloud v-else :size="20" :stroke-width="1.7" />
          <span class="shell-rail-dot" :class="{ 'is-error': syncFailure }" aria-hidden="true" />
          <span class="shell-rail-tip">同步状态</span>
        </button>
        <SyncStatusPopover
          v-if="syncMenuOpen"
          @close="syncMenuOpen = false"
          @open-settings="openSyncSettings"
        />
        <button
          type="button"
          class="shell-rail-item"
          :class="{ 'is-active': isSettings }"
          aria-label="设置"
          @click="go('/settings')"
        >
          <Settings :size="20" :stroke-width="1.7" />
          <span class="shell-rail-tip">设置<kbd>Ctrl ,</kbd></span>
        </button>
        <button
          type="button"
          class="shell-rail-item"
          :class="{ 'is-active': accountMenuOpen }"
          aria-label="账户与笔记库菜单"
          aria-haspopup="menu"
          :aria-expanded="accountMenuOpen"
          @click.stop="accountMenuOpen = !accountMenuOpen"
        >
          <span class="shell-avatar">{{ vaultInitial }}</span>
          <span class="shell-rail-tip">{{ vaultName }}</span>
        </button>
        <div
          v-if="accountMenuOpen"
          ref="accountMenuRoot"
          class="shell-account-menu"
          role="menu"
          aria-label="账户与笔记库"
          @pointerdown.stop
        >
          <div class="shell-account-head">
            <span class="shell-avatar is-large">{{ vaultInitial }}</span>
            <span class="shell-account-copy">
              <b>{{ vaultName }}</b>
              <small :title="library.vault ?? ''">{{ library.vault || '尚未选择笔记库' }}</small>
            </span>
          </div>
          <div class="shell-account-section">笔记库</div>
          <button type="button" role="menuitem" @click="accountMenuOpen = false; pickVault()">
            <FolderOpen :size="15" /><span>切换笔记库</span>
          </button>
          <button type="button" role="menuitem" @click="accountMenuOpen = false; doReindex()">
            <Database :size="15" /><span>重建索引</span>
          </button>
          <div class="shell-menu-sep" />
          <div class="shell-account-section">工作区</div>
          <button type="button" role="menuitem" @click="openCommandPalette">
            <CommandIcon :size="15" /><span>命令面板</span><kbd>Ctrl K</kbd>
          </button>
          <button type="button" role="menuitem" @click="accountMenuOpen = false; openWhiteboard()">
            <StickyNote :size="15" /><span>打开白板</span><kbd>Ctrl Alt B</kbd>
          </button>
          <button type="button" role="menuitem" @click="toggleThemeMode">
            <MoonStar :size="15" /><span>切换深浅色</span><kbd>{{ resolvedMode === 'dark' ? '当前深色' : '当前浅色' }}</kbd>
          </button>
          <div class="shell-menu-sep" />
          <button type="button" role="menuitem" @click="accountMenuOpen = false; go('/settings')">
            <Settings :size="15" /><span>设置</span><kbd>Ctrl ,</kbd>
          </button>
          <div class="shell-account-foot">
            <span class="side-vault-dot" aria-hidden="true"></span>
            本地文件夹 · 索引与标注存在 SQLite
          </div>
        </div>
      </nav>

      <aside v-if="sidebarMounted" class="shell-sidebar" aria-label="侧栏内容">
        <div class="shell-sidebar-inner">
          <ProductionSidebar v-if="isStudio" />
          <LibrarySidebar
            v-if="librarySidebarMounted"
            v-show="!isStudio"
            :notes="library.notes"
            :active-id="currentId"
            :active="isNote"
          />
        </div>
      </aside>

      <div
        v-if="hasSidebar && !sidebarCollapsed && !isStudio"
        class="shell-sidebar-resizer"
        :style="{ left: `calc(var(--shell-rail) + ${sidebarWidth}px)` }"
        role="separator"
        aria-orientation="vertical"
        aria-label="调整侧栏宽度"
        aria-valuemin="240"
        :aria-valuemax="sidebarMaxWidth()"
        :aria-valuenow="Math.round(sidebarWidth)"
        tabindex="0"
        title="拖动调整宽度，双击复位"
        @pointerdown="startSidebarResize"
        @dblclick="resetSidebarWidth"
        @keydown.left.prevent="nudgeSidebar($event, -1)"
        @keydown.right.prevent="nudgeSidebar($event, 1)"
        @keydown.home.prevent="resetSidebarWidth"
      />

      <main class="shell-main">
        <div class="shell-main-frame">
          <div v-if="library.error" class="shell-view-error">{{ library.error }}</div>
          <div class="shell-view">
            <router-view v-if="!isGitPane && !isWeekPane && !isGroupFerry && !isCommon && !isMetrics && !isPack && !isWatch && !isVibeFather" />
          </div>
          <GitPaneView
            v-if="gitpaneMounted"
            v-show="isGitPane"
            class="shell-gitpane-layer"
            :active="isGitPane"
          />
          <WeekPaneView
            v-if="weekpaneMounted"
            v-show="isWeekPane"
            class="shell-weekpane-layer"
            :active="isWeekPane"
          />
          <GroupFerryPaneView
            v-if="groupFerryMounted"
            v-show="isGroupFerry"
            class="shell-groupferry-layer"
            :active="isGroupFerry"
          />
          <CommonPagesPaneView
            v-if="commonpagesMounted"
            v-show="isCommon"
            class="shell-commonpages-layer"
            :active="isCommon"
          />
          <ResourceWorkbenchView
            v-if="metricsMounted"
            v-show="isMetrics"
            class="shell-metrics-layer"
            :active="isMetrics"
          />
          <PackPaneView
            v-if="packMounted"
            v-show="isPack"
            class="shell-pack-layer"
            :active="isPack"
          />
          <WatchPaneView
            v-if="watchMounted"
            v-show="isWatch"
            class="shell-watch-layer"
            :active="isWatch"
          />
          <!-- Prewarm from startup: a cold iframe mount presents one blank host
               frame on first entry, which reads as a flash. -->
          <VibeFatherView
            class="shell-vibefather-layer"
            :class="{ 'is-inactive': !isVibeFather }"
            :aria-hidden="!isVibeFather"
            :inert="!isVibeFather"
            :active="isVibeFather"
          />
          <div
            v-if="!library.loading && !library.vault && !isSettings && !isPlugins && !isGitPane && !isWeekPane && !isGroupFerry && !isCommon && !isMetrics && !isPack && !isWatch && !isVibeFather"
            class="shell-welcome"
          >
            <div class="shell-welcome-card">
              <div class="kicker">LOCAL-FIRST NOTES</div>
              <h1>从一个笔记库开始</h1>
              <p>
                读取任意 Markdown 目录，保留你原有的文件夹结构。新建、重命名、移动和删除都会直接作用到文件；删除先进
                .trash/，可以撤销。标注与索引保存在应用的本地 SQLite。
              </p>
              <div class="shell-welcome-actions">
                <button type="button" class="btn btn-primary" @click="pickVault">选择文件夹</button>
                <button type="button" class="btn" @click="loadLibrary">重新读取</button>
              </div>
            </div>
          </div>
        </div>
      </main>

      <div v-if="isNarrow && hasSidebar && !sidebarCollapsed && !isStudio" class="shell-scrim" @click="toggleSidebar" />
    </div>

    <CommandPalette
      :open="commandOpen"
      :notes="library.notes"
      :last-note-id="lastNoteId"
      @close="closeCommandPalette"
      @command="runShellCommand"
      @open-note="openPaletteNote"
    />
    <PluginConsent />
    <ConfirmDialog />
  </div>
</template>
