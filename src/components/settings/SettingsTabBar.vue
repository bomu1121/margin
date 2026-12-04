<script setup lang="ts">
import { nextTick } from 'vue'

export interface SettingsTabItem {
  id: string
  label: string
}

const props = defineProps<{
  tabs: SettingsTabItem[]
  modelValue: string
  label?: string
}>()

const emit = defineEmits<{ 'update:modelValue': [value: string] }>()

function select(id: string): void {
  if (id !== props.modelValue) emit('update:modelValue', id)
}

function onKeydown(event: KeyboardEvent, index: number): void {
  let next = index
  if (event.key === 'ArrowRight') next = (index + 1) % props.tabs.length
  else if (event.key === 'ArrowLeft') next = (index - 1 + props.tabs.length) % props.tabs.length
  else if (event.key === 'Home') next = 0
  else if (event.key === 'End') next = props.tabs.length - 1
  else return
  event.preventDefault()
  const target = props.tabs[next]
  if (!target) return
  select(target.id)
  void nextTick(() => document.getElementById(`settings-tab-${target.id}`)?.focus())
}
</script>

<template>
  <div class="settings-tabs" role="tablist" :aria-label="label || '设置子分类'">
    <button
      v-for="(tab, index) in tabs"
      :id="`settings-tab-${tab.id}`"
      :key="tab.id"
      type="button"
      role="tab"
      class="settings-tab"
      :class="{ 'is-active': modelValue === tab.id }"
      :aria-selected="modelValue === tab.id"
      :tabindex="modelValue === tab.id ? 0 : -1"
      @click="select(tab.id)"
      @keydown="onKeydown($event, index)"
    >
      {{ tab.label }}
    </button>
  </div>
</template>
