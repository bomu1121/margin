<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, ref } from 'vue'
import {
  Check,
  Clipboard,
  Cloud,
  Download,
  Moon,
  Smartphone,
  Sun,
  Trash2,
} from 'lucide-vue-next'

import { clearLibraryData } from '../db'
import {
  embeddedBuildVersion,
  mobileBuildLabel,
} from '../config'
import {
  clearDiagnostics,
  diagnosticState,
  diagnosticsText,
} from '../diagnostics'
import {
  connectWithPairingCode,
  disconnectLibrary,
  isLibraryPaired,
  mobileRuntime,
  refreshMobileData,
  startDemo,
  syncNow,
} from '../runtime'
import { userFacingSyncError } from '../sync'
import { appearance, setThemeMode } from '../../stores/appearance'

interface BeforeInstallPromptEvent extends Event {
  prompt: () => Promise<void>
  userChoice: Promise<{ outcome: 'accepted' | 'dismissed' }>
}

const pairingCode = ref('')
const pairingPayload = ref('')
const busy = ref(false)
const message = ref('')
const confirmingClear = ref(false)
const installPrompt = ref<BeforeInstallPromptEvent | null>(null)
const diagnosticCopied = ref(false)

const canInstall = computed(() => Boolean(installPrompt.value))
const configured = computed(() => isLibraryPaired())
const pairedDeviceName = computed(() => mobileRuntime.settings.deviceName || 'Android 手机')
const pairedTime = computed(() => {
  const value = mobileRuntime.settings.pairedAt
  if (!value) return '未知'
  return new Intl.DateTimeFormat('zh-CN', {
    year: 'numeric',
    month: 'numeric',
    day: 'numeric',
    hour: '2-digit',
    minute: '2-digit',
  }).format(value)
})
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

async function connect(): Promise<void> {
  const input = pairingPayload.value.trim() || pairingCode.value.trim()
  if (!input) {
    message.value = '请输入电脑端生成的 12 位一次性连接码'
    return
  }
  busy.value = true
  message.value = ''
  try {
    await connectWithPairingCode(input)
    pairingCode.value = ''
    pairingPayload.value = ''
    message.value = '配对成功，正文已下载到本机；以后联网会自动同步'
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
        : result === 'unconfigured'
          ? '请先完成设备配对'
          : result === 'demo'
            ? '示例库不需要同步'
            : '同步失败，请查看下方诊断'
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
  busy.value = true
  message.value = ''
  try {
    await disconnectLibrary()
    message.value = '已从这台设备断开；已下载内容仍可阅读'
  } catch (error) {
    message.value = userFacingSyncError(error)
  } finally {
    busy.value = false
  }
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
      <p>手机端只开放阅读、检索和标注。首次输入电脑端的一次性连接码，之后联网自动同步。</p>
    </header>

    <section class="settings-card">
      <div class="settings-card-head">
        <div>
          <h2>笔记库同步</h2>
          <span>
            {{ configured ? `上次同步 ${lastSync}` : mobileBuildLabel }}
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

      <template v-if="configured">
        <div class="settings-pairing-summary">
          <div>
            <span>本机设备</span>
            <b>{{ pairedDeviceName }}</b>
          </div>
          <div>
            <span>配对时间</span>
            <b>{{ pairedTime }}</b>
          </div>
        </div>
        <p class="settings-pairing-guide">
          这台手机拥有独立同步凭证。电脑不在线时，服务器仍会保存已同步内容；地铁中可直接阅读本机离线副本。
        </p>
        <details class="settings-advanced">
          <summary>连接信息</summary>
          <p>同步服务地址：{{ mobileRuntime.settings.serverUrl }}</p>
          <p>设备凭证仅保存在本机，不会显示或写入诊断日志。</p>
        </details>
        <div class="settings-actions">
          <button
            type="button"
            class="mobile-primary-action"
            :disabled="busy || mobileRuntime.syncing"
            @click="manualSync"
          >
            <Cloud :size="15" />
            {{ busy || mobileRuntime.syncing ? '正在同步' : '立即同步' }}
          </button>
          <button
            type="button"
            class="mobile-secondary-action"
            :disabled="busy || mobileRuntime.syncing"
            @click="disconnect"
          >
            <Smartphone :size="15" />
            断开连接
          </button>
        </div>
      </template>

      <template v-else>
        <p class="settings-pairing-guide">
          在电脑端打开「设置 → 云同步 → 连接手机」，生成一次性连接码。输入后自动下载笔记，之后无需再次配对。
        </p>
        <label class="settings-field">
          <span>一次性连接码</span>
          <input
            v-model="pairingCode"
            autocomplete="one-time-code"
            autocapitalize="characters"
            spellcheck="false"
            placeholder="XXXX-XXXX-XXXX"
            maxlength="18"
          />
          <small>连接码 5 分钟内有效，只能使用一次。</small>
        </label>
        <details class="settings-advanced">
          <summary>高级：粘贴电脑端完整配对信息</summary>
          <p>使用二维码识别工具复制完整内容时，可粘贴到这里；普通使用无需展开。</p>
          <label class="settings-field">
            <span>配对信息</span>
            <textarea
              v-model="pairingPayload"
              rows="4"
              autocomplete="off"
              autocapitalize="off"
              spellcheck="false"
              placeholder='{"type":"wensu-pair",...}'
            ></textarea>
          </label>
        </details>
        <div class="settings-actions">
          <button
            type="button"
            class="mobile-primary-action"
            :disabled="busy || mobileRuntime.syncing"
            @click="connect"
          >
            <Cloud :size="15" />
            {{ busy || mobileRuntime.syncing ? '正在配对并下载' : '配对并下载' }}
          </button>
        </div>
      </template>
      <p v-if="message" class="settings-message" :class="{ 'is-error': /失败|错误|HTTP|无效|过期|网络|不可用|不完整|不能为空|凭证|无法/.test(message) }">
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
