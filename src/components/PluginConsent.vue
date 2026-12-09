<script setup lang="ts">
import { nextTick, onBeforeUnmount, ref, watch } from 'vue'

import { pluginConsent, resolveNoteConsent } from '../stores/pluginConsent'

const denyButton = ref<HTMLButtonElement | null>(null)

watch(
  () => pluginConsent.current,
  async (current) => {
    if (!current) return
    await nextTick()
    denyButton.value?.focus()
  },
)

function onKeydown(event: KeyboardEvent): void {
  if (!pluginConsent.current || event.key !== 'Escape') return
  event.preventDefault()
  event.stopPropagation()
  resolveNoteConsent(false)
}

window.addEventListener('keydown', onKeydown, true)
onBeforeUnmount(() => window.removeEventListener('keydown', onKeydown, true))
</script>

<template>
  <div
    v-if="pluginConsent.current"
    class="confirm-backdrop"
    @click.self="resolveNoteConsent(false)"
  >
    <div
      class="confirm plugin-consent"
      role="dialog"
      aria-modal="true"
      aria-labelledby="plugin-consent-title"
    >
      <p id="plugin-consent-title" class="confirm-title">允许读取另一篇笔记？</p>
      <p>
        「{{ pluginConsent.current.pluginName }}」请求读取笔记
        <b>「{{ pluginConsent.current.noteTitle || pluginConsent.current.noteId }}」</b>，
        而当前打开的不是这一篇。
      </p>
      <p class="confirm-note">
        这是一次性授权，只对本次命令有效；下次读取其他笔记会再次询问，也不会写进插件设置。
        拒绝后插件拿不到这篇笔记的正文。
      </p>
      <div class="confirm-actions">
        <button ref="denyButton" type="button" @click="resolveNoteConsent(false)">拒绝</button>
        <button type="button" @click="resolveNoteConsent(true)">仅允许这一次</button>
      </div>
    </div>
  </div>
</template>
