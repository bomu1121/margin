<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, ref, watch } from 'vue'

import {
  ArrowUpRight,
  Check,
  CornerDownRight,
  GitBranch,
  LoaderCircle,
  Sparkles,
  Square,
  X,
} from 'lucide-vue-next'

import * as api from '../lib/api'
import { refreshNotes } from '../stores/library'
import type {
  ExpandBranchProposal,
  ExpandNode,
  ExpandTree,
  ProductionJob,
} from '../types'

const props = defineProps<{
  noteId: string
  notePath: string
  noteTitle: string
}>()
const emit = defineEmits<{ open: [id: string] }>()

interface ActiveJob {
  id: string
  parentId: string
  parentPath: string
  title: string
  status: string
  progress: number
  currentStep: string
  noteId: string
  error: string
}

const tree = ref<ExpandTree | null>(null)
const treeLoading = ref(false)
const treeError = ref('')
const proposals = ref<ExpandBranchProposal[]>([])
const proposalLoading = ref(false)
const proposalError = ref('')
const selectedIndex = ref(-1)
const extra = ref('')
const startBusy = ref(false)
const startError = ref('')
const activeJob = ref<ActiveJob | null>(null)
const stopBusy = ref(false)
const successChild = ref<{ id: string; title: string } | null>(null)

let treeSeq = 0
let proposalSeq = 0
let disposed = false
let unlisten: (() => void) | null = null
let pollTimer = 0

const nodes = computed<ExpandNode[]>(() => tree.value?.nodes ?? [])
const currentNode = computed(() => nodes.value.find((node) => node.isCurrent) ?? null)
const parentNode = computed(() => {
  const parentId = currentNode.value?.parentId?.trim()
  if (!parentId) return null
  return nodes.value.find((node) => node.id === parentId) ?? null
})
const hasLineage = computed(() => {
  const current = currentNode.value
  if (!current) return false
  return Boolean(current.parentId || (tree.value && tree.value.rootId && tree.value.rootId !== current.id))
})
const selectedProposal = computed(() =>
  selectedIndex.value >= 0 ? proposals.value[selectedIndex.value] ?? null : null,
)
const jobVisible = computed(
  () => Boolean(activeJob.value && activeJob.value.parentId === props.noteId),
)
const jobRunning = computed(() => {
  const status = activeJob.value?.status ?? ''
  return status === 'queued' || status === 'pending' || status === 'running'
})
const childCount = computed(
  () => nodes.value.filter((node) => node.parentId === currentNode.value?.id).length,
)

function resetForNote(): void {
  proposalSeq += 1
  proposals.value = []
  proposalLoading.value = false
  proposalError.value = ''
  selectedIndex.value = -1
  extra.value = ''
  startBusy.value = false
  startError.value = ''
  stopBusy.value = false
  successChild.value = null
}

async function loadTree(silent = false): Promise<void> {
  if (!props.noteId) return
  const seq = ++treeSeq
  if (!silent) treeLoading.value = true
  treeError.value = ''
  try {
    const result = await api.productionExpandTree(props.noteId, props.notePath)
    if (seq !== treeSeq) return
    tree.value = result
  } catch (cause) {
    if (seq === treeSeq) treeError.value = api.errorText(cause)
  } finally {
    if (seq === treeSeq) treeLoading.value = false
  }
}

async function restoreJob(): Promise<void> {
  if (!props.noteId) return
  try {
    const jobs = await api.productionList()
    const match = jobs.find(
      (job) =>
        job.templateId === 'expand-note' &&
        job.options?.expandParentId === props.noteId &&
        ['queued', 'pending', 'running'].includes(job.status),
    )
    if (!match || activeJob.value?.id === match.id) return
    activeJob.value = {
      id: match.id,
      parentId: props.noteId,
      parentPath: props.notePath,
      title: match.title || match.options?.expandQuestion || '知识拓展',
      status: match.status,
      progress: match.progress,
      currentStep: match.currentStep,
      noteId: match.noteId,
      error: match.error,
    }
  } catch {
    // Job history is a convenience; the tree still works without it.
  }
}

