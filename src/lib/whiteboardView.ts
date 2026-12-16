import {
  readDevicePixelRatio,
  snapToDevicePixel,
} from './devicePixel.ts'

export { readDevicePixelRatio, snapToDevicePixel } from './devicePixel.ts'

export const MIN_VIEW_SCALE = 0.4
export const MAX_VIEW_SCALE = 2
export const WHEEL_ZOOM_RATE = 0.0015

export interface WhiteboardView {
  x: number
  y: number
  scale: number
}

export interface ViewAnchor {
  px: number
  py: number
}

export function clampViewScale(scale: number): number {
  if (!Number.isFinite(scale)) return 1
  return Math.min(MAX_VIEW_SCALE, Math.max(MIN_VIEW_SCALE, scale))
}

/** The pill shows whole percentages; keep the real scale equal to the shown value. */
export function normalizeViewScale(scale: number): number {
  return Math.round(clampViewScale(scale) * 100) / 100
}

export function nextWheelScale(current: number, deltaY: number): number {
  return clampViewScale(current * Math.exp(-deltaY * WHEEL_ZOOM_RATE))
}

export function zoomViewAt(
  view: WhiteboardView,
  px: number,
  py: number,
  nextScale: number,
): WhiteboardView {
  const scale = clampViewScale(nextScale)
  const safeCurrent = clampViewScale(view.scale)
  const worldX = (px - view.x) / safeCurrent
  const worldY = (py - view.y) / safeCurrent
  return {
    x: px - worldX * scale,
    y: py - worldY * scale,
    scale,
  }
}

/**
 * Settles an interaction on the displayed 1% zoom grid and a physical pixel
 * offset. When zooming, the world point under the pointer stays fixed.
 */
export function settleViewAt(
  view: WhiteboardView,
  anchor?: ViewAnchor,
  dpr = readDevicePixelRatio(),
): WhiteboardView {
  const scale = normalizeViewScale(view.scale)
  const safeCurrent = clampViewScale(view.scale)
  let x = view.x
  let y = view.y
  if (anchor) {
    const worldX = (anchor.px - x) / safeCurrent
    const worldY = (anchor.py - y) / safeCurrent
    x = anchor.px - worldX * scale
    y = anchor.py - worldY * scale
  }
  return {
    x: snapToDevicePixel(x, dpr),
    y: snapToDevicePixel(y, dpr),
    scale,
  }
}
