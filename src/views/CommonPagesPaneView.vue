<script setup lang="ts">
import { computed, nextTick, onBeforeUnmount, onMounted, ref, watch } from 'vue'
import { useRouter } from 'vue-router'
import {
  ArrowLeft,
  ArrowRight,
  ExternalLink,
  Globe2,
  LoaderCircle,
  Pin,
  Plus,
  Puzzle,
  RotateCw,
  X,
} from 'lucide-vue-next'

import BrowserPanel from '../components/BrowserPanel.vue'
import CommonPagesBoot from '../components/CommonPagesBoot.vue'
import PluginPanelHost from '../components/PluginPanelHost.vue'
import * as api from '../lib/api'
import { normalizePluginBrowserUrl, PLUGIN_BROWSER_OPEN_EVENT } from '../lib/browserOpen'
import { loadPlugins, plugins } from '../stores/plugins'

const router = useRouter()

const props = withDefaults(defineProps<{ active?: boolean }>(), { active: true })

interface CommonTab {
  id: string
  label: string
  url: string
  title: string
  loading: boolean
  fixed: boolean
  fixedKey: string
  favicon: string
}

interface BrowserPanelApi {
  show: () => Promise<void>
  hide: () => Promise<void>
  close: () => Promise<void>
  back: () => void
  forward: () => void
  reload: () => void
  navigate: (url: string) => void
  openExternal: () => void
}

interface BrowserOpenDetail {
  url?: string
  fixed?: boolean
  title?: string
}

const plugin = computed(() => plugins.items.find((item) => item.id === 'commonpages.workbench'))
const panel = computed(() => plugin.value?.panels.find((item) => item.id === 'workbench'))
const painted = ref(false)
const pluginHost = ref<InstanceType<typeof PluginPanelHost> | null>(null)
const railWidth = ref(readRailWidth())
const resizing = ref(false)
const tabs = ref<CommonTab[]>([])
const activeTabId = ref('')
const address = ref('')
const addressFocused = ref(false)
const addressError = ref('')
const addressInput = ref<HTMLInputElement | null>(null)
const tabStrip = ref<HTMLElement | null>(null)
const panelRefs = new Map<string, BrowserPanelApi>()
let paintFallback = 0
let dragStartX = 0
let dragStartWidth = 0
let tabSequence = 0

const RAIL_MIN = 224
const RAIL_MAX = 420
const RAIL_DEFAULT = 300
const BROWSER_MIN = 320
const RAIL_KEY = 'commonpages.rail-width.v2'

const faviconCache = new Map<string, string | null>()
const faviconPending = new Map<string, Promise<string | null>>()

const activeTab = computed(() => tabs.value.find((tab) => tab.id === activeTabId.value) || null)

const blocked = computed(() => {
  if (!plugins.loaded) return null
  if (!plugin.value) {
    return {
      title: '常用页插件尚未安装',
      detail: '把 commonpages 独立仓库的插件文件安装到插件目录后，再回到这里。',
    }
  }
  if (plugin.value.error) {
    return { title: '常用页配置有误', detail: plugin.value.error }
  }
  if (!plugin.value.enabled) {
    return { title: '常用页已禁用', detail: '在插件页重新启用后，这个入口会恢复。' }
  }
  if (plugin.value.needsPermission) {
    return {
      title: '常用页缺少权限',
      detail: '需要授予“在浏览器打开链接”“保存插件私有数据”和“读取站点图标”三项权限。',
    }
  }
  if (!panel.value) {
    return {
      title: '常用页没有工作区面板',
      detail: '插件清单里缺少 id 为 workbench 的面板。',
    }
  }
  return null
})

const hostReady = computed(() => Boolean(plugin.value && panel.value && !blocked.value))

function readRailWidth(): number {
  try {
    const saved = Number(window.localStorage.getItem(RAIL_KEY))
    if (Number.isFinite(saved) && saved >= RAIL_MIN && saved <= RAIL_MAX) return saved
  } catch {
    // Storage can be unavailable in a hardened webview; the default still works.
  }
  return RAIL_DEFAULT
}

function clampRailWidth(value: number): number {
  const available = document.documentElement.clientWidth
  const upper = Math.max(RAIL_MIN, Math.min(RAIL_MAX, available - BROWSER_MIN))
  return Math.round(Math.min(upper, Math.max(RAIL_MIN, value)))
}

function saveRailWidth(): void {
  try {
    window.localStorage.setItem(RAIL_KEY, String(railWidth.value))
  } catch {
    // Non-persistent resize is still useful for the current session.
  }
}

