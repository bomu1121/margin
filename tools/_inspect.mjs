import { DatabaseSync } from 'node:sqlite'
import path from 'node:path'
import fs from 'node:fs'

const root = path.join(process.env.APPDATA, 'com.yebian.notes')
const db = new DatabaseSync(path.join(root, 'yebian.sqlite'), { readOnly: true })
console.log('-- settings (vault/production)')
for (const r of db.prepare("select key, value from settings where key like '%vault%' or key like '%production%' or key like '%engine%'").all()) console.log(r.key, '=', r.value)
console.log('\n-- production_logs columns')
console.log(db.prepare("pragma table_info(production_logs)").all().map(r => r.name).join(','))
console.log('\n-- ai-note jobs')
for (const r of db.prepare("select * from production_jobs where template_id='ai-note' order by rowid desc limit 20").all()) {
  let cost = ''
  try { cost = JSON.parse(r.usage_json).estimatedCost ?? '' } catch {}
  console.log([r.id, r.status, r.created_at, r.progress, JSON.stringify(r.title), cost, r.error, r.note_rel_path].join(' | '))
}
console.log('\n-- all failed jobs last 15')
for (const r of db.prepare("select * from production_jobs where status not in ('success','cancelled') order by rowid desc limit 15").all()) {
  console.log([r.id, r.template_id, r.status, r.created_at, JSON.stringify(r.title), r.error].join(' | '))
}
const id = 'run_a9041d8c4ee94de7be443d4dc3360f13'
console.log('\n-- job', id)
const job = db.prepare('select * from production_jobs where id=?').get(id)
if (job) console.log(JSON.stringify({ id: job.id, status: job.status, title: job.title, error: job.error, progress: job.progress, step: job.current_step, usage: job.usage_json }, null, 1))
else console.log('not found')
console.log('\n-- logs')
for (const r of db.prepare('select * from production_logs where job_id=? order by rowid').all(id)) {
  console.log([r.step_index, r.level, r.created_at, String(r.message).slice(0, 500)].join(' | '))
}
db.close()
