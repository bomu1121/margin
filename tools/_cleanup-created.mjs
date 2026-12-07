import { connectCdp } from './lib/cdp.mjs'
const cdp = await connectCdp(9222)
const note = await cdp.evaluate(`window.__TAURI_INTERNALS__.invoke('list_notes').then((notes) => notes.find((n) => n.id === '8fd399d9-a72c-42f4-8a6c-19a7b3c17f91') || null)`)
console.log(note)
if (note?.relPath) {
  console.log(await cdp.evaluate(`window.__TAURI_INTERNALS__.invoke('delete_entry', { relPath: ${JSON.stringify(note.relPath)} }).then(() => 'deleted').catch((e) => String(e))`))
  await new Promise((r) => setTimeout(r, 1000))
}
console.log(await cdp.evaluate(`document.querySelector('.side-total')?.textContent`))
cdp.close(); process.exit(0)
