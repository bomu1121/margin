import fs from 'node:fs'
import path from 'node:path'
const dir = process.argv[2]
const files = fs.readdirSync(dir).filter((f) => f.endsWith('.md'))
  .sort((a, b) => fs.statSync(path.join(dir, b)).mtimeMs - fs.statSync(path.join(dir, a)).mtimeMs)
  .slice(0, 12)
for (const f of files) {
  const t = fs.readFileSync(path.join(dir, f), 'utf8')
  const body = t.replace(/^---\r?\n[\s\S]*?\r?\n---\r?\n?/, '')
  const plain = body.replace(/```[\s\S]*?```/g, '').replace(/<[^>]*>/g, '')
  console.log(JSON.stringify({
    f,
    ascii: (plain.match(/"/g) || []).length,
    cjk: (plain.match(/[\u201c\u201d]/g) || []).length,
    fences: (t.match(/```/g) || []).length,
    h1: body.match(/^# .*$/m)?.[0] || null,
  }))
}
