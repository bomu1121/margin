<script setup lang="ts">
import { onBeforeUnmount, ref } from 'vue'
import { Trash2, X } from 'lucide-vue-next'

defineProps<{
  quote: string
  color: string
  body: string
  label?: string
  deletable?: boolean
}>()

const emit = defineEmits<{
  color: [value: string]
  body: [value: string]
  save: []
  cancel: []
  delete: []
}>()

const colors = [
  { value: 'gold', label: '赭石' },
  { value: 'blue', label: '石青' },
  { value: 'rose', label: '陶红' },
]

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
  <div class="anno-composer" :class="`is-${color}`">
    <button type="button" class="anno-composer-close" title="取消标注（Esc）" aria-label="取消标注" @click="$emit('cancel')">
      <X :size="12" />
    </button>
    <p class="anno-composer-q" :title="quote">“{{ quote }}”</p>
    <input
      class="anno-input"
      :value="body"
      placeholder="写一句为什么，可留空"
      aria-label="标注内容"
      @input="$emit('body', ($event.target as HTMLInputElement).value)"
      @keydown.enter.prevent="$emit('save')"
      @keydown.esc.prevent="$emit('cancel')"
    />
    <div class="anno-composer-foot">
      <span class="anno-colors" role="group" aria-label="标注颜色">
        <button
          v-for="item in colors"
          :key="item.value"
          type="button"
          class="anno-color"
          :class="[`is-${item.value}`, { 'is-picked': color === item.value }]"
          :aria-label="item.label"
          :aria-pressed="color === item.value"
          :title="item.label"
          @click="$emit('color', item.value)"
        />
      </span>
      <button
        v-if="deletable"
        type="button"
        class="anno-composer-del"
        :class="{ 'is-confirm': confirmingDelete }"
        :title="confirmingDelete ? '再点一次确认删除' : '删除这条批注'"
        @click="confirmingDelete ? confirmDelete() : armDelete()"
      >
        <Trash2 :size="11" />
        {{ confirmingDelete ? '确认删除？' : '删除' }}
      </button>
      <span class="anno-composer-actions">
        <button type="button" class="save" title="保存标注（Enter）" @click="$emit('save')">保存</button>
      </span>
    </div>
  </div>
</template>
