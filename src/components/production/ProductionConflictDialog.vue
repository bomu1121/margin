<script setup lang="ts">
import { AlertTriangle, Copy, FileWarning, ShieldCheck, X } from 'lucide-vue-next'

import { useModalDialog } from '../../lib/modalDialog'
import type { ProductionConflict } from '../../types'

const props = defineProps<{
  open: boolean
  conflicts: ProductionConflict[]
}>()

const emit = defineEmits<{
  choose: [action: 'keep_both' | 'overwrite' | 'cancel']
}>()

const heading = '这篇笔记在生成后被改过'
const eyebrow = '制作 / 手改冲突'
const overwriteLabel = '覆盖并备份'

const { dialogRef, onDialogKeydown } = useModalDialog({
  open: () => props.open,
  close: () => emit('choose', 'cancel'),
  initialFocus: () => dialogRef.value?.querySelector<HTMLElement>('.prod-wizard-foot .prod-btn') ?? null,
})
</script>

<template>
  <div v-if="open" class="prod-overlay prod-conflict-overlay">
    <div
      ref="dialogRef"
      class="prod-dialog prod-conflict-dialog"
      role="dialog"
      aria-modal="true"
      aria-labelledby="prodConflictTitle"
      tabindex="-1"
      @keydown="onDialogKeydown"
    >
      <header class="prod-dialog-head">
        <div>
          <div class="prod-eyebrow">{{ eyebrow }}</div>
          <h2 id="prodConflictTitle">{{ heading }}</h2>
        </div>
        <button type="button" class="prod-icon-btn" aria-label="关闭" @click="emit('choose', 'cancel')"><X :size="15" /></button>
      </header>

      <div class="prod-conflict-body">
        <div class="prod-conflict-lead">
          <FileWarning :size="18" />
          <p>直接重跑会把新稿写回原笔记，旧正文自动留成手改备份。以下笔记在生成后被改动过：</p>
        </div>

        <div class="prod-conflict-list">
          <div v-for="conflict in conflicts" :key="conflict.noteId" class="prod-conflict-row">
            <b>{{ conflict.title }}</b>
            <span>{{ conflict.notePath }}</span>
            <small>当前 {{ conflict.currentChars }} 字 · 上次生成 {{ conflict.generatedChars }} 字 · revision {{ conflict.generatedRevision }} · {{ conflict.edited ? '生成后手改过' : '未手改' }}</small>
          </div>
        </div>

        <div class="prod-conflict-options">
          <div class="prod-conflict-option">
            <ShieldCheck :size="15" />
            <div>
              <b>{{ overwriteLabel }}</b>
              <span>先把当前手改稿存进 .yebian/versions，再覆盖原笔记；标注可能失效。</span>
            </div>
          </div>
          <div class="prod-conflict-option">
            <Copy :size="15" />
            <div><b>另存为新笔记</b><span>原笔记和标注留在原处；新生成稿另存为一篇独立笔记。</span></div>
          </div>
        </div>

        <p class="prod-warning-line"><AlertTriangle :size="12" /> 默认推荐「覆盖并备份」；只有想把这次结果再留成一篇独立笔记时，才选「另存为新笔记」。</p>
      </div>

      <footer class="prod-wizard-foot">
        <span class="prod-wizard-hint">选择会应用到这次任务里的所有已有笔记。</span>
        <span class="prod-spacer" />
        <button type="button" class="prod-btn" @click="emit('choose', 'cancel')">取消</button>
        <button type="button" class="prod-btn" @click="emit('choose', 'keep_both')">另存为新笔记</button>
        <button type="button" class="prod-btn is-primary" @click="emit('choose', 'overwrite')">{{ overwriteLabel }}</button>
      </footer>
    </div>
  </div>
</template>
