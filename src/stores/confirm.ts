import { reactive } from 'vue'

export interface ConfirmRequest {
  title: string
  detail?: string
  confirmLabel?: string
  cancelLabel?: string
  tone?: 'default' | 'danger'
}

interface ConfirmState extends ConfirmRequest {
  open: boolean
}

export const confirmState = reactive<ConfirmState>({
  open: false,
  title: '',
  detail: '',
  confirmLabel: '确认',
  cancelLabel: '取消',
  tone: 'default',
})

let resolver: ((ok: boolean) => void) | null = null

export function confirmAction(request: ConfirmRequest | string): Promise<boolean> {
  const next = typeof request === 'string' ? { title: request } : request
  if (resolver) {
    resolver(false)
    resolver = null
  }
  Object.assign(confirmState, {
    open: true,
    title: next.title,
    detail: next.detail ?? '',
    confirmLabel: next.confirmLabel ?? '确认',
    cancelLabel: next.cancelLabel ?? '取消',
    tone: next.tone ?? 'default',
  })
  return new Promise<boolean>((resolve) => {
    resolver = resolve
  })
}

export function settleConfirm(ok: boolean): void {
  if (!confirmState.open) return
  confirmState.open = false
  const resolve = resolver
  resolver = null
  resolve?.(ok)
}
