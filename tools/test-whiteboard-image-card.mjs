// Run: node --experimental-strip-types --test tools/test-whiteboard-image-card.mjs
import assert from 'node:assert/strict'
import test from 'node:test'

import {
  IMAGE_CARD_MAX_H,
  IMAGE_CARD_MAX_W,
  IMAGE_FRAME_MAX_H,
  IMAGE_FRAME_MAX_W,
  IMAGE_FRAME_MIN_H,
  IMAGE_FRAME_MIN_W,
  clampImageFrame,
  fitImageFrame,
  imageCardSize,
  imageFrameSize,
} from '../src/lib/imageCard.ts'

function assertRatio(width, height, aspect, tolerance = 1e-9) {
  assert.ok(
    Math.abs(width / height - aspect) <= tolerance,
    `ratio ${width / height} should stay at ${aspect}`,
  )
}

function assertCardWithinSaveBounds(card) {
  assert.ok(card.w >= 120 && card.w <= IMAGE_CARD_MAX_W, `card width out of bounds: ${card.w}`)
  assert.ok(card.h >= 60 && card.h <= IMAGE_CARD_MAX_H, `card height out of bounds: ${card.h}`)
}

test('a dragged image stops at the saved width limit without stretching', () => {
  const aspect = 2531 / 1256
  const frame = clampImageFrame(4000, aspect)
  assert.equal(frame.width, IMAGE_FRAME_MAX_W)
  assertRatio(frame.width, frame.height, aspect)

  const card = imageCardSize(frame.width, frame.height)
  assert.equal(card.w, IMAGE_CARD_MAX_W)
  assertCardWithinSaveBounds(card)
  assertRatio(card.w - 2, card.h - 25, aspect)
})

test('tall images stop at the saved height limit without stretching', () => {
  const aspect = 800 / 2600
  const frame = clampImageFrame(4000, aspect)
  assert.ok(frame.height <= IMAGE_FRAME_MAX_H)
  assert.equal(frame.height, IMAGE_FRAME_MAX_H)
  assertRatio(frame.width, frame.height, aspect)

  const card = imageCardSize(frame.width, frame.height)
  assert.equal(card.h, IMAGE_CARD_MAX_H)
  assert.ok(card.w < IMAGE_CARD_MAX_W)
  assertCardWithinSaveBounds(card)
})

test('minimum size still follows the source aspect', () => {
  const square = clampImageFrame(10, 1)
  assert.deepEqual(square, { width: IMAGE_FRAME_MIN_W, height: IMAGE_FRAME_MIN_W })

  const wideAspect = 10
  const wide = clampImageFrame(10, wideAspect)
  assert.equal(wide.height, IMAGE_FRAME_MIN_H)
  assert.equal(wide.width, IMAGE_FRAME_MIN_H * wideAspect)
  assertRatio(wide.width, wide.height, wideAspect)
})

test('legacy oversized cards are fitted back to the source aspect within save bounds', () => {
  const aspect = 2531 / 1256
  // The old save path clamped w to 900 while keeping the height from the
  // oversized drag, leaving an 898 x 518.88 frame instead of 898 x 445.63.
  const legacy = imageFrameSize(900, 543.8804)
  const fitted = fitImageFrame(legacy.width, legacy.height, aspect)
  assert.equal(fitted.width, 898)
  assertRatio(fitted.width, fitted.height, aspect)

  const card = imageCardSize(fitted.width, fitted.height)
  assertCardWithinSaveBounds(card)
  assertRatio(card.w - 2, card.h - 25, aspect)
})

test('extreme aspect ratios keep the ratio and stay inside save bounds', () => {
  for (const aspect of [0.04, 30]) {
    const frame = clampImageFrame(1000, aspect)
    assert.ok(frame.width <= IMAGE_FRAME_MAX_W)
    assert.ok(frame.height <= IMAGE_FRAME_MAX_H)
    assertRatio(frame.width, frame.height, aspect)
  }
})
