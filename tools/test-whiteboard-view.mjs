// Run: node --experimental-strip-types --test tools/test-whiteboard-view.mjs
import assert from 'node:assert/strict'
import test from 'node:test'

import {
  MAX_VIEW_SCALE,
  MIN_VIEW_SCALE,
  nextWheelScale,
  normalizeViewScale,
  settleViewAt,
  snapToDevicePixel,
  zoomViewAt,
} from '../src/lib/whiteboardView.ts'

test('zoom scale clamps to the supported range and the displayed percent', () => {
  assert.equal(normalizeViewScale(0.1), MIN_VIEW_SCALE)
  assert.equal(normalizeViewScale(4), MAX_VIEW_SCALE)
  assert.equal(normalizeViewScale(Number.NaN), 1)
  assert.equal(normalizeViewScale(0.997), 1)
  assert.equal(normalizeViewScale(1.136), 1.14)
  assert.equal(normalizeViewScale(1.0999999999999999), 1.1)
  for (let step = 0; step < 20; step += 1) {
    let scale = 1
    for (let index = 0; index < step; index += 1) scale += 0.1
    assert.equal(normalizeViewScale(scale), normalizeViewScale(1 + step * 0.1))
  }
})

test('wheel zoom is monotonic and inside bounds', () => {
  const zoomIn = nextWheelScale(1, -160)
  assert.ok(zoomIn > 1 && zoomIn <= MAX_VIEW_SCALE)
  assert.ok(nextWheelScale(1, 160) < 1)
  assert.equal(nextWheelScale(2, -10000), MAX_VIEW_SCALE)
  assert.equal(nextWheelScale(0.4, 10000), MIN_VIEW_SCALE)
})

test('device pixel snapping lands on the physical pixel grid', () => {
  assert.equal(snapToDevicePixel(117.4000244140625, 1), 117)
  assert.equal(snapToDevicePixel(117.4000244140625, 1.25), 117.6)
  assert.ok(Number.isInteger(snapToDevicePixel(80.37, 1.25) * 1.25))
  assert.ok(Number.isInteger(snapToDevicePixel(80.63, 1.5) * 1.5))
  assert.equal(snapToDevicePixel(Number.NaN, 1), 0)
})

test('zoomViewAt keeps the world point under the cursor fixed', () => {
  const view = { x: 80, y: 80, scale: 1 }
  const px = 300
  const py = 200
  const before = { x: (px - view.x) / view.scale, y: (py - view.y) / view.scale }
  const next = zoomViewAt(view, px, py, 1.25)
  assert.equal(next.scale, 1.25)
  assert.equal((px - next.x) / next.scale, before.x)
  assert.equal((py - next.y) / next.scale, before.y)
})

test('settleViewAt rounds to whole percentages without moving the zoom anchor', () => {
  const anchor = { px: 360, py: 220 }
  const current = zoomViewAt({ x: 80, y: 80, scale: 1 }, anchor.px, anchor.py, nextWheelScale(1, -160))
  const worldBefore = {
    x: (anchor.px - current.x) / current.scale,
    y: (anchor.py - current.y) / current.scale,
  }
  const settled = settleViewAt(current, anchor, 1.25)
  assert.ok(Number.isInteger(settled.scale * 100))
  assert.ok(Number.isInteger(settled.x * 1.25))
  assert.ok(Number.isInteger(settled.y * 1.25))
  assert.ok(Math.abs((anchor.px - settled.x) / settled.scale - worldBefore.x) < 0.5 / 1.25 / settled.scale)
  assert.ok(Math.abs((anchor.py - settled.y) / settled.scale - worldBefore.y) < 0.5 / 1.25 / settled.scale)
})
