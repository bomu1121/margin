import { reactive } from 'vue'

import * as api from '../lib/api'
import type { CommonPage, CommonPageInput } from '../types'

export const commonPages = reactive({
  items: [] as CommonPage[],
  loading: false,
  loaded: false,
  error: '',
  activeId: '',
  browserUrl: '',
})

function sortItems(): void {
  commonPages.items.sort((left, right) => {
    const group = left.groupName.localeCompare(right.groupName, 'zh-CN')
    if (group !== 0) return group
    if (left.sortOrder !== right.sortOrder) return left.sortOrder - right.sortOrder
    return right.updatedAt - left.updatedAt
  })
}

export function normalizeCommonPageUrl(value: string): string {
  const trimmed = value.trim()
  if (!trimmed) return ''
  if (/^https?:\/\//i.test(trimmed)) return trimmed
  if (/^(localhost|[\w-]+(\.[\w-]+)+)(:\d+)?([/?#]|$)/i.test(trimmed)) {
    return `${/^localhost/i.test(trimmed) ? 'http' : 'https'}://${trimmed}`
  }
  return ''
}

export function commonPageTitle(page: CommonPage): string {
  return page.title.trim() || page.groupName
}

export function commonPageHost(page: Pick<CommonPage, 'url'>): string {
  try {
    return new URL(page.url).host
  } catch {
    return page.url
  }
}

export async function loadCommonPages(force = false): Promise<void> {
  if (commonPages.loading || (commonPages.loaded && !force)) return
  commonPages.loading = true
  commonPages.error = ''
  try {
    commonPages.items = await api.listCommonPages()
    sortItems()
    commonPages.loaded = true
  } catch (error) {
    commonPages.error = api.errorText(error)
  } finally {
    commonPages.loading = false
  }
}

export async function saveCommonPage(input: CommonPageInput): Promise<CommonPage> {
  const saved = await api.saveCommonPage(input)
  const index = commonPages.items.findIndex((page) => page.id === saved.id)
  if (index >= 0) commonPages.items[index] = saved
  else commonPages.items.push(saved)
  sortItems()
  commonPages.loaded = true
  return saved
}

export async function deleteCommonPage(id: string): Promise<void> {
  await api.deleteCommonPage(id)
  commonPages.items = commonPages.items.filter((page) => page.id !== id)
  if (commonPages.activeId === id) closeCommonPageBrowser()
}

export async function touchCommonPage(id: string): Promise<void> {
  const touched = await api.touchCommonPage(id)
  if (!touched) return
  const index = commonPages.items.findIndex((page) => page.id === touched.id)
  if (index >= 0) commonPages.items[index] = touched
}

export function openCommonPage(page: CommonPage): void {
  commonPages.activeId = page.id
  commonPages.browserUrl = page.url
  void touchCommonPage(page.id).catch((error) => {
    commonPages.error = api.errorText(error)
  })
}

export function closeCommonPageBrowser(): void {
  commonPages.activeId = ''
  commonPages.browserUrl = ''
}

