<script setup lang="ts">
import { computed, onMounted, ref } from 'vue'
import { Database, FolderOpen, HardDrive, RefreshCw, RotateCw, Trash2 } from 'lucide-vue-next'

import * as api from '../../lib/api'
import { chooseVault, library, loadLibrary, reindexLibrary } from '../../stores/library'
import { refreshJobs } from '../../stores/production'
import type { ProductionDataUsage } from '../../types'

type BusyAction = 'vault' | 'index' | 'reveal' | 'usage' | 'temp' | 'finished' | 'resumable' | ''

const busy = ref<BusyAction>('')
const message = ref('')
const error = ref('')
const usage = ref<ProductionDataUsage | null>(null)
const confirmClearResumable = ref(false)

const indexState = computed(() => {
  const state = library.index?.state ?? 'idle'
  return {
    idle: '就绪',
    scanning: '扫描文件',
    indexing: '建立索引',
    writing: '写入索引',
    committing: '提交',
    error: '索引出错',
  }[state]
})

const progress = computed(() => {
  const index = library.index
  if (!index || !index.total) return 0
  return Math.min(100, Math.round((index.done / index.total) * 100))
})

const indexBusy = computed(() => Boolean(library.index && library.index.state !== 'idle' && library.index.state !== 'error'))
const vaultLabel = computed(() => library.vault || '尚未选择笔记库')

function formatBytes(bytes: number | undefined): string {
  if (!bytes) return '0 MB'
  if (bytes < 1024 * 1024) return `${Math.round(bytes / 1024)} KB`
  if (bytes < 1024 * 1024 * 1024) return `${(bytes / 1024 / 1024).toFixed(1)} MB`
  return `${(bytes / 1024 / 1024 / 1024).toFixed(2)} GB`
}

function begin(action: BusyAction): boolean {
  if (busy.value) return false
  busy.value = action
  error.value = ''
  message.value = ''
  return true
}

async function loadUsage(): Promise<void> {
  try {
    usage.value = await api.productionDataUsage()
  } catch {
    usage.value = null
  }
}

async function changeVault(): Promise<void> {
  if (!begin('vault')) return
  try {
    const changed = await chooseVault()
    if (changed) {
      library.index = await api.getIndexStatus()
      message.value = '已切换笔记库；索引会在后台重建。'
    }
  } catch (cause) {
    error.value = api.errorText(cause)
  } finally {
    busy.value = ''
  }
}

async function rebuild(): Promise<void> {
  if (busy.value || indexBusy.value) return
  if (!begin('index')) return
  try {
    const ok = await reindexLibrary()
    if (ok) message.value = '索引已重建。'
  } catch (cause) {
    error.value = api.errorText(cause)
  } finally {
    busy.value = ''
  }
}

async function reveal(): Promise<void> {
  if (!library.vault || !begin('reveal')) return
  try {
    await api.revealEntry('')
  } catch (cause) {
    error.value = api.errorText(cause)
  } finally {
    busy.value = ''
  }
}

async function clearTemp(): Promise<void> {
  if (!begin('temp')) return
  try {
    const result = await api.productionClearTemp()
    const kept = result.keptJobs
      ? `；保留 ${result.keptJobs} 个运行中/可续跑任务（${formatBytes(result.keptBytes)}）`
      : ''
    message.value = `已清理 ${formatBytes(result.clearedBytes)} 临时音频${kept}`
    await loadUsage()
  } catch (cause) {
    error.value = api.errorText(cause)
  } finally {
    busy.value = ''
  }
}

async function clearFinished(): Promise<void> {
  if (!begin('finished')) return
  try {
    const count = await api.productionClearFinished()
    message.value = `已清理 ${count} 条已完成任务`
    await refreshJobs()
    await loadUsage()
  } catch (cause) {
    error.value = api.errorText(cause)
  } finally {
    busy.value = ''
  }
}

async function clearResumable(): Promise<void> {
  if (!begin('resumable')) return
  try {
    const count = await api.productionClearResumable()
    confirmClearResumable.value = false
    message.value = `已清理 ${count} 条失败/中断任务；续跑检查点已删除`
    await refreshJobs()
    await loadUsage()
  } catch (cause) {
    error.value = api.errorText(cause)
    confirmClearResumable.value = false
  } finally {
    busy.value = ''
  }
}

onMounted(() => {
  if (!library.vault && !library.loading) void loadLibrary()
  void loadUsage()
})
</script>

