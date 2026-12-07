import fs from 'node:fs'
import path from 'node:path'
const vault = 'src-tauri/target/debug/sample-vault'
const batch = JSON.parse(fs.readFileSync('docs/rerun-batch-p325.json', 'utf8'))
const norm = (s) => s.replace(/[\s“”"'`*_#>\-—–，。；：、！？·（）()【】\[\]]/g, '')
for (const row of batch.rows) {
  const notePath = path.join(vault, row.notePath)
  const text = fs.readFileSync(notePath, 'utf8')
  const body = text.replace(/^---\r?\n[\s\S]*?\r?\n---\r?\n?/, '')
  const claimsText = (body.match(/<!-- yebian-claims([\s\S]*?)-->/)?.[1] || '').trim()
  let claims = []
  try { claims = JSON.parse(claimsText) } catch {}
  const materialPath = path.join(vault, '.yebian', 'runs', row.jobId, 'note-engine', 'material.md')
  const material = fs.existsSync(materialPath) ? fs.readFileSync(materialPath, 'utf8') : ''
  const missing = claims.filter((c) => c.quote && !norm(material).includes(norm(c.quote)))
  console.log(JSON.stringify({ title: row.title.slice(0, 18), claims: claims.length, notInMaterial: missing.map((c) => c.quote.slice(0, 50)) }))
}
