import { reactive, watch } from 'vue'

export type ReadingSize = 'compact' | 'standard' | 'large' | 'xlarge'
export type ReadingLeading = 'tight' | 'normal' | 'loose'
export type ReadingMeasure = 'narrow' | 'balanced' | 'wide'
export type ReadingFont = 'serif' | 'sans'
export type ReadingSelection = 'theme' | 'blue' | 'rose' | 'green' | 'custom'

export const READING_SIZE_OPTIONS: { id: ReadingSize; label: string; scale: number }[] = [
  { id: 'compact', label: '紧凑', scale: 0.94 },
  { id: 'standard', label: '标准', scale: 1 },
  { id: 'large', label: '大', scale: 1.08 },
  { id: 'xlarge', label: '特大', scale: 1.16 },
]

export const READING_LEADING_OPTIONS: { id: ReadingLeading; label: string; value: number }[] = [
  { id: 'tight', label: '紧凑', value: 1.78 },
  { id: 'normal', label: '标准', value: 1.95 },
  { id: 'loose', label: '宽松', value: 2.12 },
]

export const READING_MEASURE_OPTIONS: { id: ReadingMeasure; label: string; value: number }[] = [
  { id: 'narrow', label: '窄', value: 820 },
  { id: 'balanced', label: '适中', value: 980 },
  { id: 'wide', label: '宽', value: 1160 },
]

export const READING_FONT_OPTIONS: { id: ReadingFont; label: string }[] = [
  { id: 'serif', label: '衬线（跟随主题）' },
  { id: 'sans', label: '无衬线' },
]

export const READING_SELECTION_OPTIONS: {
  id: Exclude<ReadingSelection, 'custom'>
  label: string
  color: string
}[] = [
  { id: 'theme', label: '赭石（跟随主题）', color: 'var(--gold)' },
  { id: 'blue', label: '石青', color: 'var(--blue)' },
  { id: 'rose', label: '陶红', color: 'var(--red)' },
  { id: 'green', label: '黛绿', color: 'var(--green)' },
]

export const DEFAULT_SELECTION_COLOR = '#8a5d0c'

const STORAGE_KEY = 'yebian.reading.v1'

function storedChoice<T extends string>(key: string, allowed: readonly T[], fallback: T): T {
  try {
    const value = JSON.parse(window.localStorage.getItem(STORAGE_KEY) || '{}') as Record<string, unknown>
    const candidate = value[key]
    return typeof candidate === 'string' && (allowed as readonly string[]).includes(candidate)
      ? (candidate as T)
      : fallback
  } catch {
    return fallback
  }
}

function storedColor(key: string, fallback: string): string {
  try {
    const value = JSON.parse(window.localStorage.getItem(STORAGE_KEY) || '{}') as Record<string, unknown>
    const candidate = value[key]
    return typeof candidate === 'string' && /^#[0-9a-f]{6}$/i.test(candidate) ? candidate : fallback
  } catch {
    return fallback
  }
}

export const reading = reactive({
  size: storedChoice('size', READING_SIZE_OPTIONS.map((item) => item.id), 'standard'),
  leading: storedChoice('leading', READING_LEADING_OPTIONS.map((item) => item.id), 'normal'),
  measure: storedChoice('measure', READING_MEASURE_OPTIONS.map((item) => item.id), 'wide'),
  font: storedChoice('font', READING_FONT_OPTIONS.map((item) => item.id), 'serif'),
  selection: storedChoice(
    'selection',
    [...READING_SELECTION_OPTIONS.map((item) => item.id), 'custom'] as const,
    'theme' as ReadingSelection,
  ),
  selectionColor: storedColor('selectionColor', DEFAULT_SELECTION_COLOR),
})

export function readingScale(): number {
  return READING_SIZE_OPTIONS.find((item) => item.id === reading.size)?.scale ?? 1
}

export function readingLeading(): number {
  return READING_LEADING_OPTIONS.find((item) => item.id === reading.leading)?.value ?? 1.95
}

export function readingMeasure(): number {
  return READING_MEASURE_OPTIONS.find((item) => item.id === reading.measure)?.value ?? 1160
}

function applyReading(): void {
  const root = document.documentElement
  root.style.setProperty('--reading-scale', String(readingScale()))
  root.style.setProperty('--reading-leading', String(readingLeading()))
  root.style.setProperty('--reading-measure', `${readingMeasure()}px`)
  root.style.setProperty('--reading-font', reading.font === 'sans' ? 'var(--sans)' : 'var(--serif)')
  const selectionColor = reading.selection === 'custom'
    ? reading.selectionColor
    : READING_SELECTION_OPTIONS.find((item) => item.id === reading.selection)?.color ?? 'var(--gold)'
  root.style.setProperty('--reader-selection', selectionColor)
}

function persist(): void {
  window.localStorage.setItem(STORAGE_KEY, JSON.stringify(reading))
}

export function resetReading(): void {
  reading.size = 'standard'
  reading.leading = 'normal'
  reading.measure = 'wide'
  reading.font = 'serif'
  reading.selection = 'theme'
  reading.selectionColor = DEFAULT_SELECTION_COLOR
}

watch(reading, () => {
  applyReading()
  persist()
}, { deep: true })

applyReading()
