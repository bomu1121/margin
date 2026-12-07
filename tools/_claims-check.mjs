import fs from 'node:fs'
import path from 'node:path'
const dir = process.argv[2]
const files = fs.readdirSync(dir).filter((f) => f.endsWith('.md'))
for (const file of files) {
  const p = path.join(dir, file)
  const text = fs.readFileSync(p, 'utf8')
  const body = text.replace(/^---\r?\n[\s\S]*?\r?\n---\r?\n?/, '')
  const claimsText = (body.match(/<!-- yebian-claims([\s\S]*?)-->/)?.[1] || '').trim()
  let claims = []
  try { claims = JSON.parse(claimsText) } catch {}
  const norm = (s) => s.replace(/\s+/g, '')
  const missing = claims.filter((c) => c.quote && !norm(body).includes(norm(c.quote)))
  const asciiDouble = (body.replace(/```[\s\S]*?```/g, '').match(/"/g) || []).length
  const cjkDouble = (body.match(/[“”]/g) || []).length
  console.log(JSON.stringify({ file, claims: claims.length, missingQuotes: missing.map((c) => c.quote.slice(0, 60)), asciiDouble, cjkDouble }))
}
