import assert from 'node:assert/strict'
import fs from 'node:fs'
import os from 'node:os'
import path from 'node:path'
import { DatabaseSync } from 'node:sqlite'
import test from 'node:test'

import {
  archiveResearch,
  blockIdFor,
  insertLinkIntoText,
  parseFrontmatter,
  sanitizeFileName,
  wikiKey,
} from './archive-research.mjs'

const REPORT_TITLE = 'Vibe Coding 能上线赚钱吗：常见赚钱项目与收入现实调研'
const TARGET_REL = 'VibeFather学习/教程/01-基础与思维/01 什么是 Vibe Coding-.md'
const FAQ_ANSWER =
  '完全能正式上线，目前已经有很多独立开发者靠这套方式做出了付费落地页、轻量 SaaS 和接单项目。真正的分水岭在于上线前有没有收紧检查，把所有按钮和手机排版测完，再把数据库权限和接口密钥放进安全后端，就能稳稳承接真实用户。'
const FAQ_BLOCK_ID = 'baedc8ab7'

function makeEnv(annotations = []) {
  const root = fs.mkdtempSync(path.join(os.tmpdir(), 'wensu-archive-'))
  const vault = path.join(root, 'vault')
  const appDb = path.join(root, 'yebian.sqlite')
  const targetPath = path.join(vault, ...TARGET_REL.split('/'))
  fs.mkdirSync(path.dirname(targetPath), { recursive: true })
  fs.writeFileSync(
    targetPath,
    [
      '---',
      'id: "vibefather-concept-01-01"',
      '标题: "什么是 Vibe Coding?"',
      'tags:',
      '  - "模块/VibeFather学习"',
      '---',
      '',
      '# 什么是 Vibe Coding?',
      '',
      '## 常见问题',
      '',
      '### 用 Vibe Coding 写出来的项目能直接上线赚钱吗，还是只能做玩具？',
      '',
      `> ${FAQ_ANSWER}`,
      '',
      '### 改着改着页面白屏或者报错了，我压根看不懂英文提示怎么办？',
      '',
      '> 别慌，把完整报错文字复制下来。',
      '',
      '## 顺便把这些关联概念也搞明白',
      '',
      '- [[什么是提示词]]',
      '',
    ].join('\n'),
    'utf8',
  )
  const db = new DatabaseSync(appDb)
  db.exec(`create table annotations (
    id text primary key,
    note_id text not null,
    block_id text not null,
    quote text not null,
    body text not null default '',
    kind text not null default '标记',
    created_at integer not null,
    color text not null default 'gold',
    segments_json text not null default '[]'
  )`)
  const insert = db.prepare(
    'insert into annotations (id, note_id, block_id, quote, body, kind, created_at, color, segments_json) values (?, ?, ?, ?, ?, ?, ?, ?, ?)',
  )
  for (const item of annotations) {
    insert.run(
      item.id,
      item.noteId ?? 'vibefather-concept-01-01',
      item.blockId ?? FAQ_BLOCK_ID,
      item.quote ?? FAQ_ANSWER,
      item.body ?? '',
      '标记',
      item.createdAt ?? 1,
      item.color ?? 'rose',
      JSON.stringify([{ blockId: item.blockId ?? FAQ_BLOCK_ID, start: 0, end: (item.quote ?? FAQ_ANSWER).length }]),
    )
  }
  db.close()
  return { root, vault, appDb, targetPath }
}

function readTarget(env) {
  return fs.readFileSync(env.targetPath, 'utf8')
}

function readAnnotations(env) {
  const db = new DatabaseSync(env.appDb)
  const rows = db.prepare('select * from annotations order by created_at asc').all()
  db.close()
  return rows
}

const linkText = '常见赚钱项目与收入现实（2026-12-24）'
const expectedLinkLine = `延伸调研：[[${REPORT_TITLE}|${linkText}]]`

function baseArgs(env, extra = {}) {
  return {
    vault: env.vault,
    appDb: env.appDb,
    title: REPORT_TITLE,
    target: 'vibefather-concept-01-01',
    after: '能直接上线赚钱吗',
    linkText,
    body: '## 结论\n\n正文结论。\n',
    tags: ['领域/商业', '主题/Vibe Coding'],
    domain: '商业',
    date: '2026-12-24',
    ...extra,
  }
}

test('blockIdFor mirrors the app block hash for the real FAQ answer', () => {
  assert.equal(blockIdFor(FAQ_ANSWER), FAQ_BLOCK_ID)
  assert.equal(blockIdFor(` ${FAQ_ANSWER}\n`), FAQ_BLOCK_ID)
})

test('wikiKey mirrors the app resolver and sanitizeFileName stays readable on Windows', () => {
  assert.equal(wikiKey('“什么是 Vibe Coding?”'), wikiKey('什么是vibecoding?'))
  assert.equal(sanitizeFileName('Vibe Coding 能上线赚钱吗：常见赚钱项目'), 'Vibe Coding 能上线赚钱吗-常见赚钱项目')
})

