<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, ref, watch } from 'vue'
import {
  Check,
  Clipboard,
  Cloud,
  Download,
  Eye,
  EyeOff,
  Moon,
  RotateCcw,
  Smartphone,
  Sun,
  Trash2,
} from 'lucide-vue-next'

import { clearLibraryData } from '../db'
import {
  embeddedBuildVersion,
  embeddedConnectionHint,
  embeddedConnectionLabel,
  hasEmbeddedSyncConnection,
} from '../config'
import {
  clearDiagnostics,
  diagnosticState,
  diagnosticsText,
} from '../diagnostics'
import {
  connectLibrary,
  disconnectLibrary,
  mobileRuntime,
  refreshMobileData,
  startDemo,
  syncNow,
} from '../runtime'
import type { SyncSettings } from '../types'
import { userFacingSyncError } from '../sync'
import { appearance, setThemeMode } from '../../stores/appearance'

interface BeforeInstallPromptEvent extends Event {
  prompt: () => Promise<void>
  userChoice: Promise<{ outcome: 'accepted' | 'dismissed' }>
}

const form = ref<SyncSettings>({ ...mobileRuntime.settings })
const showToken = ref(false)
const busy = ref(false)
const message = ref('')
const confirmingClear = ref(false)
const installPrompt = ref<BeforeInstallPromptEvent | null>(null)
const diagnosticCopied = ref(false)

const canInstall = computed(() => Boolean(installPrompt.value))
const configured = computed(() => Boolean(
  mobileRuntime.settings.vaultId && mobileRuntime.settings.token,
))
const syncState = computed(() => {
  if (!configured.value) return '未连接'
  if (mobileRuntime.syncing) return '同步中'
  if (mobileRuntime.snapshot.lastError) return '同步失败'
  if (!mobileRuntime.snapshot.lastSyncAt) return '待首次同步'
  return '已连接'
})
const lastSync = computed(() => {
  const value = mobileRuntime.snapshot.lastSyncAt
  if (!value) return '尚未同步'
  return new Intl.DateTimeFormat('zh-CN', {
    month: 'numeric',
    day: 'numeric',
    hour: '2-digit',
    minute: '2-digit',
  }).format(value)
})
const recentDiagnostics = computed(() => diagnosticState.entries.slice(-100).reverse())

watch(() => mobileRuntime.settings, (settings) => {
  form.value = { ...settings }
}, { deep: true })

async function connect(): Promise<void> {
  busy.value = true
  message.value = ''
  try {
    await connectLibrary(form.value)
    message.value = '连接成功，正文已经下载到本机'
  } catch (error) {
    message.value = userFacingSyncError(error)
  } finally {
    busy.value = false
  }
}

async function manualSync(): Promise<void> {
  busy.value = true
  message.value = ''
  try {
    const result = await syncNow()
    message.value = result === 'completed'
      ? '同步完成'
      : result === 'busy'
        ? '后台同步仍在进行，请等待当前同步完成'
        : '当前无法开始同步'
  } catch (error) {
    message.value = userFacingSyncError(error)
  } finally {
    busy.value = false
  }
}

async function demo(): Promise<void> {
  busy.value = true
  try {
    await startDemo()
    message.value = '已打开示例库'
  } finally {
    busy.value = false
  }
}

async function disconnect(): Promise<void> {
  await disconnectLibrary()
  message.value = '已从这台设备断开；已下载内容仍可阅读'
}

async function clearCache(): Promise<void> {
  if (!confirmingClear.value) {
    confirmingClear.value = true
    window.setTimeout(() => {
      confirmingClear.value = false
    }, 4000)
    return
  }
  busy.value = true
  try {
    await clearLibraryData()
    await refreshMobileData()
    message.value = '手机缓存已清空'
  } finally {
    busy.value = false
    confirmingClear.value = false
  }
}

async function installApp(): Promise<void> {
  const prompt = installPrompt.value
  if (!prompt) return
  await prompt.prompt()
  const choice = await prompt.userChoice
  if (choice.outcome === 'accepted') installPrompt.value = null
}

async function copyDiagnostics(): Promise<void> {
  try {
    await navigator.clipboard.writeText(diagnosticsText())
    diagnosticCopied.value = true
    window.setTimeout(() => {
      diagnosticCopied.value = false
    }, 2000)
  } catch (error) {
    message.value = `复制诊断失败：${error instanceof Error ? error.message : String(error)}`
  }
}

