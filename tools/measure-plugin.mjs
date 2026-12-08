import { spawn } from 'node:child_process'
import fs from 'node:fs'
import http from 'node:http'
import os from 'node:os'
import path from 'node:path'
const SITE='C:/Users/Admin（无密码）/AppData/Roaming/com.yebian.notes/plugins/gitpane.workbench'
const delay=(ms)=>new Promise(r=>setTimeout(r,ms))
const mime=(p)=>({'.html':'text/html; charset=utf-8','.css':'text/css; charset=utf-8','.js':'text/javascript; charset=utf-8','.woff2':'font/woff2','.png':'image/png'}[path.extname(p).toLowerCase()]||'application/octet-stream')
const edge=()=>['C:/Program Files (x86)/Microsoft/Edge/Application/msedge.exe','C:/Program Files/Microsoft/Edge/Application/msedge.exe'].find(p=>fs.existsSync(p))
const server=http.createServer((req,res)=>{const u=new URL(req.url,'http://x');let rel=decodeURIComponent(u.pathname).replace(/^\/+/,'');const f=path.join(SITE,rel);if(!fs.existsSync(f)||!fs.statSync(f).isFile()){res.writeHead(404);res.end();return}res.writeHead(200,{'content-type':mime(f),'cache-control':'no-store'});res.end(fs.readFileSync(f))})
await new Promise(r=>server.listen(0,'127.0.0.1',r))
const port=server.address().port
const profile=fs.mkdtempSync(path.join(os.tmpdir(),'gp-measure-'))
const child=spawn(edge(),['--headless=new','--disable-gpu','--no-first-run','--no-default-browser-check','--remote-debugging-port=0','--user-data-dir='+profile,'--window-size=1383,880','about:blank'],{stdio:'ignore',windowsHide:true})
const active=path.join(profile,'DevToolsActivePort');let pf=''
for(let i=0;i<200;i++){if(fs.existsSync(active)){pf=fs.readFileSync(active,'utf8');break}await delay(100)}
const dbg=Number(pf.split(/\r?\n/)[0])
const list=await (await fetch('http://127.0.0.1:'+dbg+'/json/list')).json()
const page=list.find(x=>x.type==='page')
const sock=new WebSocket(page.webSocketDebuggerUrl)
await new Promise((r,j)=>{sock.addEventListener('open',r,{once:true});sock.addEventListener('error',j,{once:true})})
let seq=0;const pend=new Map()
sock.addEventListener('message',ev=>{const m=JSON.parse(String(ev.data));if(!m.id)return;const p=pend.get(m.id);if(!p)return;pend.delete(m.id);m.error?p.reject(new Error(JSON.stringify(m.error))):p.resolve(m.result)})
const send=(method,params={})=>{const id=++seq;sock.send(JSON.stringify({id,method,params}));return new Promise((res,rej)=>pend.set(id,{resolve:res,reject:rej}))}
const ev=(e)=>send('Runtime.evaluate',{expression:e,returnByValue:true,awaitPromise:true}).then(r=>r.result&&r.result.value)
await send('Page.enable');await send('Runtime.enable')
await send('Page.navigate',{url:'http://127.0.0.1:'+port+'/site/index.html?theme=warm&mode=dark'})
await delay(1200)
const out=await ev(`(function(){const q=s=>document.querySelector(s);const r=e=>{if(!e)return null;const b=e.getBoundingClientRect();return {x:Math.round(b.x),y:Math.round(b.y),w:Math.round(b.width),h:Math.round(b.height)}};return {rail:r(q('.gp-rail')),railHead:r(q('.gp-rail-head')),head:r(q('.gp-repo-head')),tabs:r(q('.gp-tabs')),row:r(q('.gp-skeleton-row')),firstRepo:r(q('.gp-repo-skeleton')),status:r(q('.gp-statusbar'))}})()`)
console.log(JSON.stringify(out))
sock.close();child.kill();await new Promise(r=>child.once('exit',r));server.close();await delay(200);try{fs.rmSync(profile,{recursive:true,force:true})}catch(e){}
