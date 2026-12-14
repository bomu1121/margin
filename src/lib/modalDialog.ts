import { nextTick, onBeforeUnmount, ref, watch } from 'vue'

interface ModalDialogOptions {
  open: () => boolean
  close: () => void
  canClose?: () => boolean
  initialFocus?: () => HTMLElement | null
}

function focusables(root: HTMLElement): HTMLElement[] {
  return [
    ...root.querySelectorAll<HTMLElement>(
      'a[href], button:not([disabled]), input:not([disabled]), select:not([disabled]), textarea:not([disabled]), [tabindex]:not([tabindex="-1"]), [contenteditable="true"]',
    ),
  ].filter((element) => element.getClientRects().length > 0)
}

export function useModalDialog(options: ModalDialogOptions) {
  const dialogRef = ref<HTMLElement | null>(null)
  let returnFocus: HTMLElement | null = null

  function onDialogKeydown(event: KeyboardEvent): void {
    if (event.key === 'Escape') {
      if (options.canClose && !options.canClose()) return
      event.preventDefault()
      event.stopPropagation()
      options.close()
      return
    }
    if (event.key !== 'Tab') return
    const root = dialogRef.value
    if (!root) return
    const items = focusables(root)
    const first = items[0]
    const last = items[items.length - 1]
    if (!first || !last) return
    if (event.shiftKey) {
      if (document.activeElement === first || document.activeElement === root) {
        event.preventDefault()
        last.focus()
      }
      return
    }
    if (document.activeElement === last || document.activeElement === root) {
      event.preventDefault()
      first.focus()
    }
  }

  watch(
    options.open,
    async (open, previous) => {
      if (open) {
        returnFocus = document.activeElement instanceof HTMLElement ? document.activeElement : null
        await nextTick()
        const target = options.initialFocus?.() ?? dialogRef.value
        target?.focus()
        return
      }
      if (!previous) return
      const target = returnFocus
      returnFocus = null
      await nextTick()
      if (target?.isConnected) target.focus()
    },
    { immediate: true },
  )

  onBeforeUnmount(() => {
    const target = returnFocus
    returnFocus = null
    if (target?.isConnected) target.focus()
  })

  return { dialogRef, onDialogKeydown }
}