function resetDiagnostics(): void {
  clearDiagnostics()
  diagnosticCopied.value = false
}

function diagnosticTime(timestamp: number): string {
  return new Intl.DateTimeFormat('zh-CN', {
    hour: '2-digit',
    minute: '2-digit',
    second: '2-digit',
  }).format(timestamp)
}

const onInstallPrompt = (event: Event): void => {
  event.preventDefault()
  installPrompt.value = event as BeforeInstallPromptEvent
}

onMounted(() => {
  window.addEventListener('beforeinstallprompt', onInstallPrompt)
})

onBeforeUnmount(() => {
  window.removeEventListener('beforeinstallprompt', onInstallPrompt)
})
</script>

<template>
  <main class="mobile-page settings-page">
    <header class="settings-head">
      <span class="mobile-kicker">DEVICE & SYNC</span>
      <h1>设置</h1>
      <p>手机端只开放阅读、检索和标注。制作台、插件与 AI 功能留在桌面端。</p>
    </header>

    <section class="settings-card">
      <div class="settings-card-head">
        <div>
          <h2>笔记库同步</h2>
          <span>
            {{ configured ? `上次同步 ${lastSync}` : '尚未连接' }}
            · 构建 {{ embeddedBuildVersion || '开发版' }}
          </span>
        </div>
        <span
          class="settings-state"
          :class="{
            'is-muted': !configured,
            'is-error': mobileRuntime.snapshot.lastError,
          }"
        >
          <Check v-if="syncState === '已连接'" :size="13" />
          {{ syncState }}
        </span>
      </div>

      <details v-if="hasEmbeddedSyncConnection" class="settings-advanced">
        <summary>{{ embeddedConnectionLabel }}</summary>
        <p>{{ embeddedConnectionHint }}</p>
        <label class="settings-field">
          <span>服务器地址</span>
          <input v-model="form.serverUrl" inputmode="url" autocomplete="url" placeholder="/sync-api" />
        </label>
        <label class="settings-field">
          <span>笔记库 ID</span>
          <input v-model="form.vaultId" autocomplete="off" autocapitalize="off" spellcheck="false" />
        </label>
        <label class="settings-field">
          <span>访问 Token</span>
          <span class="settings-secret">
            <input
              v-model="form.token"
              :type="showToken ? 'text' : 'password'"
              autocomplete="off"
              autocapitalize="off"
              spellcheck="false"
            />
            <button type="button" :aria-label="showToken ? '隐藏 Token' : '显示 Token'" @click="showToken = !showToken">
              <EyeOff v-if="showToken" :size="16" />
              <Eye v-else :size="16" />
            </button>
          </span>
        </label>
      </details>
      <template v-else>
        <label class="settings-field">
          <span>服务器地址</span>
          <input v-model="form.serverUrl" inputmode="url" autocomplete="url" placeholder="/sync-api" />
          <small>开发默认经 Vite 代理；正式部署时填写同源的同步地址，例如 /。</small>
        </label>
        <label class="settings-field">
          <span>笔记库 ID</span>
          <input v-model="form.vaultId" autocomplete="off" autocapitalize="off" spellcheck="false" />
        </label>
        <label class="settings-field">
          <span>访问 Token</span>
          <span class="settings-secret">
            <input
              v-model="form.token"
              :type="showToken ? 'text' : 'password'"
              autocomplete="off"
              autocapitalize="off"
              spellcheck="false"
            />
            <button type="button" :aria-label="showToken ? '隐藏 Token' : '显示 Token'" @click="showToken = !showToken">
              <EyeOff v-if="showToken" :size="16" />
              <Eye v-else :size="16" />
            </button>
          </span>
        </label>
      </template>
      <div class="settings-actions">
        <button type="button" class="mobile-primary-action" :disabled="busy || mobileRuntime.syncing" @click="connect">
          <Cloud :size="15" />
          {{ busy || mobileRuntime.syncing ? '正在同步' : configured ? '保存并同步' : '连接笔记库' }}
        </button>
        <button v-if="configured && !mobileRuntime.demo" type="button" class="mobile-secondary-action" :disabled="busy || mobileRuntime.syncing" @click="manualSync">
          <RotateCcw :size="15" />立即同步
        </button>
      </div>
      <p v-if="message" class="settings-message" :class="{ 'is-error': /失败|错误|HTTP|不能为空|失败/.test(message) }">
        {{ message }}
      </p>
      <p v-if="mobileRuntime.snapshot.lastError" class="settings-message is-error">
        {{ mobileRuntime.snapshot.lastError }}
      </p>
    </section>

    <details class="settings-card diagnostics-card" open>
      <summary class="diagnostics-summary">
        <div>
          <h2>同步诊断</h2>
          <span>{{ diagnosticState.entries.length }} 条本机日志 · 最新在上</span>
        </div>
        <span class="diagnostics-chip">
          {{ diagnosticState.entries.at(-1)?.level === 'error' ? '有错误' : '可查看' }}
        </span>
      </summary>
      <div class="diagnostics-actions">
        <button type="button" @click="copyDiagnostics">
          <Clipboard :size="14" />
          {{ diagnosticCopied ? '已复制' : '复制诊断' }}
        </button>
        <button type="button" @click="resetDiagnostics">
          <Trash2 :size="14" />
          清空日志
        </button>
      </div>
      <ol v-if="recentDiagnostics.length" class="diagnostics-list">
        <li
          v-for="entry in recentDiagnostics"
          :key="entry.id"
          :class="`is-${entry.level}`"
        >
          <div class="diagnostics-row-head">
            <time>{{ diagnosticTime(entry.at) }}</time>
            <span>{{ entry.scope }}</span>
            <b>{{ entry.level === 'error' ? '错误' : entry.level === 'warn' ? '注意' : '信息' }}</b>
          </div>
          <p>{{ entry.message }}</p>
          <pre v-if="entry.detail">{{ entry.detail }}</pre>
        </li>
      </ol>
      <p v-else class="diagnostics-empty">还没有日志。同步一次后，这里会显示请求、下载、入库和错误阶段。</p>
    </details>

    <section class="settings-card">
      <div class="settings-card-head">
        <div>
          <h2>离线内容</h2>
          <span>{{ mobileRuntime.notes.length }} 篇 · {{ mobileRuntime.notes.reduce((sum, note) => sum + note.chars, 0).toLocaleString('zh-CN') }} 字</span>
        </div>
        <Download :size="18" />
      </div>
      <div class="settings-stat-row">
        <span><b>{{ mobileRuntime.notes.length }}</b>篇正文</span>
        <span><b>{{ mobileRuntime.annotations.length }}</b>条标注</span>
        <span><b>{{ mobileRuntime.pending }}</b>条待同步</span>
      </div>
      <div class="settings-actions">
        <button type="button" class="mobile-secondary-action" @click="demo">
          <Download :size="15" />载入示例库
        </button>
        <button type="button" class="mobile-secondary-action" @click="disconnect">
          断开连接
        </button>
      </div>
      <button type="button" class="settings-danger" :disabled="busy" @click="clearCache">
        <Trash2 :size="15" />
        {{ confirmingClear ? '再次点击确认清空' : '清空手机缓存' }}
      </button>
    </section>

    <section class="settings-card">
      <div class="settings-card-head">
        <div>
          <h2>阅读界面</h2>
          <span>跟随系统或固定深浅色</span>
        </div>
      </div>
      <div class="theme-options" role="group" aria-label="外观">
        <button type="button" :aria-pressed="appearance.mode === 'light'" @click="setThemeMode('light')">
          <Sun :size="17" />浅色
        </button>
        <button type="button" :aria-pressed="appearance.mode === 'dark'" @click="setThemeMode('dark')">
          <Moon :size="17" />深色
        </button>
        <button type="button" :aria-pressed="appearance.mode === 'system'" @click="setThemeMode('system')">
          <Smartphone :size="17" />跟随系统
        </button>
      </div>
    </section>

    <section v-if="canInstall" class="settings-card is-install">
      <div>
        <h2>安装到桌面</h2>
        <p>以独立窗口打开，并允许应用壳在离线时启动。</p>
      </div>
      <button type="button" class="mobile-primary-action" @click="installApp">
        安装文溯
      </button>
    </section>

    <footer class="settings-foot">
      <span>文溯移动阅读</span>
      <small>PWA · 本地优先 · 只读桌面工作流</small>
    </footer>
  </main>
</template>