async function pollActiveJob(): Promise<void> {
  const job = activeJob.value
  if (!job || !jobRunning.value) return
  try {
    const detail = await api.productionGet(job.id)
    if (detail && activeJob.value?.id === detail.job.id) onJobUpdate(detail.job)
  } catch {
    // An event may still arrive; polling is only the safety net.
  }
}

async function requestProposals(): Promise<void> {
  if (proposalLoading.value || !props.noteId) return
  const seq = ++proposalSeq
  proposalLoading.value = true
  proposalError.value = ''
  startError.value = ''
  proposals.value = []
  selectedIndex.value = -1
  try {
    const result = await api.productionExpandProposals(props.noteId, props.notePath, '', 4)
    if (seq !== proposalSeq) return
    proposals.value = result
    selectedIndex.value = result.length ? 0 : -1
    if (!result.length) proposalError.value = '这次没有拿到可用的方向，再试一次。'
  } catch (cause) {
    if (seq === proposalSeq) proposalError.value = api.errorText(cause)
  } finally {
    if (seq === proposalSeq) proposalLoading.value = false
  }
}

function chooseBranch(index: number): void {
  selectedIndex.value = index
  startError.value = ''
}

function closeProposals(): void {
  proposalSeq += 1
  proposals.value = []
  proposalLoading.value = false
  proposalError.value = ''
  selectedIndex.value = -1
  extra.value = ''
}

async function startExpand(): Promise<void> {
  const proposal = selectedProposal.value
  if (!proposal || startBusy.value || jobRunning.value) return
  startBusy.value = true
  startError.value = ''
  successChild.value = null
  try {
    const job = await api.productionExpandStart({
      parentId: props.noteId,
      parentPath: props.notePath,
      title: proposal.title,
      question: proposal.question,
      why: proposal.why,
      extra: extra.value.trim(),
    })
    activeJob.value = {
      id: job.id,
      parentId: props.noteId,
      parentPath: props.notePath,
      title: job.title || proposal.title,
      status: job.status,
      progress: job.progress,
      currentStep: job.currentStep,
      noteId: job.noteId,
      error: job.error,
    }
    closeProposals()
    void pollActiveJob()
  } catch (cause) {
    startError.value = api.errorText(cause)
  } finally {
    startBusy.value = false
  }
}

async function stopJob(): Promise<void> {
  const job = activeJob.value
  if (!job || stopBusy.value) return
  stopBusy.value = true
  try {
    await api.productionCancel(job.id)
  } catch (cause) {
    startError.value = api.errorText(cause)
  } finally {
    stopBusy.value = false
  }
}

function dismissJob(): void {
  if (jobRunning.value) return
  activeJob.value = null
  startError.value = ''
}

function onJobUpdate(job: ProductionJob): void {
  const current = activeJob.value
  if (!current || job.id !== current.id) return
  activeJob.value = {
    ...current,
    title: job.title || current.title,
    status: job.status,
    progress: job.progress,
    currentStep: job.currentStep,
    noteId: job.noteId || current.noteId,
    error: job.error,
  }
  if (job.status === 'success') {
    successChild.value = { id: job.noteId || current.noteId, title: job.title || current.title }
    void refreshNotes().catch(() => {})
    void loadTree(true)
  }
}

function openNode(id: string): void {
  if (!id) return
  if (id === currentNode.value?.id) return
  emit('open', id)
}

function openChild(): void {
  if (successChild.value?.id) emit('open', successChild.value.id)
}

function nodeIndent(depth: number): Record<string, string> {
  return { paddingLeft: `${8 + Math.min(depth, 6) * 12}px` }
}

watch(
  () => [props.noteId, props.notePath],
  () => {
    resetForNote()
    tree.value = null
    void loadTree()
    void restoreJob()
  },
)

onMounted(() => {
  disposed = false
  void loadTree()
  void restoreJob()
  pollTimer = window.setInterval(() => {
    void pollActiveJob()
  }, 2500)
  void api
    .onProductionUpdate(onJobUpdate)
    .then((off) => {
      if (disposed) off()
      else unlisten = off
    })
    .catch(() => {})
})

onBeforeUnmount(() => {
  disposed = true
  treeSeq += 1
  proposalSeq += 1
  window.clearInterval(pollTimer)
  unlisten?.()
  unlisten = null
})
</script>

