<script setup lang="ts">
import { computed, nextTick, onBeforeUnmount, onMounted, ref, watch } from 'vue'
import { listen, type UnlistenFn } from '@tauri-apps/api/event'
import { ArrowLeft, ArrowRight, ExternalLink, Globe, LoaderCircle, RotateCw, X } from 'lucide-vue-next'

import * as api from '../lib/api'

const props = withDefaults(
  defineProps<{
    url: string
    active: boolean
    clipToRail?: boolean
    viewId?: string
    chrome?: boolean
    managedVisibility?: boolean
  }>(),
  { clipToRail: true, chrome: true, managedVisibility: false },
)

const emit = defineEmits<{
  close: []
  navigated: [url: string]
  state: [state: { url: string; title: string; loading: boolean }]
}>()

interface BrowserPageEvent {
  label: string
  url: string
  title: string
  loading: boolean
}

interface BrowserTitleEvent {
  label: string
  title: string
}

interface BrowserNewWindowEvent {
  label: string
  url: string
}

const hostEl = ref<HTMLElement | null>(null)
const address = ref(props.url)
const pageUrl = ref(props.url)
const pageTitle = ref('')
const loading = ref(false)
const failed = ref('')
const nativeReady = ref(false)
const iframeFallback = ref(false)
const nativeUnavailable = ref(false)

let opened = false
let openedUrl = ''
let showToken = 0
let frame = 0
let unlisten: UnlistenFn[] = []

const viewId = computed(() => props.viewId || 'note-browser')

function emitState(): void {
  emit('state', {
    url: pageUrl.value,
    title: pageTitle.value,
    loading: loading.value,
  })
}

