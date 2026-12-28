<script setup lang="ts">
import { computed, onBeforeUnmount, ref, watch } from 'vue'
import { MoreHorizontal } from 'lucide-vue-next'

import {
  ANNOTATION_COLORS,
  ANNOTATION_STYLES,
  annotationKindLabel,
  normalizeAnnotationColor,
  normalizeAnnotationStyle,
  type AnnotationStyle,
} from '../lib/annotationStyle'
import type { Annotation } from '../types'
import AnnotationBody from './AnnotationBody.vue'

const props = defineProps<{
  annotation: Annotation
  index: number
  time: string
  active: boolean
  editing?: boolean
  draftBody?: string
  draftColor?: string
  draftStyle?: AnnotationStyle
  status?: 'idle' | 'saving' | 'saved' | 'error'
}>()

const emit = defineEmits<{
  select: []
  locate: []
  edit: []
  remove: []
  body: [value: string]
  color: [value: string]
  style: [value: AnnotationStyle]
  finish: []
}>()

const menuOpen = ref(false)
const menuRoot = ref<HTMLElement | null>(null)
const menuStyle = ref<Record<string, string>>({})
const confirmingDelete = ref(false)
const confirmingInlineDelete = ref(false)
const quoteExpanded = ref(false)
let confirmTimer = 0
let inlineConfirmTimer = 0

const isEditing = computed(() => Boolean(props.editing))
const hasBody = computed(() => props.annotation.body.trim().length > 0)
const color = computed(() => normalizeAnnotationColor(
  isEditing.value ? props.draftColor ?? props.annotation.color : props.annotation.color,
))
const style = computed<AnnotationStyle>(() => normalizeAnnotationStyle(
  isEditing.value ? props.draftStyle ?? props.annotation.style : props.annotation.style,
))
const kindLabel = computed(() => annotationKindLabel({ body: props.annotation.body, style: style.value }))
const numberLabel = computed(() => String(props.index + 1).padStart(2, '0'))
const quoteLong = computed(() => props.annotation.quote.length > 46 || props.annotation.quote.includes('\n'))
const bodyEmpty = computed(() => !hasBody.value)

const saveLabel = computed(() => {
  if (props.status === 'saving') return '保存中…'
  if (props.status === 'saved') return '已保存'
  if (props.status === 'error') return '未保存'
  return '自动保存'
})

function onMenuPointerDown(event: PointerEvent): void {
  if (!menuOpen.value) return
  if (menuRoot.value?.contains(event.target as Node)) return
  menuOpen.value = false
}

function closeMenu(): void {
  menuOpen.value = false
}

watch(menuOpen, (open) => {
  if (open) {
    window.addEventListener('pointerdown', onMenuPointerDown, true)
    window.addEventListener('scroll', closeMenu, true)
    window.addEventListener('resize', closeMenu)
  } else {
    window.removeEventListener('pointerdown', onMenuPointerDown, true)
    window.removeEventListener('scroll', closeMenu, true)
    window.removeEventListener('resize', closeMenu)
    confirmingDelete.value = false
  }
})

function toggleMenu(): void {
  if (menuOpen.value) {
    menuOpen.value = false
    return
  }
  const trigger = menuRoot.value?.querySelector<HTMLElement>('.anno-more-btn')
  const rect = trigger?.getBoundingClientRect()
  if (rect) {
    const width = Math.min(148, window.innerWidth - 16)
    const height = 42
    const centered = rect.top - height - 4
    const top = centered >= 8 ? centered : rect.bottom + 4
    const left = Math.max(8, Math.min(rect.right - width, window.innerWidth - width - 8))
    menuStyle.value = {
      left: `${Math.round(left)}px`,
      top: `${Math.round(Math.min(top, window.innerHeight - height - 8))}px`,
      width: `${Math.round(width)}px`,
    }
  }
  menuOpen.value = true
}

function armDelete(): void {
  if (confirmingDelete.value) {
    confirmingDelete.value = false
    menuOpen.value = false
    emit('remove')
    return
  }
  confirmingDelete.value = true
  window.clearTimeout(confirmTimer)
  confirmTimer = window.setTimeout(() => {
    confirmingDelete.value = false
  }, 3000)
}

function armInlineDelete(): void {
  if (confirmingInlineDelete.value) {
    window.clearTimeout(inlineConfirmTimer)
    confirmingInlineDelete.value = false
    emit('remove')
    return
  }
  confirmingInlineDelete.value = true
  window.clearTimeout(inlineConfirmTimer)
  inlineConfirmTimer = window.setTimeout(() => {
    confirmingInlineDelete.value = false
  }, 3000)
}

function handleCardClick(event: MouseEvent): void {
  if (isEditing.value) return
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
  if (isEditing.value) return
  if (event.target !== event.currentTarget) return
  if (event.key !== 'Enter' && event.key !== ' ') return
  event.preventDefault()
  emit('select')
}

onBeforeUnmount(() => {
  window.clearTimeout(confirmTimer)
  window.clearTimeout(inlineConfirmTimer)
  window.removeEventListener('pointerdown', onMenuPointerDown, true)
  window.removeEventListener('scroll', closeMenu, true)
  window.removeEventListener('resize', closeMenu)
})
</script>