<template>
  <section class="expand-panel" aria-label="知识拓展">
    <div class="expand-head">
      <div class="expand-head-title">
        <GitBranch :size="13" />
        <b>知识树</b>
        <span v-if="nodes.length" class="expand-count">{{ nodes.length }}</span>
      </div>
      <button
        type="button"
        class="expand-icon-btn"
        :disabled="treeLoading"
        aria-label="刷新知识树"
        title="刷新知识树"
        @click="loadTree()"
      >
        <LoaderCircle v-if="treeLoading" :size="12" class="expand-spin" />
        <span v-else>刷新</span>
      </button>
    </div>

    <p v-if="treeError" class="expand-error">
      <span>{{ treeError }}</span>
      <button type="button" class="expand-error-x" aria-label="关闭" @click="treeError = ''">
        <X :size="11" />
      </button>
    </p>

    <div v-if="hasLineage" class="expand-origin">
      <span class="expand-origin-label">这篇从那来</span>
      <p class="expand-origin-line">
        <CornerDownRight :size="11" />
        <template v-if="parentNode">
          来自
          <button type="button" class="expand-link" :title="parentNode.title" @click="openNode(parentNode.id)">
            《{{ parentNode.title }}》
          </button>
        </template>
        <template v-else>来自《{{ tree?.rootTitle || '父笔记' }}》</template>
      </p>
      <p v-if="currentNode?.question" class="expand-origin-question" :title="currentNode.question">
        分支问题：{{ currentNode.question }}
      </p>
    </div>

    <div v-if="nodes.length" class="expand-tree" role="tree" aria-label="笔记分支">
      <button
        v-for="node in nodes"
        :key="`${node.id}:${node.relPath}`"
        type="button"
        role="treeitem"
        class="expand-node"
        :class="{ 'is-current': node.isCurrent }"
        :style="nodeIndent(node.depth)"
        :aria-current="node.isCurrent ? 'true' : undefined"
        :title="node.question || node.relPath"
        @click="openNode(node.id)"
      >
        <span class="expand-node-dot" aria-hidden="true">
          <CornerDownRight v-if="node.depth > 0" :size="11" />
          <GitBranch v-else :size="11" />
        </span>
        <span class="expand-node-body">
          <span class="expand-node-title">{{ node.title }}</span>
          <span v-if="node.question && !node.isCurrent" class="expand-node-q">{{ node.question }}</span>
        </span>
        <span v-if="node.isCurrent" class="expand-node-now">当前</span>
      </button>
    </div>
    <p v-else-if="!treeLoading" class="expand-hint">
      这篇还没有分支。先让引擎提几个方向，挑一个再展开；生成的是同一文件夹里的新笔记，父笔记正文不会改动。
    </p>

    <p v-if="nodes.length && !treeLoading" class="expand-hint">
      每个分支是一篇独立笔记，父子关系记在笔记里，移动文件也不会丢。
    </p>

    <section v-if="jobVisible && activeJob" class="expand-job" aria-live="polite">
      <div class="expand-job-head">
        <span class="expand-job-title">
          <LoaderCircle v-if="jobRunning" :size="12" class="expand-spin" />
          <Check v-else-if="activeJob.status === 'success'" :size="12" />
          <Square v-else :size="11" />
          {{ activeJob.title }}
        </span>
        <button
          v-if="activeJob.status === 'success'"
          type="button"
          class="expand-link"
          @click="openChild"
        >
          打开子笔记
          <ArrowUpRight :size="11" />
        </button>
        <button
          v-else-if="!jobRunning"
          type="button"
          class="expand-icon-btn"
          aria-label="关闭任务提示"
          title="关闭"
          @click="dismissJob"
        >
          <X :size="11" />
        </button>
      </div>
      <p v-if="jobRunning" class="expand-job-meta">
        {{ activeJob.currentStep || '正在拓展' }} · {{ activeJob.progress }}%
        <button type="button" class="expand-link" :disabled="stopBusy" @click="stopJob">
          {{ stopBusy ? '正在停止…' : '停止' }}
        </button>
      </p>
      <p v-else-if="activeJob.status === 'success'" class="expand-job-meta is-done">
        新笔记已入库，知识树已刷新。
      </p>
      <p v-else-if="activeJob.status === 'error'" class="expand-error">
        {{ activeJob.error || '生成失败，可以稍后重试。' }}
      </p>
      <p v-else class="expand-job-meta">已停止；未完成的笔记不会入库。</p>
    </section>

    <section class="expand-actions">
      <template v-if="!proposals.length">
        <button
          type="button"
          class="expand-primary"
          :disabled="proposalLoading || jobRunning"
          @click="requestProposals"
        >
          <LoaderCircle v-if="proposalLoading" :size="12" class="expand-spin" />
          <Sparkles v-else :size="12" />
          {{ proposalLoading ? '正在读这篇笔记，提方向…' : '让引擎提几个拓展方向' }}
        </button>
        <p class="expand-hint expand-hint-tight">
          只预览方向，不会改动笔记或产生新笔记；你选中一个后才生成。
        </p>
        <p v-if="proposalError" class="expand-error">
          <span>{{ proposalError }}</span>
          <button type="button" class="expand-error-x" aria-label="关闭" @click="proposalError = ''">
            <X :size="11" />
          </button>
        </p>
      </template>

      <template v-else>
        <div class="expand-proposal-head">
          <span>选一个方向展开<small v-if="childCount">（这篇已有 {{ childCount }} 个子分支）</small></span>
          <button type="button" class="expand-icon-btn" :disabled="startBusy" @click="closeProposals">
            收起
          </button>
        </div>
        <div class="expand-proposals" role="radiogroup" aria-label="拓展方向">
          <button
            v-for="(item, index) in proposals"
            :key="item.question"
            type="button"
            role="radio"
            class="expand-proposal"
            :class="{ 'is-selected': selectedIndex === index }"
            :aria-checked="selectedIndex === index"
            :disabled="startBusy"
            @click="chooseBranch(index)"
          >
            <span class="expand-proposal-radio" aria-hidden="true" />
            <span class="expand-proposal-body">
              <b>{{ item.title }}</b>
              <span class="expand-proposal-q">{{ item.question }}</span>
              <span v-if="item.why" class="expand-proposal-why">{{ item.why }}</span>
            </span>
          </button>
        </div>

        <label class="expand-extra-label" for="expandExtra">
          补充要求（可选）
          <textarea
            id="expandExtra"
            v-model="extra"
            rows="2"
            maxlength="2000"
            :disabled="startBusy"
            placeholder="例如：想要能照着做的步骤，多看反例，或只谈某个行业"
          />
        </label>
        <div class="expand-submit-row">
          <button
            type="button"
            class="expand-primary"
            :disabled="!selectedProposal || startBusy || jobRunning"
            @click="startExpand"
          >
            <LoaderCircle v-if="startBusy" :size="12" class="expand-spin" />
            <Sparkles v-else :size="12" />
            {{ startBusy ? '正在开始…' : '生成子笔记' }}
          </button>
          <span class="expand-hint expand-hint-tight">同文件夹新建，父笔记正文不改动</span>
        </div>
        <p v-if="startError" class="expand-error">
          <span>{{ startError }}</span>
          <button type="button" class="expand-error-x" aria-label="关闭" @click="startError = ''">
            <X :size="11" />
          </button>
        </p>
      </template>
    </section>
  </section>