function startResize(event: PointerEvent): void {
  if (event.button !== 0) return
  event.preventDefault()
  resizing.value = true
  dragStartX = event.clientX
  dragStartWidth = railWidth.value
  window.addEventListener('pointermove', onResizeMove)
  window.addEventListener('pointerup', stopResize)
  window.addEventListener('pointercancel', stopResize)
  document.body.classList.add('is-resizing-commonpages-rail')
}

function onResizeMove(event: PointerEvent): void {
  if (!resizing.value) return
  railWidth.value = clampRailWidth(dragStartWidth + event.clientX - dragStartX)
}

function stopResize(): void {
  if (!resizing.value) return
  resizing.value = false
  window.removeEventListener('pointermove', onResizeMove)
  window.removeEventListener('pointerup', stopResize)
  window.removeEventListener('pointercancel', stopResize)
  document.body.classList.remove('is-resizing-commonpages-rail')
  saveRailWidth()
}

function nudgeRail(delta: number): void {
  railWidth.value = clampRailWidth(railWidth.value + delta)
  saveRailWidth()
}

function titleFromUrl(value: string): string {
  try {
    return new URL(value).hostname.replace(/^www\./i, '') || value
  } catch {
    return value
  }
}

function pageKey(value: string): string {
  try {
    const parsed = new URL(value)
    return `${parsed.origin}${parsed.pathname.replace(/\/+$/, '')}${parsed.search}`
  } catch {
    return value
  }
}

function faviconKey(value: string): string {
  try {
    const parsed = new URL(value)
    return `${parsed.protocol}//${parsed.host}`
  } catch {
    return value
  }
}

function tabTitle(tab: CommonTab): string {
  return tab.title.trim() || (tab.url ? titleFromUrl(tab.url) : '新标签页')
}

function tabInitial(tab: CommonTab): string {
  return Array.from(tabTitle(tab))[0]?.toUpperCase() || '•'
}

function normalizeAddress(value: string): string {
  const raw = value.trim()
  if (!raw) return ''
  const candidate = /^[a-z][a-z\d+.-]*:/i.test(raw) ? raw : `https://${raw}`
  try {
    const parsed = new URL(candidate)
    if (parsed.protocol !== 'http:' && parsed.protocol !== 'https:') return ''
    if (parsed.username || parsed.password || !parsed.hostname) return ''
    return parsed.toString()
  } catch {
    return ''
  }
}

function nextLabel(): string {
  tabSequence += 1
  return `common-browser-t${Date.now().toString(36)}${tabSequence.toString(36)}`
}

function createTab(url = '', fixed = false, title = ''): CommonTab {
  const tab: CommonTab = {
    id: `common-tab-${Date.now().toString(36)}-${tabSequence + 1}`,
    label: nextLabel(),
    url,
    title: title || (url ? titleFromUrl(url) : '新标签页'),
    loading: false,
    fixed,
    fixedKey: fixed ? pageKey(url) : '',
    favicon: '',
  }
  tabs.value.push(tab)
  activeTabId.value = tab.id
  address.value = url
  addressError.value = ''
  if (url) void ensureFavicon(tab)
  return tab
}

// Browser chrome and the blank tab do not depend on plugin data. Paint them in
// the first frame; only the fixed-page rail waits for the plugin.
createTab()

function ensureFavicon(tab: CommonTab): void {
  if (!tab.url || !plugin.value) return
  const key = faviconKey(tab.url)
  const cached = faviconCache.get(key)
  if (cached !== undefined) {
    tab.favicon = cached || ''
    return
  }
  let pending = faviconPending.get(key)
  if (!pending) {
    pending = api
      .pluginFavicon(plugin.value.id, tab.url)
      .then((value) => {
        faviconCache.set(key, value || null)
        return value || null
      })
      .catch(() => {
        faviconCache.set(key, null)
        return null
      })
      .finally(() => faviconPending.delete(key))
    faviconPending.set(key, pending)
  }
  void pending.then((value) => {
    const live = tabs.value.find((item) => item.id === tab.id)
    if (live && faviconKey(live.url) === key) live.favicon = value || ''
  })
}

function openUrl(url: string, fixed: boolean, title = ''): void {
  if (fixed) {
    const key = pageKey(url)
    const existing = tabs.value.find((tab) => tab.fixed && tab.fixedKey === key)
    if (existing) {
      if (title) existing.title = title
      existing.url = url
      activeTabId.value = existing.id
      address.value = url
      void ensureFavicon(existing)
      return
    }
  } else {
    const blank = tabs.value.find((tab) => !tab.fixed && !tab.url)
    if (blank) {
      blank.url = url
      blank.title = title || titleFromUrl(url)
      activeTabId.value = blank.id
      address.value = url
      addressError.value = ''
      void ensureFavicon(blank)
      return
    }
  }
  createTab(url, fixed, title)
}

