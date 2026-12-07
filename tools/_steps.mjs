import { DatabaseSync } from 'node:sqlite'
import path from 'node:path'
const id = process.argv[2]
const db = new DatabaseSync(path.join(process.env.APPDATA, 'com.yebian.notes', 'yebian.sqlite'), { readOnly: true })
console.log(db.prepare('pragma table_info(production_steps)').all().map((r) => r.name).join(','))
for (const r of db.prepare('select * from production_steps where job_id=? order by rowid').all(id)) console.log(JSON.stringify(r))
db.close()