test('annotation mode reuses the empty highlight on the FAQ answer and never touches note body', async () => {
  const env = makeEnv([{ id: 'a_existing_rose', body: '', color: 'rose' }])
  const before = readTarget(env)
  const result = await archiveResearch(baseArgs(env))

  assert.equal(result.ok, true)
  assert.equal(result.mode, 'annotation')
  assert.equal(result.report.created, true)
  assert.equal(result.report.relPath, '研究/Vibe Coding 能上线赚钱吗-常见赚钱项目与收入现实调研.md')
  assert.equal(result.target.id, 'vibefather-concept-01-01')
  assert.equal(result.target.annotation.action, 'updated')
  assert.equal(result.target.annotation.changed, true)
  assert.equal(result.target.annotation.alreadyLinked, false)
  assert.equal(result.target.annotation.annotationId, 'a_existing_rose')
  assert.equal(result.target.annotation.color, 'rose')
  assert.equal(result.target.annotation.blockId, FAQ_BLOCK_ID)
  assert.equal(result.target.annotation.quote, FAQ_ANSWER)
  assert.equal(result.target.annotation.body, expectedLinkLine)

  // The note body stays byte-identical: the link lives in the annotation store.
  assert.equal(readTarget(env), before)
  assert.doesNotMatch(readTarget(env), /延伸调研/)

  const rows = readAnnotations(env)
  assert.equal(rows.length, 1)
  assert.equal(rows[0].id, 'a_existing_rose')
  assert.equal(rows[0].body, expectedLinkLine)
  assert.equal(rows[0].color, 'rose')
  assert.equal(rows[0].kind, '标记')
  assert.equal(rows[0].block_id, FAQ_BLOCK_ID)
  assert.equal(rows[0].quote, FAQ_ANSWER)

  const reportPath = path.join(env.vault, ...result.report.relPath.split('/'))
  const { data, body } = parseFrontmatter(fs.readFileSync(reportPath, 'utf8'))
  assert.equal(data.id, result.report.id)
  assert.equal(data['标题'], REPORT_TITLE)
  assert.equal(data['类型'], '调研笔记')
  assert.equal(data['关联笔记'], 'vibefather-concept-01-01')
  assert.equal(data['领域'], '商业')
  assert.equal(data['创建日期'], '2026-12-24')
  assert.deepEqual(data.tags, ['领域/商业', '主题/Vibe Coding'])
  assert.match(body.trimStart(), new RegExp(`^# ${REPORT_TITLE}`))
  assert.match(body, /\n> 关联笔记：\[\[什么是 Vibe Coding\?\]\] ｜ 调研日期：2026-12-24\n/)
  assert.match(body, /\n## 结论\n\n正文结论。\n?$/)
})

test('annotation mode is idempotent: no duplicate note, no duplicate annotation', async () => {
  const env = makeEnv([{ id: 'a_existing_rose', body: '', color: 'rose' }])
  const first = await archiveResearch(baseArgs(env))
  const second = await archiveResearch(baseArgs(env))
  assert.equal(second.report.created, false)
  assert.equal(second.report.id, first.report.id)
  assert.equal(second.target.annotation.action, 'none')
  assert.equal(second.target.annotation.changed, false)
  assert.equal(second.target.annotation.alreadyLinked, true)
  assert.equal(second.target.annotation.annotationId, 'a_existing_rose')
  assert.equal(readAnnotations(env).length, 1)
  assert.equal(readAnnotations(env)[0].body.split('延伸调研：').length - 1, 1)
  assert.equal(fs.readdirSync(path.join(env.vault, '研究')).length, 1)
})

test('annotation mode creates a full-block annotation when the block has none', async () => {
  const env = makeEnv([])
  const before = readTarget(env)
  const result = await archiveResearch(baseArgs(env, { color: 'blue', now: 1798107999000 }))
  const ann = result.target.annotation
  assert.equal(ann.action, 'created')
  assert.match(ann.annotationId, /^a[0-9a-f]{32}$/)
  assert.equal(ann.color, 'blue')
  assert.equal(readTarget(env), before)
  const rows = readAnnotations(env)
  assert.equal(rows.length, 1)
  assert.equal(rows[0].id, ann.annotationId)
  assert.equal(rows[0].note_id, 'vibefather-concept-01-01')
  assert.equal(rows[0].block_id, FAQ_BLOCK_ID)
  assert.equal(rows[0].quote, FAQ_ANSWER)
  assert.equal(rows[0].body, expectedLinkLine)
  assert.equal(rows[0].kind, '标记')
  assert.equal(rows[0].color, 'blue')
  assert.equal(rows[0].created_at, 1798107999000)
  assert.deepEqual(JSON.parse(rows[0].segments_json), [{ blockId: FAQ_BLOCK_ID, start: 0, end: FAQ_ANSWER.length }])
})

test('a user-written annotation on the same block is preserved and gets a sibling annotation', async () => {
  const env = makeEnv([{ id: 'a_user_note', body: '我自己的批注', color: 'gold' }])
  const result = await archiveResearch(baseArgs(env))
  assert.equal(result.target.annotation.action, 'created')
  const rows = readAnnotations(env)
  assert.equal(rows.length, 2)
  assert.equal(rows.find((row) => row.id === 'a_user_note').body, '我自己的批注')
  assert.equal(rows.find((row) => row.id === result.target.annotation.annotationId).body, expectedLinkLine)
})

test('missing anchor fails loudly and writes neither note nor annotation', async () => {
  const env = makeEnv([{ id: 'a_existing_rose', body: '', color: 'rose' }])
  const before = readTarget(env)
  await assert.rejects(archiveResearch(baseArgs(env, { after: '不存在的定位文字' })), /anchor not found/)
  assert.equal(readTarget(env), before)
  assert.equal(fs.existsSync(path.join(env.vault, '研究')), false)
  assert.equal(readAnnotations(env).length, 1)
  assert.equal(readAnnotations(env)[0].body, '')
})

test('dry run reports the plan without writing the note or the annotation', async () => {
  const env = makeEnv([{ id: 'a_existing_rose', body: '', color: 'rose' }])
  const result = await archiveResearch(baseArgs(env, { dryRun: true }))
  assert.equal(result.dryRun, true)
  assert.equal(result.target.annotation.action, 'updated')
  assert.equal(fs.existsSync(path.join(env.vault, '研究')), false)
  assert.equal(readAnnotations(env)[0].body, '')
})

test('--update refreshes the report body while keeping id, created date and annotation', async () => {
  const env = makeEnv([{ id: 'a_existing_rose', body: '', color: 'rose' }])
  const first = await archiveResearch(baseArgs(env))
  const reportPath = path.join(env.vault, ...first.report.relPath.split('/'))
  const updated = await archiveResearch(
    baseArgs(env, { body: '## 新结论\n\n新正文。', update: true, date: '2026-12-25' }),
  )
  assert.equal(updated.report.updated, true)
  assert.equal(updated.report.id, first.report.id)
  assert.equal(updated.target.annotation.alreadyLinked, true)
  const { data, body } = parseFrontmatter(fs.readFileSync(reportPath, 'utf8'))
  assert.equal(data.id, first.report.id)
  assert.equal(data['创建日期'], '2026-12-24')
  assert.equal(data['更新日期'], '2026-12-25')
  assert.match(body, /## 新结论/)
  assert.doesNotMatch(body, /旧正文|正文结论/)
  assert.equal(readAnnotations(env).length, 1)
})

test('inline mode keeps the old body-paragraph behaviour and does not touch the annotation database', async () => {
  const env = makeEnv([{ id: 'a_existing_rose', body: '', color: 'rose' }])
  const result = await archiveResearch(baseArgs(env, { inline: true, appDb: undefined }))
  assert.equal(result.mode, 'inline')
  assert.equal(result.target.linkInserted, true)
  const lines = readTarget(env).split('\n')
  const answer = lines.findIndex((line) => line.startsWith('> 完全能正式上线'))
  assert.equal(lines[answer + 1], '')
  assert.equal(lines[answer + 2], `**延伸调研**：[[${REPORT_TITLE}|${linkText}]]`)
  assert.equal(lines[answer + 3], '')
  assert.equal(lines[answer + 4], '### 改着改着页面白屏或者报错了，我压根看不懂英文提示怎么办？')
  const second = await archiveResearch(baseArgs(env, { inline: true, appDb: undefined }))
  assert.equal(second.target.alreadyLinked, true)
  assert.equal(readTarget(env).split('**延伸调研**').length - 1, 1)
  assert.equal(readAnnotations(env)[0].body, '')
})

test('inline mode without --after appends a trailing 延伸调研 section once', async () => {
  const env = makeEnv()
  const args = baseArgs(env, { inline: true, after: undefined, target: '什么是 Vibe Coding?' })
  const result = await archiveResearch(args)
  assert.equal(result.target.linkInserted, true)
  assert.match(readTarget(env), new RegExp(`\\n## 延伸调研\\n\\n- \\[\\[${REPORT_TITLE}\\|${linkText}\\]\\]\\n$`))
  const second = await archiveResearch(args)
  assert.equal(second.target.alreadyLinked, true)
  assert.equal(readTarget(env).split('## 延伸调研').length - 1, 1)
})

test('insertLinkIntoText leaves CRLF notes with CRLF', () => {
  const source = '---\r\nid: x\r\n---\r\n\r\n### 问题？\r\n\r\n> 答案。\r\n\r\n### 下一题\r\n'
  const out = insertLinkIntoText(source, { reportTitle: '报告', linkText: '链接', after: '问题？' })
  assert.equal(out.changed, true)
  assert.ok(out.text.includes('\r\n**延伸调研**：[[报告|链接]]\r\n\r\n### 下一题'))
  assert.equal(out.text.replace(/\r\n/g, '').includes('\n'), false)
})
