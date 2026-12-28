<script setup lang="ts">
import { computed, onBeforeUnmount, ref } from 'vue'
import { Trash2, X } from 'lucide-vue-next'

import {
  ANNOTATION_COLORS,
  ANNOTATION_STYLES,
  type AnnotationStyle,
} from '../lib/annotationStyle'

const props = defineProps<{
  quote: string
  color: string
  body: string
  style?: AnnotationStyle
  label?: string
  deletable?: boolean
  status?: 'idle' | 'saving' | 'saved' | 'error'
}>()

const emit = defineEmits<{
  color: [value: string]
  style: [value: AnnotationStyle]
  body: [value: string]
  cancel: []
  delete: []
}>()

const currentStyle = computed<AnnotationStyle>(() => props.style === 'highlighter' ? 'highlighter' : 'underline')

const saveLabel = computed(() => {
  if (props.status === 'saving') return '保存中…'
  if (props.status === 'saved') return '已保存'
  if (props.status === 'error') return '未保存'
  return '自动保存'
})

const confirmingDelete = ref(false)
let confirmTimer = 0

function armDelete(): void {
  confirmingDelete.value = true
  window.clearTimeout(confirmTimer)
  confirmTimer = window.setTimeout(() => {
    confirmingDelete.value = false
  }, 4000)
}

function confirmDelete(): void {
  window.clearTimeout(confirmTimer)
  confirmingDelete.value = false
  emit('delete')
}

onBeforeUnmount(() => window.clearTimeout(confirmTimer))
</script>

<template>
  <div class="anno-composer" :class="[`is-${color}`, `is-style-${currentStyle}`]">
    <div class="anno-composer-head">
      <span class="anno-composer-label">
        <span class="anno-composer-accent" aria-hidden="true"></span>
        <span>{{ label || '标注' }}</span>
      </span>
      <span class="anno-composer-escape" aria-hidden="true">Esc</span>
      <button type="button" class="anno-composer-close" title="关闭（自动保存）" aria-label="关闭标注" @click="$emit('cancel')">
        <X :size="14" />
      </button>
    </div>
    <blockquote class="anno-composer-q" :title="quote">“{{ quote }}”</blockquote>
    <textarea
      class="anno-input"
      :value="body"
      rows="3"
      placeholder="写下判断、疑问或补充…"
      aria-label="标注内容"
      @input="$emit('body', ($event.target as HTMLTextAreaElement).value)"
      @keydown.esc.prevent="$emit('cancel')"
    />
    <div class="anno-composer-controls">
      <div class="anno-control-group">
        <span class="anno-control-label">样式</span>
        <div class="anno-style-switch" role="group" aria-label="标注样式">
          <button
            v-for="item in ANNOTATION_STYLES"
            :key="item.value"
            type="button"
            class="anno-style-option"
            :class="{ 'is-picked': currentStyle === item.value }"
            :aria-pressed="currentStyle === item.value"
            @click="$emit('style', item.value)"
          >
            {{ item.label }}
          </button>
        </div>
      </div>
      <div class="anno-control-group">
        <span class="anno-control-label">颜色</span>
        <div class="anno-color-row anno-colors" role="group" aria-label="标注颜色">
          <button
            v-for="item in ANNOTATION_COLORS"
            :key="item.value"
            type="button"
            class="anno-color"
            :class="[`is-${item.value}`, { 'is-picked': color === item.value }]"
            :aria-label="item.label"
            :aria-pressed="color === item.value"
            :title="item.label"
            @click="$emit('color', item.value)"
          />
        </div>
      </div>
    </div>
    <div class="anno-composer-foot">
      <button
        type="button"
        class="anno-composer-del"
        :class="{ 'is-confirm': confirmingDelete, 'is-hidden-slot': !deletable }"
        :disabled="!deletable"
        :aria-hidden="deletable ? undefined : 'true'"
        :tabindex="deletable ? undefined : -1"
        :title="confirmingDelete ? '再点一次确认删除' : '删除这条批注'"
        @click="confirmingDelete ? confirmDelete() : armDelete()"
      >
        <Trash2 :size="11" />
        {{ confirmingDelete ? '确认删除？' : '删除' }}
      </button>
      <span class="anno-composer-actions" aria-live="polite">
        <span class="anno-save-state" :class="`is-${status || 'idle'}`">{{ saveLabel }}</span>
      </span>
    </div>
  </div>
</template>
