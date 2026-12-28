export interface GroupableItem {
  id: string
  dataJson?: string
}

export interface WhiteboardGroupLayout<T extends GroupableItem> {
  visible: T[]
  childrenByParent: Map<string, T[]>
}

export interface WhiteboardGroupUpdate {
  id: string
  dataJson: string
}

export function parseGroupData(dataJson: string | null | undefined): Record<string, unknown> {
  if (!dataJson) return {}
  try {
    const parsed = JSON.parse(dataJson)
    return parsed && typeof parsed === 'object' && !Array.isArray(parsed)
      ? (parsed as Record<string, unknown>)
      : {}
  } catch {
    return {}
  }
}

export function parentIdOf(item: Pick<GroupableItem, 'dataJson'>): string {
  const value = parseGroupData(item.dataJson).parentId
  return typeof value === 'string' ? value.trim() : ''
}

export function withParentId(dataJson: string | null | undefined, parentId: string): string {
  const data = parseGroupData(dataJson)
  const next = parentId.trim()
  if (next) data.parentId = next
  else delete data.parentId
  return JSON.stringify(data)
}

/**
 * Resolves parent links into flat groups. Nested links from other devices are
 * folded under their top-level parent; broken links and cycles stay visible
 * so cards can never disappear because of bad relation data.
 */
export function resolveWhiteboardGroups<T extends GroupableItem>(
  items: T[],
): WhiteboardGroupLayout<T> {
  const ids = new Set(items.map((item) => item.id))
  const rawParent = new Map<string, string>()
  for (const item of items) {
    const parentId = parentIdOf(item)
    if (parentId && parentId !== item.id && ids.has(parentId)) {
      rawParent.set(item.id, parentId)
    }
  }

  const rootOf = (id: string): string | null => {
    const path = new Set<string>([id])
    let current = id
    for (let guard = 0; guard <= rawParent.size; guard += 1) {
      const parentId = rawParent.get(current)
      if (!parentId) return current === id ? null : current
      if (path.has(parentId)) return null
      path.add(parentId)
      current = parentId
    }
    return null
  }

  const childrenByParent = new Map<string, T[]>()
  const hidden = new Set<string>()
  for (const item of items) {
    if (!rawParent.has(item.id)) continue
    const root = rootOf(item.id)
    if (!root || root === item.id) continue
    hidden.add(item.id)
    const list = childrenByParent.get(root) ?? []
    list.push(item)
    childrenByParent.set(root, list)
  }

  return {
    visible: items.filter((item) => !hidden.has(item.id)),
    childrenByParent,
  }
}

/**
 * Groups the selected cards under one parent. The chosen parent is lifted to
 * top level, and direct children of selected cards are flattened under the new
 * parent so the UI keeps a single, predictable level.
 */
export function planWhiteboardGroup<T extends GroupableItem>(
  items: T[],
  parentId: string,
  selectedIds: string[],
): WhiteboardGroupUpdate[] {
  const byId = new Map(items.map((item) => [item.id, item]))
  if (!byId.has(parentId)) return []
  const selected = new Set(selectedIds)
  const parentById = new Map<string, string>()
  for (const item of items) {
    const currentParent = parentIdOf(item)
    if (currentParent && currentParent !== item.id && byId.has(currentParent)) {
      parentById.set(item.id, currentParent)
    }
  }

  const nextParent = new Map<string, string>()
  if (parentById.has(parentId)) nextParent.set(parentId, '')
  for (const item of items) {
    if (item.id === parentId) continue
    if (selected.has(item.id)) {
      nextParent.set(item.id, parentId)
      continue
    }
    const currentParent = parentById.get(item.id)
    if (!currentParent || currentParent === parentId) continue
    if (selected.has(currentParent)) nextParent.set(item.id, parentId)
  }

  const updates: WhiteboardGroupUpdate[] = []
  for (const [id, next] of nextParent) {
    const item = byId.get(id)
    if (!item || parentIdOf(item) === next) continue
    updates.push({ id, dataJson: withParentId(item.dataJson, next) })
  }
  return updates
}

/** Clears a parent and every descendant nested under it. */
export function planWhiteboardUngroup<T extends GroupableItem>(
  items: T[],
  parentId: string,
): WhiteboardGroupUpdate[] {
  const children = new Map<string, T[]>()
  for (const item of items) {
    const parent = parentIdOf(item)
    if (!parent || parent === item.id) continue
    const list = children.get(parent) ?? []
    list.push(item)
    children.set(parent, list)
  }
  const updates: WhiteboardGroupUpdate[] = []
  const seen = new Set<string>([parentId])
  const queue = [...(children.get(parentId) ?? [])]
  while (queue.length) {
    const item = queue.shift()!
    if (seen.has(item.id)) continue
    seen.add(item.id)
    if (parentIdOf(item)) updates.push({ id: item.id, dataJson: withParentId(item.dataJson, '') })
    queue.push(...(children.get(item.id) ?? []))
  }
  return updates
}