function normalize(value: string): string {
  const trimmed = value.trim()
  if (!trimmed) return ''
  if (/^https?:\/\//i.test(trimmed)) return trimmed
  if (/^[\w-]+(\.[\w-]+)+/.test(trimmed)) return `https://${trimmed}`
  return ''
}

function currentBounds(): api.BrowserBounds | null {
  const el = hostEl.value
  if (!el) return null
  const rect = el.getBoundingClientRect()
  if (rect.width < 160 || rect.height < 120) return null
  if (!props.clipToRail) {
    return { x: rect.left, y: rect.top, width: rect.width, height: rect.height }
  }
  const rail = el.closest('.rail') as HTMLElement | null
  const frame = rail?.getBoundingClientRect()
  if (!frame || frame.width < 2 || frame.height < 2) return null
  // While the rail is folded away (or the app is restoring its window) the
  // host can report a stale rectangle on the other side of the window. Only
  // trust a rectangle that is actually inside the rail.
  const inside =
    rect.left >= frame.left - 12 &&
    rect.right <= frame.right + 12 &&
    rect.top >= frame.top - 12 &&
    rect.bottom <= frame.bottom + 14
  if (!inside) return null
  return { x: rect.left, y: rect.top, width: rect.width, height: rect.height }
}

function nextFrame(): Promise<void> {
  return new Promise((resolve) => window.requestAnimationFrame(() => resolve()))
}

async function waitForBounds(timeout = 1400): Promise<api.BrowserBounds | null> {
  const started = performance.now()
  let last: api.BrowserBounds | null = null
  let stable = 0
  while (performance.now() - started < timeout) {
    await nextFrame()
    const bounds = currentBounds()
    if (!bounds) {
      last = null
      stable = 0
      continue
    }
    if (
      last &&
      Math.abs(bounds.x - last.x) < 0.5 &&
      Math.abs(bounds.y - last.y) < 0.5 &&
      Math.abs(bounds.width - last.width) < 0.5 &&
      Math.abs(bounds.height - last.height) < 0.5
    ) {
      stable += 1
      if (stable >= 2) return bounds
    } else {
      stable = 0
    }
    last = bounds
  }
  return currentBounds()
}

function pushBounds(): void {
  if (!nativeReady.value || !props.active) return
  const bounds = currentBounds()
  if (!bounds) return
  void api.browserSetBounds(bounds, props.viewId).catch(() => {
    // A hidden or closing view can reject a late frame; the next show resyncs.
  })
}

function scheduleBounds(duration = 0): void {
  window.cancelAnimationFrame(frame)
  const until = performance.now() + duration
  const tick = () => {
    pushBounds()
    if (performance.now() < until) frame = window.requestAnimationFrame(tick)
  }
  frame = window.requestAnimationFrame(tick)
}

async function hide(): Promise<void> {
  showToken += 1
  window.cancelAnimationFrame(frame)
  await api.browserSetVisible(false, props.viewId).catch(() => undefined)
}

async function show(): Promise<void> {
  if (!props.active || !pageUrl.value) {
    await hide()
    return
  }
  const token = ++showToken
  await nextTick()
  const bounds = await waitForBounds()
  if (!bounds) return
  if (token !== showToken) return
  try {
    if (opened) {
      const live = await api.browserUrl(props.viewId).catch(() => null)
      if (!live) {
        opened = false
        nativeReady.value = false
      }
    }
    if (!opened) {
      if (nativeUnavailable.value) {
        iframeFallback.value = true
        return
      }
      await api.browserOpen(pageUrl.value, bounds, true, props.viewId)
      opened = true
      openedUrl = pageUrl.value
      nativeReady.value = true
      failed.value = ''
    } else {
      if (pageUrl.value !== openedUrl) {
        await api.browserNavigate(pageUrl.value, props.viewId)
        openedUrl = pageUrl.value
      }
      await api.browserSetBounds(bounds, props.viewId)
      await api.browserSetVisible(true, props.viewId)
    }
    if (token !== showToken) {
      await api.browserSetVisible(false, props.viewId).catch(() => undefined)
      return
    }
    scheduleBounds(1200)
  } catch (cause) {
    opened = false
    nativeReady.value = false
    nativeUnavailable.value = true
    iframeFallback.value = true
    failed.value = api.errorText(cause)
  }
}

async function close(): Promise<void> {
  opened = false
  nativeReady.value = false
  if (iframeFallback.value) {
    iframeFallback.value = false
    emit('close')
    return
  }
  await api.browserClose(props.viewId).catch(() => undefined)
  emit('close')
}

function go(): void {
  const target = normalize(address.value)
  if (!target) {
    address.value = pageUrl.value
    return
  }
  address.value = target
  pageUrl.value = target
  if (nativeReady.value) {
    openedUrl = target
    void api.browserNavigate(target, props.viewId).catch((cause) => {
      failed.value = api.errorText(cause)
    })
  } else {
    iframeFallback.value = true
  }
  emit('navigated', target)
}

function reload(): void {
  if (nativeReady.value) {
    void api.browserReload(props.viewId).catch((cause) => {
      failed.value = api.errorText(cause)
    })
    return
  }
  if (props.active) {
    void show()
    return
  }
  if (iframeFallback.value && hostEl.value) {
    const iframe = hostEl.value.querySelector('iframe')
    if (iframe) iframe.src = pageUrl.value
  }
}

function goBack(delta: number): void {
  void api.browserGo(delta, props.viewId).catch((cause) => {
    failed.value = api.errorText(cause)
  })
}

function openExternal(): void {
  if (pageUrl.value) void api.openExternalUrl(pageUrl.value)
}

function onAddressFocus(event: FocusEvent): void {
  ;(event.target as HTMLInputElement | null)?.select()
}

function onAddressEscape(): void {
  address.value = pageUrl.value
  ;(document.activeElement as HTMLElement | null)?.blur()
}

watch(
  () => props.url,
  (url) => {
    if (!url) return
    pageUrl.value = url
    address.value = url
    failed.value = ''
    if (props.active) void show()
  },
)

watch(
  () => props.active,
  (active) => {
    if (active) void show()
    else if (!props.managedVisibility) void hide()
  },
)

let observer: ResizeObserver | null = null
let onResize = () => scheduleBounds(0)

onMounted(async () => {
  observer = new ResizeObserver(() => scheduleBounds(0))
  if (hostEl.value) observer.observe(hostEl.value)
  window.addEventListener('resize', onResize)
  window.visualViewport?.addEventListener('resize', onResize)
  unlisten = await Promise.all([
    listen<BrowserPageEvent>('browser-page', (event) => {
      const payload = event.payload
      if (payload.label !== viewId.value) return
      if (payload.url) {
        pageUrl.value = payload.url
        address.value = payload.url
        openedUrl = payload.url
        emit('navigated', payload.url)
      }
      if (payload.title) {
        pageTitle.value = payload.title
      }
      loading.value = payload.loading
      emitState()
    }),
    listen<BrowserTitleEvent>('browser-title', (event) => {
      if (event.payload.label !== viewId.value) return
      pageTitle.value = event.payload.title
      emitState()
    }),
    listen<BrowserNewWindowEvent>('browser-new-window', (event) => {
      if (event.payload.label !== viewId.value) return
      const target = normalize(event.payload.url)
      if (!target) return
      address.value = target
      openedUrl = target
      void api.browserNavigate(target, props.viewId).catch(() => undefined)
    }),
  ])
  if (props.active) void show()
})

onBeforeUnmount(() => {
  observer?.disconnect()
  window.removeEventListener('resize', onResize)
  window.visualViewport?.removeEventListener('resize', onResize)
  for (const off of unlisten) off()
  unlisten = []
  window.cancelAnimationFrame(frame)
  if (opened) void api.browserClose(props.viewId).catch(() => undefined)
  opened = false
})

function navigate(target: string): void {
  const next = normalize(target)
  if (!next) return
  address.value = next
  pageUrl.value = next
  failed.value = ''
  emit('navigated', next)
  if (nativeReady.value) {
    openedUrl = next
    void api.browserNavigate(next, props.viewId).catch((cause) => {
      failed.value = api.errorText(cause)
    })
    return
  }
  if (iframeFallback.value && hostEl.value) {
    const iframe = hostEl.value.querySelector('iframe')
    if (iframe) iframe.src = next
  }
}

defineExpose({
  show,
  hide,
  close,
  back: () => goBack(-1),
  forward: () => goBack(1),
  reload,
  navigate,
  openExternal,
})
</script>

<template>
  <div class="browser-panel" :class="{ 'is-frame-only': !chrome }" aria-label="内置浏览器">
    <div v-if="chrome" class="browser-bar">
      <div class="browser-nav">
        <button type="button" title="后退" aria-label="后退" :disabled="!nativeReady" @click="goBack(-1)">
          <ArrowLeft :size="14" />
        </button>
        <button type="button" title="前进" aria-label="前进" :disabled="!nativeReady" @click="goBack(1)">
          <ArrowRight :size="14" />
        </button>
        <button type="button" :title="loading ? '停止加载' : '刷新'" :aria-label="loading ? '停止加载' : '刷新'" @click="reload">
          <LoaderCircle v-if="loading" :size="14" class="browser-spin" />
          <RotateCw v-else :size="13" />
        </button>
      </div>
      <form class="browser-address" @submit.prevent="go">
        <Globe :size="12" aria-hidden="true" />
        <input
          v-model="address"
          type="text"
          spellcheck="false"
          autocomplete="off"
          aria-label="地址"
          :title="pageTitle || pageUrl"
          @focus="onAddressFocus"
          @keydown.esc.prevent="onAddressEscape"
        />
      </form>
      <div class="browser-actions">
        <button type="button" title="在系统浏览器打开" aria-label="在系统浏览器打开" @click="openExternal">
          <ExternalLink :size="13" />
        </button>
        <button type="button" title="关闭浏览" aria-label="关闭浏览" @click="close">
          <X :size="14" />
        </button>
      </div>
    </div>

    <div ref="hostEl" class="browser-host">
      <iframe v-if="iframeFallback" class="browser-frame" :src="pageUrl" :title="pageTitle || pageUrl" />
      <div v-else-if="!nativeReady || loading" class="browser-placeholder">
        <LoaderCircle v-if="loading" :size="16" class="browser-spin" />
        <span v-if="loading">正在加载 {{ pageTitle || '页面' }}…</span>
        <span v-else-if="failed">{{ failed }}</span>
        <span v-else>正在准备内置浏览器…</span>
      </div>
      <div v-if="failed" class="browser-error">
        <b>内置浏览器没有打开</b>
        <span>{{ failed }}</span>
        <button type="button" @click="openExternal">改用系统浏览器</button>
      </div>
    </div>
  </div>
</template>