function newTab(): void {
  createTab()
  void nextTick(() => {
    addressInput.value?.focus()
    addressInput.value?.select()
    scrollActiveTabIntoView()
  })
}

function activateTab(id: string): void {
  if (activeTabId.value === id) return
  activeTabId.value = id
  addressError.value = ''
  void nextTick(() => {
    const tab = activeTab.value
    if (!addressFocused.value) address.value = tab?.url || ''
    scrollActiveTabIntoView()
  })
}

function closeTab(id: string): void {
  const index = tabs.value.findIndex((tab) => tab.id === id)
  if (index < 0) return
  const wasActive = activeTabId.value === id
  tabs.value.splice(index, 1)
  panelRefs.delete(id)
  if (!wasActive) return
  const neighbour = tabs.value[index] || tabs.value[index - 1] || null
  activeTabId.value = neighbour?.id || ''
  address.value = neighbour?.url || ''
  addressError.value = ''
}

function updateTabState(
  id: string,
  state: { url: string; title: string; loading: boolean },
): void {
  const tab = tabs.value.find((item) => item.id === id)
  if (!tab) return
  if (state.url && state.url !== tab.url) {
    tab.url = state.url
    void ensureFavicon(tab)
  }
  if (state.title && !tab.fixed) tab.title = state.title
  tab.loading = state.loading
  if (id === activeTabId.value) {
    if (!addressFocused.value) address.value = tab.url
    syncBrowserState()
  }
}

function updateTabUrl(id: string, url: string): void {
  const tab = tabs.value.find((item) => item.id === id)
  if (!tab) return
  tab.url = url
  void ensureFavicon(tab)
  if (id === activeTabId.value) {
    if (!addressFocused.value) address.value = url
    syncBrowserState()
  }
}

function setPanelRef(id: string, instance: unknown): void {
  if (instance) panelRefs.set(id, instance as BrowserPanelApi)
  else panelRefs.delete(id)
}

function activePanel(): BrowserPanelApi | null {
  return activeTabId.value ? panelRefs.get(activeTabId.value) || null : null
}

function goBack(): void {
  activePanel()?.back()
}

function goForward(): void {
  activePanel()?.forward()
}

function reload(): void {
  const tab = activeTab.value
  if (!tab) return
  if (!tab.url) {
    void nextTick(() => addressInput.value?.focus())
    return
  }
  activePanel()?.reload()
}

function submitAddress(): void {
  const next = normalizeAddress(address.value)
  if (!next) {
    addressError.value = '请输入 http/https 网址'
    addressInput.value?.focus()
    return
  }
  addressError.value = ''
  const tab = activeTab.value
  if (!tab) {
    createTab(next)
    return
  }
  if (!tab.url) {
    tab.url = next
    tab.title = titleFromUrl(next)
    void ensureFavicon(tab)
    address.value = next
    syncBrowserState()
    return
  }
  const panel = activePanel()
  if (panel) panel.navigate(next)
  else updateTabUrl(tab.id, next)
}

function openExternal(): void {
  const tab = activeTab.value
  if (tab?.url) void api.openExternalUrl(tab.url)
}

function syncBrowserState(): void {
  pluginHost.value?.post({ type: 'host:browser-state', url: activeTab.value?.url || '' })
}

function scrollActiveTabIntoView(): void {
  const strip = tabStrip.value
  const active = strip?.querySelector<HTMLElement>('.cp-tab.is-active')
  active?.scrollIntoView({ block: 'nearest', inline: 'nearest' })
}

function onAddressFocus(event: FocusEvent): void {
  addressFocused.value = true
  ;(event.target as HTMLInputElement | null)?.select()
}

function onAddressBlur(): void {
  addressFocused.value = false
  address.value = activeTab.value?.url || ''
  addressError.value = ''
}

function onAddressEscape(): void {
  address.value = activeTab.value?.url || ''
  addressError.value = ''
  ;(document.activeElement as HTMLElement | null)?.blur()
}

function onPluginBrowserOpen(event: Event): void {
  const detail = (event as CustomEvent<BrowserOpenDetail>).detail
  try {
    const url = normalizePluginBrowserUrl(detail?.url)
    event.preventDefault()
    openUrl(url, detail?.fixed === true, detail?.title || '')
  } catch {
    // Invalid URLs stay unhandled so the plugin receives an error.
  }
}

