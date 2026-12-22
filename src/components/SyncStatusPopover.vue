<template>
  <aside
    class="shell-sync-popover"
    role="dialog"
    aria-labelledby="shell-sync-title"
    @pointerdown.stop
  >
    <header class="shell-sync-head">
      <span class="shell-sync-mark" :class="`is-${tone}`" aria-hidden="true">
        <CloudOff v-if="tone === 'bad'" :size="17" :stroke-width="1.7" />
        <Cloud v-else :size="17" :stroke-width="1.7" />
      </span>
      <span class="shell-sync-heading">
        <b id="shell-sync-title">云同步</b>
        <small>跨设备笔记库</small>
      </span>
      <span class="shell-sync-pill" :class="`is-${tone}`"><i aria-hidden="true" />{{ stateLabel }}</span>
      <button type="button" class="shell-sync-close" aria-label="关闭同步状态" @click="emit('close')">
        <X :size="14" :stroke-width="1.8" />
      </button>
    </header>

    <div class="shell-sync-hero" :class="`is-${tone}`">
      <span class="shell-sync-kicker">{{ heroKicker }}</span>
      <strong>{{ heroTitle }}</strong>
      <p>{{ heroDetail }}</p>
      <div v-if="busy" class="shell-sync-progress" aria-hidden="true"><span /></div>
    </div>

    <div class="shell-sync-stats" aria-label="同步概况">
      <div class="shell-sync-stat">
        <b>{{ trackedCount }}</b>
        <span>已跟踪项</span>
      </div>
      <div class="shell-sync-stat">
        <b>{{ conflictRecords }}</b>
        <span>自动合并</span>
      </div>
      <div class="shell-sync-stat">
        <b>{{ autoShort }}</b>
        <span>自动拉取</span>
      </div>
    </div>

    <section class="shell-sync-section" aria-label="服务器连接">
      <div class="shell-sync-label">连接</div>
      <div class="shell-sync-server">
        <span class="shell-sync-server-dot" :class="serverTone" aria-hidden="true" />
        <span class="shell-sync-server-copy">
          <b>{{ serverLabel }}</b>
          <small>{{ serverUrl || '尚未填写服务器地址' }}</small>
        </span>
        <span v-if="latency" class="shell-sync-latency">{{ latency }}</span>
      </div>
      <p v-if="serverHint" class="shell-sync-hint">{{ serverHint }}</p>
    </section>

    <p v-if="failure" class="shell-sync-error">
      <CloudOff :size="13" :stroke-width="1.7" />
      <span>{{ failure }}</span>
    </p>
    <p v-else-if="actionError" class="shell-sync-error">
      <CloudOff :size="13" :stroke-width="1.7" />
      <span>{{ actionError }}</span>
    </p>

    <section v-if="report || notice" class="shell-sync-section" aria-label="本次同步">
      <div class="shell-sync-label">本次操作</div>
      <div v-if="report" class="shell-sync-report">
        <span><b>{{ report.pushed }}</b>推送</span>
        <span><b>{{ report.pulled }}</b>拉取</span>
        <span><b>{{ report.applied }}</b>应用</span>
        <span v-if="report.conflicts"><b class="is-warn">{{ report.conflicts }}</b>冲突</span>
        <span v-if="report.blobsUploaded || report.blobsDownloaded">
          <b>{{ report.blobsUploaded + report.blobsDownloaded }}</b>文件
        </span>
      </div>
      <p v-if="notice" class="shell-sync-notice"><Check :size="12" :stroke-width="2" />{{ notice }}</p>
    </section>

    <div class="shell-sync-ids">
      <button
        type="button"
        :class="{ 'is-copied': copied === 'vault' }"
        :aria-label="`复制笔记库 ID：${status?.vaultId || '未配置'}`"
        :disabled="!status?.vaultId"
        @click="copyId(status?.vaultId || '', 'vault')"
      >
        <span>笔记库</span>
        <code>{{ shortId(status?.vaultId) }}</code>
        <Check v-if="copied === 'vault'" :size="11" />
        <Copy v-else :size="11" />
      </button>
      <button
        type="button"
        :class="{ 'is-copied': copied === 'device' }"
        :aria-label="`复制设备 ID：${status?.deviceId || '未配置'}`"
        :disabled="!status?.deviceId"
        @click="copyId(status?.deviceId || '', 'device')"
      >
        <span>设备</span>
        <code>{{ shortId(status?.deviceId) }}</code>
        <Check v-if="copied === 'device'" :size="11" />
        <Copy v-else :size="11" />
      </button>
    </div>

    <div class="shell-sync-actions">
      <button
        v-if="configured"
        type="button"
        class="shell-sync-primary"
        :disabled="syncing || busy"
        @click="runSync"
      >
        <LoaderCircle v-if="syncing || status?.running" :size="13" class="shell-sync-spin" />
        <RefreshCw v-else :size="13" />
        {{ syncing || status?.running ? '正在同步…' : '立即同步' }}
      </button>
      <button v-else type="button" class="shell-sync-primary" @click="emit('open-settings')">
        <Settings2 :size="13" />去配置同步
      </button>
      <div class="shell-sync-secondary">
        <button type="button" :disabled="probing || !configured" @click="loadHealth">
          <LoaderCircle v-if="probing" :size="12" class="shell-sync-spin" />
          <RefreshCw v-else :size="12" />重新体检
        </button>
        <button type="button" @click="emit('open-settings')">
          <Settings2 :size="12" />同步设置
        </button>
      </div>
    </div>

    <footer class="shell-sync-foot">
      <ShieldCheck :size="12" :stroke-width="1.8" :class="{ 'is-ok': status?.hasToken }" />
      <span>{{ status?.hasToken ? 'Token 已保存在本机，不会在界面显示' : '本机尚未保存 Token' }}</span>
    </footer>
  </aside>
