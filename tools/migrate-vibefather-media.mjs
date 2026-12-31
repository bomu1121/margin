#!/usr/bin/env node
// Move legacy VibeFather note images from the app bundle into the vault so the
// existing vault file sync uploads and downloads them with their Markdown notes.

import fs from 'node:fs'
import path from 'node:path'

const argv = process.argv.slice(2)
const write = argv.includes('--write')
const option = (name, fallback) => {
  const index = argv.indexOf(name)
  return index >= 0 && argv[index + 1] ? argv[index + 1] : fallback
}

const vaultRoot = path.resolve(option('--vault', 'sample-vault'))
const sourceDir = path.resolve(option('--source', 'public/vibefather-media'))
const moduleDir = path.join(vaultRoot, 'VibeFather学习')
const mediaDir = path.join(moduleDir, '媒体')
const legacyPattern = /\/vibefather-media\/([A-Za-z0-9._-]+)/g

if (!fs.existsSync(moduleDir) || !fs.statSync(moduleDir).isDirectory()) {
  console.error(`找不到 VibeFather 笔记目录：${moduleDir}`)
  process.exit(1)
}

function walkMarkdown(dir) {
  const out = []
  for (const entry of fs.readdirSync(dir, { withFileTypes: true })) {
    const target = path.join(dir, entry.name)
    if (entry.isDirectory()) out.push(...walkMarkdown(target))
    else if (entry.isFile() && entry.name.toLowerCase().endsWith('.md')) out.push(target)
  }
  return out
}

function rewriteLine(line, notePath) {
  return line.replace(legacyPattern, (_match, name) => {
    const target = path.join(mediaDir, name)
    const relative = path.relative(path.dirname(notePath), target).split(path.sep).join('/')
    return relative
  })
}

function eachContentLine(text, visit) {
  let fence = ''
  for (const line of text.split('\n')) {
    const marker = line.trimStart().match(/^(`{3,}|~{3,})/)?.[1]?.[0] ?? ''
    if (marker) {
      fence = fence ? (fence === marker ? '' : fence) : marker
      visit(line, true)
      continue
    }
    visit(line, Boolean(fence))
  }
}

function rewriteMarkdown(text, notePath) {
  const lines = []
  eachContentLine(text, (line, inFence) => {
    lines.push(inFence ? line : rewriteLine(line, notePath))
  })
  return lines.join('\n')
}

function collectReferences(text) {
  const names = new Set()
  eachContentLine(text, (line, inFence) => {
    if (inFence) return
    for (const match of line.matchAll(legacyPattern)) names.add(match[1])
  })
  return names
}

const notes = walkMarkdown(moduleDir)
const files = notes.map((notePath) => ({
  notePath,
  before: fs.readFileSync(notePath, 'utf8'),
}))
const referenced = new Set()
for (const file of files) {
  for (const name of collectReferences(file.before)) referenced.add(name)
}

const errors = []
for (const name of referenced) {
  const source = path.join(sourceDir, name)
  if (!fs.existsSync(source) || !fs.statSync(source).isFile()) {
    errors.push(`缺少来源图片：${source}`)
    continue
  }
  const target = path.join(mediaDir, name)
  if (fs.existsSync(target)) {
    const sourceBytes = fs.readFileSync(source)
    const targetBytes = fs.readFileSync(target)
    if (!sourceBytes.equals(targetBytes)) {
      errors.push(`目标图片已存在且内容不同，拒绝覆盖：${target}`)
    }
  }
}
if (errors.length) {
  for (const error of errors) console.error(error)
  process.exit(1)
}

let changedNotes = 0
for (const file of files) {
  const after = rewriteMarkdown(file.before, file.notePath)
  if (after === file.before) continue
  changedNotes += 1
  if (write) fs.writeFileSync(file.notePath, after, 'utf8')
}

if (write && referenced.size) {
  fs.mkdirSync(mediaDir, { recursive: true })
  for (const name of referenced) {
    const target = path.join(mediaDir, name)
    if (!fs.existsSync(target)) {
      fs.copyFileSync(path.join(sourceDir, name), target)
    }
  }
}

const verb = write ? '已迁移' : '将迁移（dry-run）'
console.log(`${verb} ${referenced.size} 张图片，更新 ${changedNotes} 篇笔记。`)
console.log(`图片目录：${mediaDir}`)
if (!write) console.log('加上 --write 才会真正复制图片并改写 Markdown。')