watch(hostReady, (ready) => {
  window.clearTimeout(paintFallback)
  if (!ready) return
  if (!painted.value) {
    paintFallback = window.setTimeout(() => {
      painted.value = true
    }, 12_000)
  }
}, { immediate: true })

watch(railWidth, () => {
  if (!resizing.value) saveRailWidth()
})

watch(
  () => [activeTabId.value, activeTab.value?.url || ''],
  () => {
    if (!addressFocused.value) address.value = activeTab.value?.url || ''
    syncBrowserState()
    void api.browserSyncCommon(props.active ? activeTab.value?.label || null : null)
    void nextTick(scrollActiveTabIntoView)
  },
)

watch(
  () => props.active,
  (active) => {
    if (!active) {
      void api.browserSyncCommon(null)
      return
    }
    void nextTick(() => api.browserSyncCommon(activeTab.value?.label || null))
  },
  { immediate: true },
)

onMounted(() => {
  railWidth.value = clampRailWidth(railWidth.value)
  void loadPlugins()
  window.addEventListener(PLUGIN_BROWSER_OPEN_EVENT, onPluginBrowserOpen)
  window.addEventListener('resize', onWindowResize)
})

onBeforeUnmount(() => {
  window.clearTimeout(paintFallback)
  stopResize()
  void api.browserSyncCommon(null)
  window.removeEventListener(PLUGIN_BROWSER_OPEN_EVENT, onPluginBrowserOpen)
  window.removeEventListener('resize', onWindowResize)
})

function onWindowResize(): void {
  railWidth.value = clampRailWidth(railWidth.value)
}

function markPainted(): void {
  window.clearTimeout(paintFallback)
  painted.value = true
  void nextTick(syncBrowserState)
}

function manage(): void {
  void router.push('/plugins')
}

function close(): void {
  void router.push('/note')
}
</script>

