import { DatabaseSync } from 'node:sqlite'
import path from 'node:path'
const db = new DatabaseSync(path.join(process.env.APPDATA, 'com.yebian.notes', 'yebian.sqlite'), { readOnly: true })
const pats = ['中国下场', 'Claude Code', '中国社保', '五胡归华录89', '金融风险再引爆', '只做硬件']
const seen = new Set()
for (const r of db.prepare('select id,title,template_id,status,source_json,note_rel_path,error from production_jobs order by rowid desc').all()) {
  if (!pats.some((p) => r.title.includes(p))) continue
  let source = {}
  try { source = JSON.parse(r.source_json) } catch {}
  const key = r.title + '|' + (source.url || '')
  if (seen.has(key)) continue
  seen.add(key)
  console.log([r.status, r.template_id, r.id, r.title, source.kind, source.url || '', r.note_rel_path, r.error].join(' | '))
}
db.close()
