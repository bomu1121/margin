export type AnnotationStyle = 'underline' | 'highlighter'

export interface AnnotationColorOption {
  value: string
  label: string
}

export interface AnnotationStyleOption {
  value: AnnotationStyle
  label: string
}

export const ANNOTATION_COLORS: readonly AnnotationColorOption[] = [
  { value: 'gold', label: '赭石' },
  { value: 'blue', label: '石青' },
  { value: 'rose', label: '陶红' },
  { value: 'green', label: '松绿' },
  { value: 'violet', label: '藤紫' },
  { value: 'teal', label: '黛青' },
]

export const ANNOTATION_STYLES: readonly AnnotationStyleOption[] = [
  { value: 'underline', label: '划线' },
  { value: 'highlighter', label: '荧光笔' },
]

export function normalizeAnnotationColor(value?: string | null): string {
  const next = String(value ?? '').trim()
  return ANNOTATION_COLORS.some((item) => item.value === next) ? next : 'gold'
}

export function annotationColorLabel(value?: string | null): string {
  const normalized = normalizeAnnotationColor(value)
  return ANNOTATION_COLORS.find((item) => item.value === normalized)?.label ?? '赭石'
}

export function normalizeAnnotationStyle(value?: string | null): AnnotationStyle {
  return String(value ?? '').trim() === 'highlighter' ? 'highlighter' : 'underline'
}

export function annotationStyleLabel(value?: string | null): string {
  return normalizeAnnotationStyle(value) === 'highlighter' ? '荧光笔' : '划线'
}

/**
 * Annotation kind first (批注 / 划线), style second. A highlighter is a kind
 * of 划线, never a separate third category.
 */
export function annotationKindLabel(value: { body?: string | null; style?: string | null }): string {
  const hasNote = String(value.body ?? '').trim().length > 0
  const style = normalizeAnnotationStyle(value.style)
  if (hasNote) return `批注 · ${annotationStyleLabel(style)}`
  return style === 'highlighter' ? '划线 · 荧光笔' : '划线'
}

