// Run: node --experimental-strip-types --test tools/test-whiteboard-groups.mjs
import assert from 'node:assert/strict'
import test from 'node:test'

import {
  parentIdOf,
  planWhiteboardGroup,
  planWhiteboardUngroup,
  resolveWhiteboardGroups,
  withParentId,
} from '../src/lib/whiteboardGroup.ts'

function item(id, data = {}) {
  return { id, dataJson: JSON.stringify(data) }
}

test('parent links preserve unrelated card data', () => {
  const original = JSON.stringify({ width: 600, height: 300, domain: 'example.com' })
  const grouped = withParentId(original, 'parent')
  assert.deepEqual(JSON.parse(grouped), {
    width: 600,
    height: 300,
    domain: 'example.com',
    parentId: 'parent',
  })
  assert.equal(parentIdOf({ dataJson: grouped }), 'parent')
  assert.deepEqual(JSON.parse(withParentId(grouped, '')), {
    width: 600,
    height: 300,
    domain: 'example.com',
  })
  assert.deepEqual(JSON.parse(withParentId('not json', 'parent')), { parentId: 'parent' })
})

test('children hide from the canvas and keep their card order', () => {
  const items = [
    item('parent'),
    item('a', { parentId: 'parent' }),
    item('other'),
    item('b', { parentId: 'parent' }),
  ]
  const layout = resolveWhiteboardGroups(items)
  assert.deepEqual(layout.visible.map((entry) => entry.id), ['parent', 'other'])
  assert.deepEqual(layout.childrenByParent.get('parent').map((entry) => entry.id), ['a', 'b'])
})

test('broken links, self links and cycles stay visible', () => {
  const items = [
    item('orphan', { parentId: 'missing' }),
    item('self', { parentId: 'self' }),
    item('left', { parentId: 'right' }),
    item('right', { parentId: 'left' }),
  ]
  const layout = resolveWhiteboardGroups(items)
  assert.deepEqual(layout.visible.map((entry) => entry.id), ['orphan', 'self', 'left', 'right'])
  assert.equal(layout.childrenByParent.size, 0)
})

test('nested groups fold under the top-level parent', () => {
  const items = [
    item('root'),
    item('middle', { parentId: 'root' }),
    item('leaf', { parentId: 'middle' }),
  ]
  const layout = resolveWhiteboardGroups(items)
  assert.deepEqual(layout.visible.map((entry) => entry.id), ['root'])
  assert.deepEqual(layout.childrenByParent.get('root').map((entry) => entry.id), ['middle', 'leaf'])
})

test('grouping flattens selected trees and lifts the chosen parent', () => {
  const items = [
    item('old', {}),
    item('parent', { parentId: 'old' }),
    item('existing', { parentId: 'parent', width: 300 }),
    item('child', { parentId: 'parent' }),
    item('grandchild', { parentId: 'child' }),
    item('bystander', { parentId: 'old' }),
  ]
  const updates = planWhiteboardGroup(items, 'parent', ['parent', 'child'])
  const merged = new Map(
    items.map((entry) => [
      entry.id,
      JSON.parse(updates.find((update) => update.id === entry.id)?.dataJson ?? entry.dataJson),
    ]),
  )
  assert.equal(merged.get('parent').parentId, undefined)
  assert.equal(merged.get('child').parentId, 'parent')
  assert.equal(merged.get('grandchild').parentId, 'parent')
  assert.equal(merged.get('existing').parentId, 'parent')
  assert.equal(merged.get('existing').width, 300)
  assert.equal(merged.get('bystander').parentId, 'old')
  assert.equal(updates.some((entry) => entry.id === 'bystander'), false)
})

test('grouping leaves an already grouped selection unchanged', () => {
  const items = [item('parent'), item('child', { parentId: 'parent' })]
  assert.deepEqual(planWhiteboardGroup(items, 'parent', ['parent', 'child']), [])
  assert.deepEqual(planWhiteboardGroup(items, 'missing', ['parent', 'child']), [])
})

test('ungroup clears every nested descendant under the parent', () => {
  const items = [
    item('root'),
    item('middle', { parentId: 'root', width: 200 }),
    item('leaf', { parentId: 'middle' }),
    item('other', { parentId: 'elsewhere' }),
  ]
  const updates = planWhiteboardUngroup(items, 'root')
  assert.deepEqual(updates.map((entry) => entry.id).sort(), ['leaf', 'middle'])
  for (const update of updates) {
    assert.equal(parentIdOf({ dataJson: update.dataJson }), '')
  }
  assert.equal(JSON.parse(updates.find((entry) => entry.id === 'middle').dataJson).width, 200)
})
