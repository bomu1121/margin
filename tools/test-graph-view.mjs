// Run: node --experimental-strip-types --test tools/test-graph-view.mjs
import assert from 'node:assert/strict'
import test from 'node:test'

import {
  MAX_GRAPH_SCALE,
  MIN_GRAPH_SCALE,
  nextGraphWheelScale,
  normalizeGraphScale,
  settleGraphView,
  zoomGraphAt,
} from '../src/lib/graphView.ts'

test('graph scale clamps to supported bounds and whole percentages', () => {
  assert.equal(normalizeGraphScale(0.1), MIN_GRAPH_SCALE)
  assert.equal(normalizeGraphScale(5), MAX_GRAPH_SCALE)
  assert.equal(normalizeGraphScale(Number.NaN), 1)
  assert.equal(normalizeGraphScale(0.994), 0.99)
  assert.equal(normalizeGraphScale(1.016), 1.02)
  for (let step = 0; step < 20; step += 1) {
    let scale = 1
    for (let index = 0; index < step; index += 1) scale += 0.12
    assert.equal(normalizeGraphScale(scale), normalizeGraphScale(1 + step * 0.12))
  }
})

test('wheel scaling is monotonic and stays inside graph bounds', () => {
  assert.ok(nextGraphWheelScale(1, -160) > 1)
  assert.ok(nextGraphWheelScale(1, 160) < 1)
  assert.equal(nextGraphWheelScale(2.4, -10000), MAX_GRAPH_SCALE)
  assert.equal(nextGraphWheelScale(0.42, 10000), MIN_GRAPH_SCALE)
})

test('zooming around a pointer keeps the graph point under the cursor', () => {
  const view = { x: 16, y: -24, z: 1.1 }
  const anchor = { x: 140, y: -70 }
  const before = {
    x: (anchor.x - view.x) / view.z,
    y: (anchor.y - view.y) / view.z,
  }
  const next = zoomGraphAt(view, anchor, 1.53)
  assert.equal(next.z, 1.53)
  assert.equal((anchor.x - next.x) / next.z, before.x)
  assert.equal((anchor.y - next.y) / next.z, before.y)
})

test('settling rounds zoom to 1% and snaps pan to physical pixels', () => {
  const view = { x: 12.37, y: -8.63, z: 1.278 }
  const settled = settleGraphView(view, undefined, 1.25)
  assert.equal(settled.z, 1.28)
  assert.ok(Number.isInteger(settled.x * 1.25))
  assert.ok(Number.isInteger(settled.y * 1.25))
  assert.equal(settleGraphView(view, undefined, 1.5).z, 1.28)
})

test('settling with a wheel anchor preserves the pointer world point', () => {
  const view = { x: 41.234, y: -19.876, z: 1.27125 }
  const anchor = { x: 80, y: -60 }
  const before = {
    x: (anchor.x - view.x) / view.z,
    y: (anchor.y - view.y) / view.z,
  }
  const settled = settleGraphView(view, anchor, 1.25)
  assert.equal(settled.z, 1.27)
  assert.ok(Number.isInteger(settled.x * 1.25))
  assert.ok(Number.isInteger(settled.y * 1.25))
  assert.ok(Math.abs((anchor.x - settled.x) / settled.z - before.x) < 0.5 / 1.25 / settled.z)
  assert.ok(Math.abs((anchor.y - settled.y) / settled.z - before.y) < 0.5 / 1.25 / settled.z)
})