</template>

<style scoped>
.expand-panel {
  display: flex;
  flex-direction: column;
  gap: 12px;
  color: var(--ink-2);
  font-family: var(--sans);
  font-size: 12px;
  line-height: 1.55;
}

.expand-head,
.expand-head-title,
.expand-job-head,
.expand-proposal-head,
.expand-submit-row {
  display: flex;
  align-items: center;
}

.expand-head {
  justify-content: space-between;
  gap: 8px;
}

.expand-head-title {
  gap: 6px;
  color: var(--ink-2);
}

.expand-head-title b {
  color: var(--ink-3);
  font-size: 11px;
  font-weight: 500;
  letter-spacing: 0.06em;
}

.expand-count {
  color: var(--ink-3);
  font-family: var(--mono);
  font-size: 10px;
}

.expand-icon-btn {
  display: inline-flex;
  align-items: center;
  gap: 4px;
  padding: 2px 5px;
  border: 0;
  border-radius: 5px;
  background: transparent;
  color: var(--ink-3);
  font: 400 10.5px/1.5 var(--sans);
  cursor: pointer;
}

.expand-icon-btn:hover:not(:disabled) {
  background: color-mix(in srgb, var(--ink) 6%, transparent);
  color: var(--ink);
}

.expand-icon-btn:disabled {
  opacity: 0.5;
  cursor: default;
}

