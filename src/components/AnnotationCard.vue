<script setup lang="ts">
import { onBeforeUnmount, ref } from 'vue'
import { Pencil, Trash2 } from 'lucide-vue-next'

import type { Annotation } from '../types'

defineProps<{
  annotation: Annotation
  index: number
  time: string
  active: boolean
  preview: boolean
}>()

const emit = defineEmits<{
  select: []
  edit: []
  remove: []
  preview: []
  unpreview: []
}>()

const confirmingDelete = ref(false)
let confirmTimer = 0

function handleCardClick(event: MouseEvent): void {
  const selection = window.getSelection()
  if (
    selection &&
    !selection.isCollapsed &&
    selection.anchorNode &&
    event.currentTarget instanceof Node &&
    event.currentTarget.contains(selection.anchorNode)
  ) {
    return
  }
  emit('select')
}

function handleCardKeydown(event: KeyboardEvent): void {
  if (event.target !== event.currentTarget) return
  if (event.key !== 'Enter' && event.key !== ' ') return
  event.preventDefault()
  emit('select')
}

function armDelete(): void {
  confirmingDelete.value = true
  window.clearTimeout(confirmTimer)
  confirmTimer = window.setTimeout(() => {
    confirmingDelete.value = false
  }, 4000)
}

function cancelDelete(): void {
  window.clearTimeout(confirmTimer)
  confirmingDelete.value = false
}

function confirmDelete(): void {
  window.clearTimeout(confirmTimer)
  confirmingDelete.value = false
  emit('remove')
}

onBeforeUnmount(() => window.clearTimeout(confirmTimer))
</script>

<template>
  <article
    class="anno anno-margin-note"
    :class="[`is-${annotation.color || 'gold'}`, { 'is-active': active, 'is-hover': preview }]"
    :data-anno="annotation.id"
    :aria-current="active ? 'true' : undefined"
    :aria-label="`第 ${index + 1} 条批注，点击定位原文`"
    tabindex="0"
    @click="handleCardClick"
    @keydown="handleCardKeydown"
    @mouseenter="$emit('preview')"
    @mouseleave="$emit('unpreview')"
  >
    <div class="anno-margin-head">
      <span class="anno-n">{{ String(index + 1).padStart(2, '0') }}</span>
      <time class="anno-time">{{ time }}</time>
    </div>
    <p class="anno-b">{{ annotation.body }}</p>
    <div class="anno-quote">
      <span class="anno-quote-label">所标原文</span>
      <span class="anno-q">{{ annotation.quote }}</span>
    </div>
    <div class="anno-foot">
      <template v-if="confirmingDelete">
        <span class="anno-confirm-q">删除这条批注？</span>
        <span class="anno-actions" aria-live="polite">
          <button type="button" @click.stop="cancelDelete">取消</button>
          <button type="button" class="danger is-confirm" @click.stop="confirmDelete">确认</button>
        </span>
      </template>
      <template v-else>
        <span class="anno-actions">
          <button type="button" class="anno-edit" title="编辑批注" @click.stop="$emit('edit')">
            <Pencil :size="12" />编辑
          </button>
          <button type="button" class="danger" title="删除批注" @click.stop="armDelete">
            <Trash2 :size="12" />删除
          </button>
        </span>
      </template>
    </div>
  </article>
</template>