</template>

<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, ref } from 'vue'
import {
  Check,
  Cloud,
  CloudOff,
  Copy,
  LoaderCircle,
  RefreshCw,
  Settings2,
  ShieldCheck,
  X,
} from 'lucide-vue-next'

import * as api from '../lib/api'

const emit = defineEmits<{
  (event: 'close'): void
  (event: 'open-settings'): void
}>()

const status = ref<api.SyncState | null>(null)
const health = ref<api.SyncHealth | null>(null)
const report = ref<api.SyncReport | null>(null)
const statusError = ref('')
const probeError = ref('')
const actionError = ref('')
const notice = ref('')
const syncing = ref(false)
const probing = ref(false)
const copied = ref<'vault' | 'device' | ''>('')
const now = ref(Date.now())

let statusTimer = 0
let healthTimer = 0
let clockTimer = 0
let copyTimer = 0

type Tone = 'ok' | 'running' | 'warn' | 'bad' | 'idle'

const configured = computed(() => Boolean(status.value?.configured))
const busy = computed(() => syncing.value || Boolean(status.value?.running))

function isTransient(message: string): boolean {
  return message.includes('同步已在进行中')
}

const failure = computed(() => {
  const message = status.value?.lastError?.trim() || ''
  return message && !isTransient(message) ? message : ''
})

const tone = computed<Tone>(() => {
  if (!status.value) return 'idle'
  if (!status.value.configured) return 'warn'
  if (busy.value) return 'running'
  if (failure.value) return 'bad'
  if (health.value && !health.value.current.ok) return 'bad'
  return status.value.lastSyncAt > 0 ? 'ok' : 'idle'
})

const stateLabel = computed(() => {
  if (!status.value) return '读取中'
  if (!configured.value) return '未配置'
  if (busy.value) return '同步中'
  if (failure.value) return '异常'
  if (health.value && !health.value.current.ok) return '不可达'
  if (!status.value.lastSyncAt) return '待同步'
  return '正常'
})

const heroKicker = computed(() => {
  if (!configured.value) return '同步尚未启用'
  if (busy.value) return '正在同步'
  return '上次同步'
})

const heroTitle = computed(() => {
  if (!status.value) return '正在读取同步状态…'
  if (!configured.value) return '连接你的同步服务器'
  if (busy.value) return '正在推送与拉取改动'
  return relativeTime(status.value.lastSyncAt)
})

const heroDetail = computed(() => {
  if (!status.value) return '本地配置会在这个面板里汇总展示。'
  if (!configured.value) return '需要服务器地址、笔记库 ID 和 Token；配置一次后会自动同步。'
  if (busy.value) return '同步完成后会更新上次同步时间与本次计数。'
  const cadence = status.value.autoEnabled
    ? `自动同步已开启，远端每 ${status.value.autoMinutes} 分钟拉取一次。`
    : '自动同步已关闭，可以随时手动同步一次。'
  return `${cadence} 本机设备 ${shortId(status.value.deviceId)}`
})

const trackedCount = computed(() => formatCount(status.value?.knownEntities ?? 0))
const conflictRecords = computed(() => status.value?.conflictRecords ?? 0)
const autoShort = computed(() => {
  if (!configured.value) return '关'
  if (!status.value?.autoEnabled) return '关'
  return `${status.value.autoMinutes} 分`
})

