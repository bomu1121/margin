import fs from 'node:fs'
import path from 'node:path'
import { connectCdp } from './lib/cdp.mjs'
const cdp = await connectCdp(9222)
const root = '开发测试/_锚定探针'
try { await cdp.evaluate(`window.__TAURI_INTERNALS__.invoke('create_folder', { parent: '开发测试', name: '_锚定探针' })`) } catch {}
for (const t of ['锚定_A','锚定_B']) { try { await cdp.evaluate(`window.__TAURI_INTERNALS__.invoke('create_note', { parent: ${JSON.stringify(root)}, title: ${JSON.stringify(t)} })`) } catch (e) { console.log('create', e) } }
await new Promise(r => setTimeout(r, 500))
const vault = path.resolve('D:/Develop/margin/src-tauri/target/debug/sample-vault')
for (const f of fs.readdirSync(path.join(vault, root))) {
  console.log('---', f)
  console.log(fs.readFileSync(path.join(vault, root, f), 'utf8').slice(0, 260))
}
cdp.close()
