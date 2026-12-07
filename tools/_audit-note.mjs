import fs from 'node:fs'
const p = process.argv[2]
const text = fs.readFileSync(p, 'utf8')
const front = text.match(/^---\r?\n([\s\S]*?)\r?\n---/)?.[1] || ''
const body = text.replace(/^---\r?\n[\s\S]*?\r?\n---\r?\n?/, '')
const claimsText = (body.match(/<!-- yebian-claims([\s\S]*?)-->/)?.[1] || '').trim()
let claims = []
try { claims = JSON.parse(claimsText) } catch {}
const h2 = [...body.matchAll(/^## (.+)$/gm)].map((m) => m[1])
const fences = (body.match(/```/g) || []).length
const html = (body.match(/```html/g) || []).length
const cjk = (body.match(/[\u4e00-\u9fff]/g) || []).length
console.log(JSON.stringify({
  path: p, bytes: Buffer.byteLength(text), cjk, h1: (body.match(/^# /gm) || []).length,
  h2: h2.length, headings: h2, fences, html, claims: claims.length,
  claimIds: claims.map((c) => c.id || c.claim || '').slice(0, 20),
  cites: (body.match(/\[\^\d+\]/g) || []).length,
  frontKeys: front.split(/\r?\n/).filter((l) => /^[^\s].*:/.test(l)).map((l) => l.split(':')[0]),
  tail: body.slice(-260),
}, null, 1))