const serverUrl = computed(() => health.value?.current.url || status.value?.serverUrl || '')
const serverTone = computed(() => {
  if (!configured.value) return 'is-off'
  if (!health.value) return 'is-unknown'
  return health.value.current.ok ? 'is-ok' : 'is-bad'
})
const serverLabel = computed(() => {
  if (!configured.value) return '尚未连接'
  if (!health.value) return '正在检查服务器…'
  return health.value.current.ok ? '服务器可达' : '服务器不可达'
})
const latency = computed(() => {
  const probe = health.value?.current
  return probe?.ok && probe.latencyMs ? `${probe.latencyMs} ms` : ''
})
const serverHint = computed(() => {
  if (statusError.value) return statusError.value
  if (probeError.value) return probeError.value
  if (!configured.value) return '完成配置后，这里会显示服务器连通性与延迟。'
  if (!health.value) return '正在检查连通性…'
  const probe = health.value.current
  const parts = [health.value.hint || (probe.ok ? '服务器可达。' : '连接失败。')]
  if (!probe.ok && probe.error) parts.push(probe.error)
  else if (!probe.ok && probe.status) parts.push(`HTTP ${probe.status}`)
  if (probe.legacy) parts.push('当前使用的是已停用的旧同步地址。')
  return parts.join(' ')
})

function formatCount(value: number): string {
  if (!Number.isFinite(value)) return '0'
  return new Intl.NumberFormat('zh-CN').format(value)
}

function shortId(value: string | undefined): string {
  if (!value) return '未配置'
  return value.length > 12 ? `${value.slice(0, 8)}…` : value
}

function relativeTime(ms: number): string {
  if (!ms) return '从未同步'
  const delta = Math.max(0, now.value - ms)
  if (delta < 60_000) return '刚刚'
  const minutes = Math.floor(delta / 60_000)
  if (minutes < 60) return `${minutes} 分钟前`
  const hours = Math.floor(minutes / 60)
  if (hours < 48) return `${hours} 小时前`
  return `${Math.floor(hours / 24)} 天前`
}

async function loadStatus(): Promise<void> {
  try {
    status.value = await api.syncStatus()
    statusError.value = ''
  } catch (cause) {
    statusError.value = api.errorText(cause)
  }
}

async function loadHealth(): Promise<void> {
  if (probing.value) return
  probing.value = true
  try {
    health.value = await api.syncHealth()
    probeError.value = ''
  } catch (cause) {
    probeError.value = api.errorText(cause)
  } finally {
    probing.value = false
  }
}

async function runSync(): Promise<void> {
  if (syncing.value || !configured.value) return
  syncing.value = true
  actionError.value = ''
  notice.value = ''
  try {
    report.value = await api.syncNow()
    notice.value = '同步完成'
    await Promise.all([loadStatus(), loadHealth()])
  } catch (cause) {
    const message = api.errorText(cause)
    if (isTransient(message)) notice.value = '后台同步正在进行，完成后状态会自动刷新。'
    else actionError.value = message
    await loadStatus()
  } finally {
    syncing.value = false
  }
}

async function copyId(value: string, kind: 'vault' | 'device'): Promise<void> {
  if (!value) return
  try {
    await navigator.clipboard.writeText(value)
  } catch {
    try {
      const area = document.createElement('textarea')
      area.value = value
      area.style.position = 'fixed'
      area.style.opacity = '0'
      document.body.appendChild(area)
      area.select()
      document.execCommand('copy')
      area.remove()
    } catch {
      // Clipboard is optional; the short ID stays visible either way.
    }
  }
  copied.value = kind
  window.clearTimeout(copyTimer)
  copyTimer = window.setTimeout(() => { copied.value = '' }, 1400)
}

onMounted(() => {
  void loadStatus()
  void loadHealth()
  statusTimer = window.setInterval(() => {
    if (document.visibilityState === 'visible') void loadStatus()
  }, 5_000)
  healthTimer = window.setInterval(() => {
    if (document.visibilityState === 'visible') void loadHealth()
  }, 20_000)
  clockTimer = window.setInterval(() => { now.value = Date.now() }, 15_000)
})

onBeforeUnmount(() => {
  window.clearInterval(statusTimer)
  window.clearInterval(healthTimer)
  window.clearInterval(clockTimer)
  window.clearTimeout(copyTimer)
})
</script>
