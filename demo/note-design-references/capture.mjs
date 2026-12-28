import { spawn } from 'node:child_process'
import { existsSync, mkdirSync, mkdtempSync, rmSync, writeFileSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { join } from 'node:path'

const chrome = 'C:/Program Files/Google/Chrome/Application/chrome.exe'
const profile = mkdtempSync(join(tmpdir(), 'yb-refs-'))
const port = 9337
const outDir = join(process.cwd(), 'demo/note-design-references/shots')
if (!existsSync(outDir)) mkdirSync(outDir, { recursive: true })

export const SITES = [
  { id: '01-stripe-press', title: 'Stripe Press', category: '出版 / 编辑', url: 'https://stripe.press/', note: '书封面网格、黑白与米白大色块、出版级字体层级。' },
  { id: '02-stripe-press-book', title: 'Stripe Press · Working in Public', category: '出版 / 编辑', url: 'https://stripe.press/book/working-in-public', note: '单本书的编辑式页面：书名、引言、目录与购买区如何编排。' },
  { id: '03-tufte-css', title: 'Tufte CSS', category: '长文阅读', url: 'https://edwardtufte.github.io/tufte-css/', note: '经典长文版式：窄正文、右侧页边注、衬线字与极少装饰。' },
  { id: '04-steph-ango', title: 'Steph Ango · What can we remove?', category: '长文 / 个人站点', url: 'https://stephango.com/remove', note: '系统字体、克制的黑白灰表面、短行宽与干净的文章列表。' },
  { id: '05-works-in-progress', title: 'Works in Progress', category: '杂志 / 长文', url: 'https://www.worksinprogress.co/issue/why-does-england-have-green-belts/', note: '衬线大标题 + 无衬线正文 + 等宽标签，窄版心的现代杂志阅读。' },
  { id: '06-distill', title: 'Distill · How to Use t-SNE Effectively', category: '图文 / 科研阅读', url: 'https://distill.pub/2016/misread-tsne/', note: '图表、交互图块和正文共享一套网格，图注与正文同体。' },
  { id: '07-browser-company', title: 'The Browser Company · Notes on Roadtrips', category: '编辑 / 品牌阅读', url: 'https://www.thebrowser.company/values', note: '大字号衬线排版、强留白与连续的编辑式章节节奏。' },
  { id: '08-craig-mod', title: 'Craig Mod · A Swarm of Blood Robots', category: '长文 / 摄影', url: 'https://craigmod.com/essays/robot_blood/', note: '文字、图片与留白交替形成的长文呼吸感。' },
  { id: '09-robin-sloan', title: 'Robin Sloan · An app can be a home-cooked meal', category: '个人笔记 / 文章', url: 'https://www.robinsloan.com/notes/home-cooked-app/', note: '短篇随笔的轻量页面：标题、正文、少量链接与页脚。' },
  { id: '10-maggie-appleton', title: 'Maggie Appleton · A Treatise on AI Chatbots', category: '知识花园 / 长文', url: 'https://maggieappleton.com/ai-enlightenment', note: '知识花园式长文：丰富的章节、图注、旁注与引用样式。' },
  { id: '11-ruanyifeng', title: '阮一峰的网络日志', category: '中文长文 / 博客', url: 'https://www.ruanyifeng.com/blog/', note: '中文技术长文的极简阅读体验：稳定行宽、清晰章节、少装饰。' },
  { id: '12-liqi', title: '利器', category: '中文访谈 / 极简', url: 'https://liqi.io/', note: '问答式访谈的黑白极简编排，适合看“问答节奏”怎么排。' },
  { id: '13-quartz', title: 'Quartz 5', category: '笔记 / 知识库', url: 'https://quartz.jzhao.xyz/', note: '数字花园式文档：侧栏、正文、目录、笔记链接与组件语法。' },
  { id: '14-andy-matuschak', title: 'Andy Matuschak’s notes', category: '笔记 / 常青笔记', url: 'https://notes.andymatuschak.org/', note: '纯文本感很强的网络笔记：链接、堆叠段落与克制层级。' },
  { id: '15-are-na', title: 'Are.na', category: '黑白灰 / 内容优先', url: 'https://www.are.na/', note: '中性灰阶、细线栅格、内容优先的频道式布局。' },
  { id: '16-notion-help', title: 'Notion Help · Writing & editing basics', category: '文档 / 知识库', url: 'https://www.notion.com/help/writing-and-editing-basics', note: '产品文档的干净层级：标题、正文、提示块和侧栏。' },
  { id: '17-linear-docs', title: 'Linear Docs · Issues', category: '现代文档 / 产品', url: 'https://linear.app/docs/creating-issues', note: '现代产品文档的低噪音材质、密度和导航。' },
  { id: '18-vercel-geist', title: 'Vercel Geist Design System', category: '设计系统 / 黑白灰', url: 'https://vercel.com/geist/introduction', note: '黑白灰设计系统、字号/间距 token 与极简组件示例。' },
  { id: '19-stripe-docs', title: 'Stripe Docs', category: '文档 / 技术', url: 'https://docs.stripe.com/payments/checkout', note: '高密度技术文档仍保持清晰层级，可看代码/表格/侧栏处理。' },
  { id: '20-readwise-reader', title: 'Readwise Reader', category: '阅读器 / 笔记产品', url: 'https://readwise.io/reader', note: '阅读器产品的核心价值表达与界面展示方式。' },
  { id: '21-bear', title: 'Bear', category: '笔记产品 / 黑白', url: 'https://bear.app/', note: '黑白纸感的笔记产品页面，重点看 App 界面的留白与字体。' },
  { id: '22-ia-writer', title: 'iA Writer', category: '写作产品 / 专注', url: 'https://ia.net/writer', note: '专注写作工具的排版理念：字体、行宽、光标与留白。' },
]

const sleep = (ms) => new Promise((resolve) => setTimeout(resolve, ms))

async function waitForCdp() {
  for (let i = 0; i < 80; i += 1) {
    try {
      const response = await fetch(`http://127.0.0.1:${port}/json/version`)
      if (response.ok) return response.json()
    } catch {}
    await sleep(100)
  }
  throw new Error('Chrome CDP did not start')
}

async function connect(wsUrl) {
  const ws = new WebSocket(wsUrl)
  await new Promise((resolve, reject) => {
    ws.addEventListener('open', resolve, { once: true })
    ws.addEventListener('error', reject, { once: true })
  })
  let id = 0
  const pending = new Map()
  ws.addEventListener('message', (event) => {
    const message = JSON.parse(String(event.data))
    const entry = pending.get(message.id)
    if (!entry) return
    pending.delete(message.id)
    if (message.error) entry.reject(new Error(JSON.stringify(message.error)))
    else entry.resolve(message.result)
  })
  const send = (method, params = {}, sessionId) => new Promise((resolve, reject) => {
    const next = ++id
    pending.set(next, { resolve, reject })
    ws.send(JSON.stringify(sessionId ? { id: next, method, params, sessionId } : { id: next, method, params }))
  })
  return { ws, send }
}

const child = spawn(chrome, [
  '--headless=new', '--disable-gpu', '--hide-scrollbars', '--no-first-run',
  '--disable-backgrounding-occluded-windows', '--disable-renderer-backgrounding',
  '--user-agent=Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36',
  `--remote-debugging-port=${port}`, `--user-data-dir=${profile}`, 'about:blank',
], { stdio: 'ignore', windowsHide: true })

const results = []
try {
  const version = await waitForCdp()
  const { ws, send } = await connect(version.webSocketDebuggerUrl)
  const { targetId } = await send('Target.createTarget', { url: 'about:blank' })
  const { sessionId } = await send('Target.attachToTarget', { targetId, flatten: true })
  const sendSession = (method, params = {}) => send(method, params, sessionId)
  const evaluate = async (expression) => {
    const result = await sendSession('Runtime.evaluate', { expression, awaitPromise: true, returnByValue: true })
    if (result.exceptionDetails) return null
    return result.result?.value
  }
  await sendSession('Page.enable')
  await sendSession('Runtime.enable')
  await sendSession('Emulation.setDeviceMetricsOverride', {
    width: 1440, height: 960, deviceScaleFactor: 1, mobile: false,
  })

  for (const site of SITES) {
    const path = join(outDir, `${site.id}.png`)
    try {
      await sendSession('Page.navigate', { url: site.url })
      await sleep(3800)
      await evaluate('document.fonts?.ready.then(() => true)')
      await evaluate(`(async () => {
        const step = Math.max(window.innerHeight * 0.8, 600)
        for (let y = 0; y < Math.min(document.body.scrollHeight, 2400); y += step) {
          window.scrollTo(0, y)
          await new Promise((r) => setTimeout(r, 220))
        }
        window.scrollTo(0, 0)
        await new Promise((r) => setTimeout(r, 450))
        return true
      })()`)
      const title = await evaluate('document.title || ""')
      const shot = await sendSession('Page.captureScreenshot', { format: 'png', fromSurface: true })
      writeFileSync(path, Buffer.from(shot.data, 'base64'))
      results.push({ ...site, title, ok: true })
      console.log(`OK ${site.id} ${title}`)
    } catch (error) {
      results.push({ ...site, ok: false, error: String(error) })
      console.log(`ERR ${site.id} ${String(error).slice(0, 160)}`)
    }
  }
  writeFileSync(join(process.cwd(), 'demo/note-design-references/sites.json'), JSON.stringify(results, null, 2))
  ws.close()
} finally {
  child.kill()
  await sleep(200)
  try { rmSync(profile, { recursive: true, force: true }) } catch {}
}