.expand-origin {
  margin: 0;
  padding: 8px 10px;
  border-left: 2px solid color-mix(in srgb, var(--blue) 42%, transparent);
  background: color-mix(in srgb, var(--ink) 3%, transparent);
  border-radius: 0 6px 6px 0;
}

.expand-origin-label {
  display: block;
  margin-bottom: 3px;
  color: var(--ink-3);
  font-size: 10px;
  letter-spacing: 0.05em;
}

.expand-origin-line {
  display: flex;
  flex-wrap: wrap;
  align-items: baseline;
  gap: 4px;
  margin: 0;
  color: var(--ink-2);
  font-size: 11.5px;
}

.expand-origin-line svg {
  flex: none;
  align-self: center;
  color: var(--ink-3);
}

.expand-origin-question {
  display: -webkit-box;
  margin: 4px 0 0;
  overflow: hidden;
  -webkit-box-orient: vertical;
  -webkit-line-clamp: 2;
  color: var(--ink-3);
  font-size: 11px;
  line-height: 1.5;
}

.expand-tree {
  display: flex;
  flex-direction: column;
  gap: 1px;
}

.expand-node {
  display: flex;
  align-items: flex-start;
  gap: 6px;
  width: 100%;
  padding: 5px 6px;
  border: 0;
  border-radius: 6px;
  background: transparent;
  color: var(--ink-2);
  font: inherit;
  text-align: left;
  cursor: pointer;
}

.expand-node:hover {
  background: color-mix(in srgb, var(--ink) 5%, transparent);
  color: var(--ink);
}

.expand-node.is-current {
  background: color-mix(in srgb, var(--blue) 9%, transparent);
  color: var(--ink);
}

.expand-node-dot {
  display: inline-flex;
  flex: none;
  align-items: center;
  height: 18px;
  color: var(--ink-3);
}

.expand-node.is-current .expand-node-dot {
  color: var(--blue);
}

.expand-node-body {
  display: flex;
  flex: 1 1 auto;
  flex-direction: column;
  min-width: 0;
  gap: 1px;
}

.expand-node-title {
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
  font-size: 12px;
  line-height: 1.5;
}

.expand-node-q {
  display: -webkit-box;
  overflow: hidden;
  -webkit-box-orient: vertical;
  -webkit-line-clamp: 1;
  color: var(--ink-3);
  font-size: 10.5px;
  line-height: 1.45;
}

.expand-node-now {
  flex: none;
  margin-top: 2px;
  color: var(--blue);
  font-size: 10px;
}

.expand-hint {
  margin: 0;
  color: var(--ink-3);
  font-size: 11px;
  line-height: 1.6;
}

.expand-hint-tight {
  font-size: 10.5px;
}

.expand-actions {
  display: flex;
  flex-direction: column;
  gap: 9px;
  padding-top: 12px;
  border-top: 1px solid var(--line);
}

.expand-primary {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  gap: 6px;
  width: fit-content;
  min-height: 28px;
  padding: 0 11px;
  border: 1px solid color-mix(in srgb, var(--blue) 26%, transparent);
  border-radius: 6px;
  background: color-mix(in srgb, var(--blue) 9%, transparent);
  color: var(--blue);
  font: 500 11.5px/1.3 var(--sans);
  cursor: pointer;
}

.expand-primary:hover:not(:disabled) {
  background: color-mix(in srgb, var(--blue) 14%, transparent);
}

.expand-primary:disabled {
  opacity: 0.5;
  cursor: default;
}

.expand-link {
  display: inline-flex;
  align-items: center;
  gap: 2px;
  padding: 0;
  border: 0;
  background: transparent;
  color: var(--blue);
  font: inherit;
  cursor: pointer;
}

.expand-link:hover:not(:disabled) {
  text-decoration: underline;
  text-underline-offset: 3px;
}

.expand-link:disabled {
  opacity: 0.5;
  cursor: default;
}

