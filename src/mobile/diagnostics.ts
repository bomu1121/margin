import { reactive } from 'vue'

export type DiagnosticLevel = 'info' | 'warn' | 'error'

export interface DiagnosticEntry {
  id: string
  at: number
  level: DiagnosticLevel
  scope: string
  message: string
  detail: string
}

const STORAGE_KEY = 'wensu.mobile.diagnostics.v1'
const MAX_ENTRIES = 240

// Chromium reports a ResizeObserver loop as a window error even though the
// browser retries the layout on the next frame and nothing actually failed.
// Recording it as an error floods diagnostics and hides real sync failures.
function isBenignLayoutNotice(message: string): boolean {
  return /^ResizeObserver loop (completed with undelivered notifications|limit exceeded)\b/i
    .test(message.trim())
}

function readStoredEntries(): DiagnosticEntry[] {
  try {
    const parsed = JSON.parse(localStorage.getItem(STORAGE_KEY) || '[]') as unknown
    if (!Array.isArray(parsed)) return []
    return parsed.filter((entry): entry is DiagnosticEntry => {
      if (!entry || typeof entry !== 'object') return false
      const value = entry as Partial<DiagnosticEntry>
      return typeof value.id === 'string'
        && typeof value.at === 'number'
        && typeof value.scope === 'string'
        && typeof value.message === 'string'
        && !isBenignLayoutNotice(value.message)
    }).slice(-MAX_ENTRIES)
  } catch {
    return []
  }
}

export const diagnosticState = reactive({
  entries: readStoredEntries(),
})

function redact(value: string): string {
  return value
    .replace(/(Bearer\s+)[A-Za-z0-9._~+/=-]+/gi, '$1[redacted]')
    .replace(
      /((?:device[_-]?token|access[_-]?token|refresh[_-]?token|token|authorization|api[_-]?key|password|secret|pairing[_-]?code|code)=)[^&\s]+/gi,
      '$1[redacted]',
    )
    .replace(
      /("(?:deviceToken|device_token|access_token|refresh_token|token|authorization|cookie|password|secret|api_key|apiKey|pairingCode|pairing_code|code)"\s*:\s*")[^"]*(")/gi,
      '$1[redacted]$2',
    )
}

function sensitiveKey(key: string): boolean {
  const normalized = key.replace(/[^a-z0-9]/gi, '').toLowerCase()
  return normalized === 'token'
    || normalized.endsWith('token')
    || normalized === 'authorization'
    || normalized === 'cookie'
    || normalized === 'setcookie'
    || normalized === 'password'
    || normalized.endsWith('password')
    || normalized === 'secret'
    || normalized.endsWith('secret')
    || normalized === 'apikey'
    || normalized === 'xapikey'
    || normalized === 'code'
    || normalized === 'pairingcode'
}

function sanitizeValue(value: unknown, seen: WeakSet<object>, depth: number): unknown {
  if (value === null || value === undefined) return value
  if (typeof value === 'string') return redact(value.slice(0, 1600))
  if (typeof value !== 'object') return value
  if (depth >= 6) return '[truncated]'
  if (seen.has(value)) return '[circular]'
  seen.add(value)
  if (Array.isArray(value)) {
    return value.slice(0, 100).map((item) => sanitizeValue(item, seen, depth + 1))
  }
  const result: Record<string, unknown> = {}
  for (const [key, item] of Object.entries(value).slice(0, 80)) {
    result[key] = sensitiveKey(key)
      ? '[redacted]'
      : sanitizeValue(item, seen, depth + 1)
  }
  return result
}

function detailText(detail: unknown): string {
  if (detail === undefined || detail === null || detail === '') return ''
  let text = ''
  if (detail instanceof Error) {
    text = [
      `${detail.name}: ${detail.message}`,
      detail.stack || '',
    ].filter(Boolean).join('\n')
  } else if (typeof detail === 'string') {
    text = detail
  } else {
    try {
      text = JSON.stringify(sanitizeValue(detail, new WeakSet<object>(), 0))
    } catch {
      text = String(detail)
    }
  }
  return redact(text).slice(0, 1600)
}

function persist(): void {
  try {
    localStorage.setItem(STORAGE_KEY, JSON.stringify(diagnosticState.entries))
  } catch {
    // Diagnostics must never break the reader when storage is unavailable.
  }
}

export function logDiagnostic(
  scope: string,
  message: string,
  level: DiagnosticLevel = 'info',
  detail?: unknown,
): void {
  const entry: DiagnosticEntry = {
    id: crypto.randomUUID(),
    at: Date.now(),
    level,
    scope,
    message: redact(message),
    detail: detailText(detail),
  }
  diagnosticState.entries.push(entry)
  if (diagnosticState.entries.length > MAX_ENTRIES) {
    diagnosticState.entries.splice(0, diagnosticState.entries.length - MAX_ENTRIES)
  }
  persist()
  const consoleMethod = level === 'error'
    ? console.error
    : level === 'warn'
      ? console.warn
      : console.info
  consoleMethod(`[文溯 ${scope}] ${entry.message}`, entry.detail)
}

export function logDiagnosticError(scope: string, error: unknown, context = ''): void {
  const message = error instanceof Error ? error.message : String(error)
  logDiagnostic(scope, context ? `${context}：${message}` : message, 'error', error)
}

export function clearDiagnostics(): void {
  diagnosticState.entries.splice(0)
  try {
    localStorage.removeItem(STORAGE_KEY)
  } catch {
    // Keep the in-memory log usable even if persistent storage is unavailable.
  }
}

export function diagnosticsText(): string {
  return diagnosticState.entries.map((entry) => {
    const time = new Date(entry.at).toISOString()
    const detail = entry.detail ? `\n${entry.detail}` : ''
    return `${time} [${entry.level}] [${entry.scope}] ${entry.message}${detail}`
  }).join('\n')
}

let globalHandlersInstalled = false

export function installGlobalDiagnostics(): void {
  if (globalHandlersInstalled) return
  globalHandlersInstalled = true
  window.addEventListener('error', (event) => {
    if (isBenignLayoutNotice(event.message || '')) return
    logDiagnostic('页面异常', event.message || '未知页面异常', 'error', {
      source: event.filename,
      line: event.lineno,
      column: event.colno,
      error: event.error,
    })
  })
  window.addEventListener('unhandledrejection', (event) => {
    logDiagnosticError('未处理异常', event.reason)
  })
}