<template>
  <div class="settings-panel-body">
    <header class="settings-section-head">
      <div>
        <h1>存储</h1>
        <p>笔记是普通 Markdown；索引、标注、任务记录和临时文件都留在本机。删除索引不会删除笔记。</p>
      </div>
    </header>

    <section class="settings-group">
      <div class="settings-group-head">
        <h2>笔记库</h2>
        <p>选择一个本地文件夹作为笔记库。切换后会在后台重建索引。</p>
      </div>
      <div class="settings-path-card">
        <FolderOpen :size="17" aria-hidden="true" />
        <code :title="vaultLabel">{{ vaultLabel }}</code>
        <button type="button" class="settings-ghost-btn" :disabled="busy === 'vault'" @click="changeVault">
          <RefreshCw v-if="busy === 'vault'" :size="13" class="settings-spin" />
          <FolderOpen v-else :size="13" />
          {{ library.vault ? '更换' : '选择' }}
        </button>
      </div>
      <div class="settings-row is-actions">
        <div class="settings-row-copy">
          <b>在文件管理器中打开</b>
          <span>直接查看 Markdown 原文件</span>
        </div>
        <button type="button" class="settings-ghost-btn" :disabled="!library.vault || busy === 'reveal'" @click="reveal">
          <FolderOpen :size="13" />打开文件夹
        </button>
      </div>
    </section>

    <section class="settings-group">
      <div class="settings-group-head">
        <h2>索引</h2>
        <p>索引用于全文搜索、双链和图谱。重建会重新扫描所有 Markdown。</p>
      </div>
      <div class="settings-stat-grid">
        <div><span>笔记</span><b>{{ library.stats?.notes ?? '—' }}</b></div>
        <div><span>标注</span><b>{{ library.stats?.annotations ?? '—' }}</b></div>
        <div><span>状态</span><b>{{ indexState }}</b></div>
        <div><span>索引代次</span><b>{{ library.index?.generation ?? '—' }}</b></div>
      </div>
      <div v-if="indexBusy" class="settings-progress">
        <div class="settings-progress-track"><i :style="{ width: `${progress}%` }"></i></div>
        <span>{{ library.index?.done ?? 0 }} / {{ library.index?.total ?? 0 }} · {{ library.index?.current || '准备中' }}</span>
      </div>
      <div class="settings-row is-actions">
        <div class="settings-row-copy">
          <b>重建索引</b>
          <span>不会修改任何笔记内容</span>
        </div>
        <button type="button" class="settings-primary-btn" :disabled="!library.vault || Boolean(busy) || indexBusy" @click="rebuild">
          <RefreshCw v-if="busy === 'index'" :size="13" class="settings-spin" />
          <RotateCw v-else :size="13" />重建
        </button>
      </div>
      <p v-if="library.index?.error" class="settings-inline-error">{{ library.index.error }}</p>
    </section>

    <section class="settings-group">
      <div class="settings-group-head">
        <h2><HardDrive :size="15" />本地任务数据</h2>
        <p>制作任务、临时音频、入库包和续跑检查点；只影响本机，不动笔记库。</p>
      </div>
      <div class="settings-stat-grid">
        <div><span>任务</span><b>{{ usage?.jobs ?? '—' }}</b><small>其中完成 {{ usage?.finished ?? 0 }}</small></div>
        <div><span>临时音频</span><b>{{ formatBytes(usage?.tempBytes) }}</b><small>未完成任务会保留</small></div>
        <div><span>入库包</span><b>{{ formatBytes(usage?.outboxBytes) }}</b><small>Outbox</small></div>
        <div><span>可续跑检查点</span><b>{{ formatBytes(usage?.checkpointBytes) }}</b><small>失败/中断任务</small></div>
      </div>
      <div class="settings-row is-actions">
        <div class="settings-row-copy">
          <b>清理临时音频</b>
          <span>保留运行中与可续跑任务需要的声音文件</span>
        </div>
        <button type="button" class="settings-ghost-btn" :disabled="Boolean(busy)" @click="clearTemp">
          <Trash2 :size="13" />清理
        </button>
      </div>
      <div class="settings-row is-actions">
        <div class="settings-row-copy">
          <b>清理已完成任务</b>
          <span>只删除任务记录与日志，不动已经入库的笔记</span>
        </div>
        <button type="button" class="settings-ghost-btn" :disabled="Boolean(busy)" @click="clearFinished">
          <Trash2 :size="13" />清理
        </button>
      </div>
      <div class="settings-row is-actions">
        <div class="settings-row-copy">
          <b>清理失败 / 中断任务</b>
          <span>同时删除续跑检查点，之后不能继续制作</span>
        </div>
        <button type="button" class="settings-ghost-btn is-danger" :disabled="Boolean(busy)" @click="confirmClearResumable = true">
          <Trash2 :size="13" />清理
        </button>
      </div>
      <div v-if="confirmClearResumable" class="settings-confirm">
        <div>
          <b>清理失败 / 中断任务？</b>
          <span>会删除这些任务、日志和续跑检查点；已经入库的笔记不会删除。</span>
        </div>
        <div class="settings-action-row">
          <button type="button" class="settings-ghost-btn" @click="confirmClearResumable = false">取消</button>
          <button type="button" class="settings-danger-btn" :disabled="Boolean(busy)" @click="clearResumable">确认清理</button>
        </div>
      </div>
    </section>

    <section class="settings-group">
      <div class="settings-group-head"><h2><Database :size="15" />存储边界</h2></div>
      <ul class="settings-note-list">
        <li>Markdown 原文件留在你选择的文件夹里，可以随时用其他编辑器打开。</li>
        <li>索引、标注、阅读进度和设备偏好保存在本机 SQLite / localStorage。</li>
        <li>云同步是可选功能；不同步时数据不会离开这台电脑。</li>
      </ul>
    </section>

    <p v-if="error" class="settings-inline-error" role="alert">{{ error }}</p>
    <p v-else-if="message" class="settings-inline-ok" role="status">{{ message }}</p>
  </div>
</template>
