<script setup lang="ts">
import { nextTick, ref, watch } from 'vue'
import { AlertTriangle, CircleHelp } from 'lucide-vue-next'

import { confirmState, settleConfirm } from '../stores/confirm'

const dialogRef = ref<HTMLElement | null>(null)
const cancelRef = ref<HTMLButtonElement | null>(null)
let returnFocus: HTMLElement | null = null

function focusables(): HTMLElement[] {
  const root = dialogRef.value
  if (!root) return []
  return [...root.querySelectorAll<HTMLElement>('button:not([disabled]), [tabindex="0"]')].filter(
    (element) => element.getClientRects().length > 0,
  )
}

function onKeydown(event: KeyboardEvent): void {
  if (event.key === 'Escape') {
    event.preventDefault()
    settleConfirm(false)
    return
  }
  if (event.key !== 'Tab') return
  const items = focusables()
  const first = items[0]
  const last = items[items.length - 1]
  if (!first || !last) return
  if (event.shiftKey && document.activeElement === first) {
    event.preventDefault()
    last.focus()
  } else if (!event.shiftKey && document.activeElement === last) {
    event.preventDefault()
    first.focus()
  }
}

watch(
  () => confirmState.open,
  async (open, previous) => {
    if (open) {
      returnFocus = document.activeElement instanceof HTMLElement ? document.activeElement : null
      await nextTick()
      cancelRef.value?.focus()
      return
    }
    if (!previous) return
    const target = returnFocus
    returnFocus = null
    await nextTick()
    if (target?.isConnected) target.focus()
  },
)
</script>

<template>
  <Teleport to="body">
    <div v-if="confirmState.open" class="confirm-backdrop" @click.self="settleConfirm(false)">
      <div
        ref="dialogRef"
        class="confirm"
        role="alertdialog"
        aria-modal="true"
        aria-labelledby="app-confirm-title"
        :aria-describedby="confirmState.detail ? 'app-confirm-detail' : undefined"
        tabindex="-1"
        @keydown="onKeydown"
      >
        <div class="dialog-icon" :class="{ danger: confirmState.tone === 'danger' }">
          <AlertTriangle v-if="confirmState.tone === 'danger'" :size="18" :stroke-width="1.7" />
          <CircleHelp v-else :size="18" :stroke-width="1.7" />
        </div>
        <p id="app-confirm-title" class="confirm-title">{{ confirmState.title }}</p>
        <p v-if="confirmState.detail" id="app-confirm-detail" class="confirm-note">
          {{ confirmState.detail }}
        </p>
        <div class="confirm-actions">
          <button ref="cancelRef" type="button" class="cancel" @click="settleConfirm(false)">
            {{ confirmState.cancelLabel }}
          </button>
          <button
            type="button"
            :class="confirmState.tone === 'danger' ? 'danger' : 'primary'"
            @click="settleConfirm(true)"
          >
            {{ confirmState.confirmLabel }}
          </button>
        </div>
      </div>
    </div>
  </Teleport>
</template>
