import { DatabaseSync } from 'node:sqlite'
import path from 'node:path'
const id = process.argv[2]
const db = new DatabaseSync(path.join(process.env.APPDATA, 'com.yebian.notes', 'yebian.sqlite'), { readOnly: true })
const job = db.prepare('select id,title,status,progress,current_step,error,note_rel_path,usage_json,source_json,started_at,finished_at from production_jobs where id=?').get(id)
if (!job) { console.log('not found'); process.exit(0) }
job.source = (() => { try { return JSON.parse(job.source_json) } catch { return job.source_json } })()
delete job.source_json
console.log(JSON.stringify(job, null, 1))
const logs = db.prepare('select step_index,level,message,created_at from production_logs where job_id=? order by rowid desc limit 30').all(id).reverse()
for (const r of logs) console.log([r.step_index, r.level, r.created_at, String(r.message).replace(/\s+/g, ' ').slice(0, 400)].join(' | '))
db.close()
