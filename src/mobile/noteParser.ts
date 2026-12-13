import { parse as parseYaml } from 'yaml'

import { plain } from '../lib/markdown'
import type { ParsedFrontMatter } from './types'

function stringValue(value: unknown): string {
  if (typeof value === 'string') return value.trim()
  if (typeof value === 'number') return String(value)
  return ''
}

function listValue(value: unknown): string[] {
  if (Array.isArray(value)) {
    return value.map(stringValue).filter(Boolean)
  }
  const text = stringValue(value)
  if (!text) return []
  return text
    .split(/[,，]/)
    .map((item) => item.trim())
    .filter(Boolean)
}

export function parseFrontMatter(source: string): ParsedFrontMatter {
  const normalized = source.replace(/\r\n/g, '\n').replace(/^\uFEFF/, '')
  if (!normalized.startsWith('---\n')) return { data: {}, body: normalized }
  const rest = normalized.slice(4)
  const end = rest.indexOf('\n---')
  if (end < 0) return { data: {}, body: normalized }
  const yamlText = rest.slice(0, end)
  const body = rest.slice(end + 4).replace(/^\n+/, '')
  try {
    const parsed = parseYaml(yamlText) as unknown
    return {
      data: parsed && typeof parsed === 'object' && !Array.isArray(parsed)
        ? parsed as Record<string, unknown>
        : {},
      body,
    }
  } catch {
    return { data: {}, body }
  }
}

export function stripLeadingH1(body: string): string {
  const lines = body.replace(/\r\n/g, '\n').split('\n')
  let index = 0
  while (index < lines.length && !lines[index].trim()) index += 1
  if (lines[index]?.trim().startsWith('# ')) index += 1
  return lines.slice(index).join('\n').replace(/^\n+/, '')
}

export function noteMetadata(source: string, relPath: string): {
  id: string
  title: string
  body: string
  text: string
  tags: string[]
  people: string[]
  events: string[]
  periods: string[]
  author: string
  date: string
  published: string
  chars: number
  hidden: boolean
} {
  const parsed = parseFrontMatter(source)
  const title = stringValue(parsed.data['标题'])
    || parsed.body.match(/^#\s+(.+)$/m)?.[1]?.trim()
    || relPath.split('/').pop()?.replace(/\.md$/i, '')
    || '未命名'
  const frontId = stringValue(parsed.data.id)
  const tags = listValue(parsed.data.tags ?? parsed.data['标签'])
  const body = stripLeadingH1(parsed.body)
  const text = plain(body)
  const author = stringValue(parsed.data['作者'])
    || tags.find((tag) => /^(?:UP主|作者)[/／]/.test(tag))?.split(/[/／]/).slice(1).join('/')
    || ''
  return {
    id: frontId,
    title: title.trim(),
    body,
    text,
    tags,
    people: listValue(parsed.data['人物']),
    events: listValue(parsed.data['事件']),
    periods: listValue(parsed.data['时期']),
    author,
    date: stringValue(parsed.data['创建日期']),
    published: stringValue(parsed.data['发布日期']),
    chars: text.replace(/\s/g, '').length,
    hidden: ['隐藏', 'hidden'].some((key) => {
      const value = stringValue(parsed.data[key]).toLowerCase()
      return ['true', '1', 'yes', '是'].includes(value)
    }),
  }
}

export async function noteIdForPath(relPath: string, frontId = ''): Promise<string> {
  if (frontId) return frontId
  const digest = await crypto.subtle.digest('SHA-256', new TextEncoder().encode(relPath))
  return Array.from(new Uint8Array(digest))
    .slice(0, 8)
    .map((value) => value.toString(16).padStart(2, '0'))
    .join('')
}