<template>
  <article
    class="anno-card anno-rail-card"
    :class="[
      `is-${color}`,
      `is-style-${style}`,
      { 'is-active': active, 'is-editing': isEditing, 'is-bare': bodyEmpty && !isEditing },
    ]"
    :data-anno="annotation.id"
    :aria-current="active ? 'true' : undefined"
    tabindex="0"
    @click="handleCardClick"
    @keydown="handleCardKeydown"
  >
    <div class="anno-card-top">
      <span class="anno-type-label">
        <i class="anno-style-mark" aria-hidden="true" />
        {{ isEditing ? '编辑中' : kindLabel }}
      </span>
      <span class="anno-no">{{ numberLabel }}</span>
    </div>

    <template v-if="isEditing">
      <div class="rail-anno-editor" @click.stop>
        <blockquote class="rail-anno-editor-quote">“{{ annotation.quote }}”</blockquote>
        <textarea
          class="anno-input rail-anno-input"
          :value="draftBody ?? annotation.body"
          rows="3"
          placeholder="写下判断、疑问或补充…"
          aria-label="编辑标注内容"
          @input="$emit('body', ($event.target as HTMLTextAreaElement).value)"
        />
        <div class="rail-anno-editor-controls">
          <div class="anno-control-group">
            <span class="anno-control-label">样式</span>
            <div class="anno-style-switch" role="group" aria-label="标注样式">
              <button
                v-for="item in ANNOTATION_STYLES"
                :key="item.value"
                type="button"
                class="anno-style-option"
                :class="{ 'is-picked': style === item.value }"
                :aria-pressed="style === item.value"
                @click.stop="$emit('style', item.value)"
              >
                {{ item.label }}
              </button>
            </div>
          </div>
          <div class="anno-control-group">
            <span class="anno-control-label">颜色</span>
            <div class="anno-color-row" role="group" aria-label="标注颜色">
              <button
                v-for="item in ANNOTATION_COLORS"
                :key="item.value"
                type="button"
                class="anno-color"
                :class="[`is-${item.value}`, { 'is-picked': color === item.value }]"
                :aria-label="item.label"
                :aria-pressed="color === item.value"
                :title="item.label"
                @click.stop="$emit('color', item.value)"
              />
            </div>
          </div>
        </div>
        <div class="rail-anno-editor-foot">
          <button
            type="button"
            class="anno-text-action is-danger"
            :class="{ 'is-confirm': confirmingInlineDelete }"
            @click.stop="armInlineDelete"
          >
            {{ confirmingInlineDelete ? '确认删除？' : '删除' }}
          </button>
          <span class="anno-save-state" :class="`is-${status || 'idle'}`">{{ saveLabel }}</span>
          <button type="button" class="anno-done-btn" @click.stop="$emit('finish')">完成</button>
        </div>
      </div>
    </template>

    <template v-else>
      <AnnotationBody
        v-if="hasBody"
        :body="annotation.body"
        class="anno-b anno-card-body"
      />
      <div v-if="!hasBody" class="rail-quote-direct" :class="{ 'is-expanded': quoteExpanded }">
        <p class="rail-quote-text">“{{ annotation.quote }}”</p>
        <button
          v-if="quoteLong"
          type="button"
          class="rail-quote-toggle"
          @click.stop="quoteExpanded = !quoteExpanded"
        >
          {{ quoteExpanded ? '收起' : '展开' }}
        </button>
      </div>
      <div v-else class="rail-quote-block">
        <div class="rail-quote-head">
          <span>原文</span>
          <button
            v-if="quoteLong"
            type="button"
            class="rail-quote-toggle"
            @click.stop="quoteExpanded = !quoteExpanded"
          >
            {{ quoteExpanded ? '收起' : '展开' }}
          </button>
        </div>
        <p class="rail-quote-text" :class="{ 'is-clamped': quoteLong && !quoteExpanded }">
          “{{ annotation.quote }}”
        </p>
      </div>

      <div class="anno-card-foot">
        <time class="anno-time">{{ time }}</time>
        <div class="card-actions">
          <button type="button" class="anno-text-action" @click.stop="$emit('locate')">定位</button>
          <button type="button" class="anno-text-action" @click.stop="$emit('edit')">
            {{ hasBody ? '编辑' : '写批注' }}
          </button>
          <div ref="menuRoot" class="anno-card-menu">
            <button
              type="button"
              class="anno-more-btn"
              aria-label="更多操作"
              aria-haspopup="menu"
              :aria-expanded="menuOpen"
              title="更多操作"
              @click.stop="toggleMenu"
            >
              <MoreHorizontal :size="14" />
            </button>
            <div v-if="menuOpen" class="anno-card-menu-pop" :style="menuStyle" role="menu">
              <button
                type="button"
                role="menuitem"
                class="anno-menu-item is-danger"
                :class="{ 'is-confirm': confirmingDelete }"
                @click.stop="armDelete"
              >
                {{ confirmingDelete ? '再点一次确认删除' : '删除标注' }}
              </button>
            </div>
          </div>
        </div>
      </div>
    </template>
  </article>
</template>