<template>
  <section class="plugin-workbench-view commonpages-window" aria-label="常用页浏览窗口">
    <div v-if="plugins.loaded && blocked" class="plugin-workbench-state">
      <Puzzle :size="22" />
      <b>{{ blocked.title }}</b>
      <span>{{ blocked.detail }}</span>
      <button type="button" @click="manage">打开插件管理</button>
    </div>

    <template v-else>
      <header class="cp-chrome">
        <div class="cp-tabbar">
          <div ref="tabStrip" class="cp-tabstrip" role="tablist" aria-label="浏览标签">
            <button
              v-for="tab in tabs"
              :key="tab.id"
              type="button"
              class="cp-tab"
              :class="{ 'is-active': tab.id === activeTabId }"
              role="tab"
              :aria-selected="tab.id === activeTabId"
              :title="tabTitle(tab)"
              @click="activateTab(tab.id)"
              @auxclick.middle.prevent="closeTab(tab.id)"
            >
              <span class="cp-tab-shape" aria-hidden="true">
                <svg class="cp-tab-shape-chip" viewBox="0 0 256 41" preserveAspectRatio="none">
                  <path d="M22 6H234A10 10 0 0 1 244 16V24A10 10 0 0 1 234 34H22A10 10 0 0 1 12 24V16A10 10 0 0 1 22 6Z" />
                </svg>
                <svg class="cp-tab-shape-active" viewBox="0 0 256 41" preserveAspectRatio="none">
                  <path class="cp-tab-shape-fill" d="M0 41V40A12 12 0 0 0 12 28V16A10 10 0 0 1 22 6H234A10 10 0 0 1 244 16V28A12 12 0 0 0 256 40V41Z" />
                  <path class="cp-tab-shape-line" d="M0 41V40A12 12 0 0 0 12 28V16A10 10 0 0 1 22 6H234A10 10 0 0 1 244 16V28A12 12 0 0 0 256 40V41" />
                </svg>
              </span>
              <span class="cp-tab-divider" aria-hidden="true"></span>
              <span class="cp-tab-hit">
                <span class="cp-tab-favicon">
                  <LoaderCircle v-if="tab.loading" :size="12" class="cp-spin" />
                  <img v-else-if="tab.favicon" :src="tab.favicon" alt="" draggable="false" />
                  <Globe2 v-else-if="!tab.url" :size="14" :stroke-width="1.6" />
                  <span v-else>{{ tabInitial(tab) }}</span>
                </span>
                <span class="cp-tab-title">{{ tabTitle(tab) }}</span>
                <span class="cp-tab-close" title="关闭标签" @click.stop="closeTab(tab.id)">
                  <svg viewBox="0 0 14 14" aria-hidden="true">
                    <path d="M3.5 3.5l7 7m0-7l-7 7" />
                  </svg>
                </span>
              </span>
            </button>
          </div>
          <button type="button" class="cp-newtab" title="新建标签页" aria-label="新建标签页" @click="newTab">
            <Plus :size="18" :stroke-width="1.7" />
          </button>
        </div>
        <div class="cp-toolbar">
          <div class="cp-nav">
            <button type="button" title="后退" aria-label="后退" :disabled="!activeTab?.url" @click="goBack">
              <ArrowLeft :size="14" />
            </button>
            <button type="button" title="前进" aria-label="前进" :disabled="!activeTab?.url" @click="goForward">
              <ArrowRight :size="14" />
            </button>
            <button type="button" title="刷新" aria-label="刷新" :disabled="!activeTab?.url" @click="reload">
              <RotateCw :size="13" />
            </button>
          </div>

          <form class="cp-address" :class="{ 'is-error': addressError }" @submit.prevent="submitAddress">
            <Globe2 :size="13" aria-hidden="true" />
            <input
              ref="addressInput"
              v-model="address"
              type="text"
              spellcheck="false"
              autocomplete="off"
              aria-label="地址"
              :title="addressError || (activeTab ? tabTitle(activeTab) : '输入网址')"
              placeholder="输入网址"
              @focus="onAddressFocus"
              @blur="onAddressBlur"
              @keydown.esc.prevent="onAddressEscape"
            />
            <span v-if="addressError" class="cp-address-error">{{ addressError }}</span>
          </form>

          <div class="cp-toolbar-actions">
            <button
              type="button"
              title="在系统浏览器打开"
              aria-label="在系统浏览器打开"
              :disabled="!activeTab?.url"
              @click="openExternal"
            >
              <ExternalLink :size="13" />
            </button>
            <button
              type="button"
              title="关闭当前标签"
              aria-label="关闭当前标签"
              :disabled="!activeTab"
              @click="activeTab && closeTab(activeTab.id)"
            >
              <X :size="14" />
            </button>
          </div>
        </div>
      </header>

      <div class="cp-workspace">
        <aside class="commonpages-fixed-pane" :style="{ width: `${railWidth}px` }" aria-label="固定页">
          <PluginPanelHost
            v-if="plugin && panel && !blocked"
            ref="pluginHost"
            embedded
            :plugin="plugin"
            :panel="panel"
            :params="{}"
            :active="props.active"
            @close="close"
            @painted="markPainted"
          />
          <CommonPagesBoot v-if="!painted" />
        </aside>

        <div
          class="commonpages-splitter"
          :class="{ 'is-dragging': resizing }"
          role="separator"
          aria-label="调整固定页宽度"
          aria-orientation="vertical"
          :aria-valuemin="RAIL_MIN"
          :aria-valuemax="RAIL_MAX"
          :aria-valuenow="railWidth"
          tabindex="0"
          title="拖动调整固定页宽度；双击恢复默认"
          @pointerdown="startResize"
          @dblclick="railWidth = clampRailWidth(RAIL_DEFAULT); saveRailWidth()"
          @keydown.left.prevent="nudgeRail(-16)"
          @keydown.right.prevent="nudgeRail(16)"
        >
          <span />
        </div>

        <main class="cp-page-area" aria-label="网页内容">
          <section
            v-for="tab in tabs"
            :key="tab.id"
            class="cp-page-surface"
            :class="{ 'is-active': tab.id === activeTabId }"
            :aria-hidden="tab.id !== activeTabId"
          >
            <BrowserPanel
              v-if="tab.url"
              :ref="(instance) => setPanelRef(tab.id, instance)"
              :view-id="tab.label"
              :url="tab.url"
              :active="props.active && tab.id === activeTabId"
              :clip-to-rail="false"
              :chrome="false"
              managed-visibility
              @state="updateTabState(tab.id, $event)"
              @navigated="updateTabUrl(tab.id, $event)"
              @close="closeTab(tab.id)"
            />
            <div v-else class="cp-newtab-page">
              <span class="cp-newtab-mark"><Globe2 :size="22" /></span>
              <h2>新标签页</h2>
              <p>从左侧固定页直接打开，或在上方输入网址。固定页导航不会因切换网页而消失。</p>
              <div class="cp-newtab-hints">
                <span><Pin :size="11" /> 固定页入口常驻左侧栏</span>
                <span><Globe2 :size="11" /> 打开的网页都是普通标签</span>
              </div>
            </div>
          </section>
        </main>
      </div>
    </template>
  </section>
</template>
