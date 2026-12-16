import { readDevicePixelRatio, snapToDevicePixel } from './devicePixel.ts'

export const MIN_GRAPH_SCALE = 0.42
export const MAX_GRAPH_SCALE = 2.4
export const GRAPH_WHEEL_ZOOM_RATE = 0.0015

export interface GraphViewState {
  x: number
  y: number
  z: number
}

/** Offset in screen pixels from the center of the graph canvas. */
export interface GraphAnchor {
  x: number
  y: number
}

export function clampGraphScale(scale: number): number {
  if (!Number.isFinite(scale)) return 1
  return Math.min(MAX_GRAPH_SCALE, Math.max(MIN_GRAPH_SCALE, scale))
}

/** The graph HUD shows whole percentages; keep the real scale equal to it. */
export function normalizeGraphScale(scale: number): number {
  return Math.round(clampGraphScale(scale) * 100) / 100
}

export function nextGraphWheelScale(current: number, deltaY: number): number {
  return clampGraphScale(current * Math.exp(-deltaY * GRAPH_WHEEL_ZOOM_RATE))
}

export function zoomGraphAt(
  view: GraphViewState,
  anchor: GraphAnchor,
  nextScale: number,
): GraphViewState {
  const scale = clampGraphScale(nextScale)
  const current = clampGraphScale(view.z)
  const worldX = (anchor.x - view.x) / current
  const worldY = (anchor.y - view.y) / current
  return {
    x: anchor.x - worldX * scale,
    y: anchor.y - worldY * scale,
    z: scale,
  }
}

/**
 * Settles a graph gesture on whole percentages and the physical pixel grid.
 * When an anchor is provided, its world point stays under the cursor.
 */
export function settleGraphView(
  view: GraphViewState,
  anchor?: GraphAnchor,
  dpr = readDevicePixelRatio(),
): GraphViewState {
  const current = clampGraphScale(view.z)
  const scale = normalizeGraphScale(current)
  let x = view.x
  let y = view.y
  if (anchor) {
    const worldX = (anchor.x - x) / current
    const worldY = (anchor.y - y) / current
    x = anchor.x - worldX * scale
    y = anchor.y - worldY * scale
  }
  return {
    x: snapToDevicePixel(x, dpr),
    y: snapToDevicePixel(y, dpr),
    z: scale,
  }
}
