import { connectCdp } from './lib/cdp.mjs'
const cdp = await connectCdp(9222)
const jobs = await cdp.evaluate(`window.__TAURI_INTERNALS__.invoke('production_list', {})`)
console.log(JSON.stringify(jobs.map(j => ({ id: j.id, title: j.title, status: j.status, startedAt: j.startedAt, noteId: j.noteId, traceNotePath: j.options?.traceNotePath, progress: j.progress })), null, 2))
const active = jobs.filter(j => j.status === 'running' || j.status === 'queued')
for (const j of active) {
  const r = await cdp.evaluate(`window.__TAURI_INTERNALS__.invoke('production_cancel', { id: ${JSON.stringify(j.id)} }).then(() => 'cancelled').catch(e => String(e))`)
  console.log(j.id, r)
}
cdp.close()
