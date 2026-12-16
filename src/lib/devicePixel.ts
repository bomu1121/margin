export function readDevicePixelRatio(): number {
  if (typeof window === 'undefined') return 1
  const ratio = window.devicePixelRatio
  return Number.isFinite(ratio) && ratio > 0 ? ratio : 1
}

export function snapToDevicePixel(value: number, dpr = readDevicePixelRatio()): number {
  if (!Number.isFinite(value)) return 0
  if (!Number.isFinite(dpr) || dpr <= 0) return Math.round(value)
  return Math.round(value * dpr) / dpr
}