.expand-proposal-head {
  justify-content: space-between;
  gap: 8px;
  color: var(--ink-2);
  font-size: 11.5px;
}

.expand-proposal-head small {
  margin-left: 4px;
  color: var(--ink-3);
  font-size: 10.5px;
}

.expand-proposals {
  display: flex;
  flex-direction: column;
  gap: 5px;
}

.expand-proposal {
  display: flex;
  align-items: flex-start;
  gap: 8px;
  width: 100%;
  padding: 8px 9px;
  border: 1px solid var(--line);
  border-radius: 7px;
  background: transparent;
  color: var(--ink-2);
  font: inherit;
  text-align: left;
  cursor: pointer;
}

.expand-proposal:hover:not(:disabled) {
  border-color: color-mix(in srgb, var(--blue) 32%, var(--line));
  background: color-mix(in srgb, var(--ink) 3%, transparent);
}

.expand-proposal.is-selected {
  border-color: color-mix(in srgb, var(--blue) 55%, var(--line));
  background: color-mix(in srgb, var(--blue) 8%, transparent);
}

.expand-proposal:disabled {
  opacity: 0.6;
  cursor: default;
}

.expand-proposal-radio {
  flex: none;
  width: 11px;
  height: 11px;
  margin-top: 3px;
  border: 1.5px solid var(--line-2, var(--ink-3));
  border-radius: 50%;
}

.expand-proposal.is-selected .expand-proposal-radio {
  border-color: var(--blue);
  box-shadow: inset 0 0 0 2px var(--paper, transparent);
  background: var(--blue);
}

.expand-proposal-body {
  display: flex;
  flex: 1 1 auto;
  flex-direction: column;
  min-width: 0;
  gap: 2px;
}

.expand-proposal-body b {
  color: var(--ink);
  font-size: 12px;
  font-weight: 600;
  line-height: 1.45;
}

.expand-proposal-q {
  font-size: 11px;
  line-height: 1.5;
}

.expand-proposal-why {
  color: var(--ink-3);
  font-size: 10.5px;
  line-height: 1.5;
}

.expand-extra-label {
  display: flex;
  flex-direction: column;
  gap: 4px;
  color: var(--ink-3);
  font-size: 10.5px;
}

.expand-extra-label textarea {
  box-sizing: border-box;
  width: 100%;
  min-height: 50px;
  padding: 6px 8px;
  border: 1px solid var(--line);
  border-radius: 6px;
  background: transparent;
  color: var(--ink);
  font: 400 11.5px/1.5 var(--sans);
  resize: vertical;
}

.expand-extra-label textarea:focus {
  outline: 2px solid color-mix(in srgb, var(--blue) 35%, transparent);
  outline-offset: -1px;
  border-color: transparent;
}

.expand-submit-row {
  flex-wrap: wrap;
  gap: 8px;
}

.expand-job {
  display: flex;
  flex-direction: column;
  gap: 4px;
  padding: 9px 10px;
  border: 1px solid var(--line);
  border-radius: 7px;
  background: color-mix(in srgb, var(--ink) 2%, transparent);
}

.expand-job-head {
  justify-content: space-between;
  gap: 8px;
}

.expand-job-title {
  display: inline-flex;
  align-items: center;
  gap: 5px;
  min-width: 0;
  overflow: hidden;
  color: var(--ink);
  font-size: 11.5px;
  font-weight: 500;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.expand-job-meta {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 8px;
  margin: 0;
  color: var(--ink-3);
  font-size: 10.5px;
}

.expand-job-meta.is-done {
  color: var(--green, var(--ink-2));
}

.expand-error {
  display: flex;
  align-items: baseline;
  justify-content: space-between;
  gap: 6px;
  margin: 0;
  color: var(--red, var(--ink-2));
  font-size: 10.5px;
  line-height: 1.5;
}

.expand-error-x {
  flex: none;
  display: inline-grid;
  place-items: center;
  padding: 0;
  border: 0;
  background: transparent;
  color: var(--ink-3);
  cursor: pointer;
}

.expand-spin {
  animation: expand-spin 0.9s linear infinite;
}

@keyframes expand-spin {
  to {
    transform: rotate(360deg);
  }
}
</style>
