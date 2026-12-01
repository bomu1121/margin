// Offline retrieval evaluation for the note chat. It calls the Rust
// `chat_search` command only; no model tokens are spent. Run with the dev app
// open on CDP 9222:
//   node --no-warnings tools/eval-chat-retrieval.mjs
import fs from 'node:fs'

const cases = [
  { q: '刘秀在昆阳之战里做了什么？', ids: ['yn-4b2f3a40e2dbe56b10054c4b'] },
  { q: '昆阳之战刘秀怎么说法将领跟着冲锋？', ids: ['yn-4b2f3a40e2dbe56b10054c4b'] },
  { q: '朱镕基为什么把产业转换改成结构调整？', ids: ['yn-1f5bb91969dc49e72b124212', 'yn-206c0c83849aa5fd702f3497'] },
  { q: '阜新讲话中央为什么决定不给钱？', ids: ['yn-1f5bb91969dc49e72b124212', 'yn-206c0c83849aa5fd702f3497'] },
  { q: 'AI Agent 的权限为什么要分三档？', ids: ['yn-05fbb83510f96ad28f49fe3f'] },
  { q: '人工审批为什么拦不住 AI 的线上操作？', ids: ['yn-05fbb83510f96ad28f49fe3f'] },
  { q: '陈寿评价诸葛亮军事水平差是不是公报私仇？', ids: ['yn-a1dc7c783cfc7fd561c5e940'] },
  { q: '没打过仗的人有没有资格评价诸葛亮的军事能力？', ids: ['yn-a1dc7c783cfc7fd561c5e940'] },
  { q: '李世民贞观之治下老百姓生活真的好吗？', ids: ['yn-11d02dc932ef676ccf76778f'] },
  { q: '宫女为什么勒不死嘉靖？', ids: ['yn-a94ea56e85e9f6991072ecf8'] },
  { q: '嘉靖二十年不上朝为什么还能掌控明朝？', ids: ['yn-e152ff6fe9b321df5030115f'] },
  { q: '孙权为什么说周瑜有不臣之心？', ids: ['yn-a88554abbe32b1f909f67c5c'] },
  { q: '王安石青苗法为什么好心办坏事？', ids: ['yn-bbd17a3892237f569a1fb1c4'] },
  { q: '蒙古灭金和金灭辽哪个更难？', ids: ['yn-1770ee4b8a0d2977f400d827'] },
  { q: '高市早苗大选后中美日会做什么？', ids: ['yn-050275657f24eddabe63d207'] },
  { q: '日本农协为什么这么难对付？', ids: ['yn-13fef5889dea48326b002849'] },
  { q: '日本色情产业背后有哪些社会问题？', ids: ['yn-ae174206ed09567fcad12e52'] },
  { q: '奥本海默是日本人的疫苗这个比喻是什么意思？', ids: ['yn-933eb2dfdca2ae2f48ae169a'] },
  { q: '美国为什么能和日本放下仇恨？', ids: ['yn-7415435c943a3804ebe58f68'] },
  { q: '东数西算怎么让光跑得更快？', ids: ['yn-b1382821367be70051a61e95'] },
  { q: '华为自研芯片设计工具为什么让美国告状？', ids: ['yn-efd750c9cee1bf7f3e67dfc5'] },
  { q: '大众汽车是不是马上要倒闭了？', ids: ['yn-a2697b7a4c173bb84ca5868c'] },
  { q: '中美社保有哪些不同？', ids: ['yn-8f2da3bdf44b32a4398ffec9'] },
  { q: '航空谷歌银行全崩，美国发生了什么？', ids: ['yn-45b1e5e71723098e816365b7'] },
  { q: '美国中期选举后为什么进入左右互搏？', ids: ['yn-ec9f51c71df18f29cf239dd1'] },
  { q: '胡塞要建国，也门会统一吗？', ids: ['yn-ea76dbd5cee5289ab680ef53'] },
  { q: '荷兰禁运光刻机法案为什么让父子反目？', ids: ['yn-2f3d31c9f8c46a9aa5da539a', '9ac673890ce25ce7'] },
  { q: '波兰大规模枪击和左右脑互搏有什么关系？', ids: ['yn-f10c8352741a4a60148ff4a2'] },
  { q: '比尔·盖茨怎么判断这次 AI 技术革新？', ids: ['yn-7706a08ae3186820ae6eb0d7'] },
  { q: 'Codex、Claude Code、Hermes 这些 Agent 怎么选？', ids: ['yn-e4aebccd96213f4c8d5ee56c'] },
  { q: '被同僚认为胆小的人后来带三千人冲阵，是哪篇笔记？', ids: ['yn-4b2f3a40e2dbe56b10054c4b'] },
  { q: '把亏损企业的责任推给财务软约束，哪篇笔记讲这个？', ids: ['yn-1f5bb91969dc49e72b124212', 'yn-206c0c83849aa5fd702f3497'] },
  { q: '哪个笔记把权限分成只读、轻量执行和高危三类？', ids: ['yn-05fbb83510f96ad28f49fe3f'] },
  { q: '明世宗差点被宫女勒死，为什么没死？', ids: ['yn-a94ea56e85e9f6991072ecf8'] },
  { q: '明朝皇帝长期不上朝却还能控制朝局？', ids: ['yn-e152ff6fe9b321df5030115f'] },
  { q: '东吴都督被指有不臣之心，孙权怎么看？', ids: ['yn-a88554abbe32b1f909f67c5c'] },
  { q: '青苗法本来是好意，为什么变成坏事？', ids: ['yn-bbd17a3892237f569a1fb1c4'] },
  { q: '金和辽都是被灭的，哪个更难打？', ids: ['yn-1770ee4b8a0d2977f400d827'] },
  { q: '美国战后为什么没有彻底清算日本？', ids: ['yn-7415435c943a3804ebe58f68', 'yn-933eb2dfdca2ae2f48ae169a'] },
  { q: '光在空芯光纤里为什么更快？', ids: ['yn-b1382821367be70051a61e95'] },
]

const negatives = [
  '笔记库里有没有讨论弦论的段落？',
  '薛定谔的猫和量子叠加态怎么解释？',
  '宋词的词牌格律有哪些？',
  '胰岛素抵抗应该怎么饮食？',
]

async function connect() {
  const targets = await (await fetch('http://127.0.0.1:9222/json/list')).json()
  const page = targets.find((item) => item.type === 'page' && item.url.includes('localhost:1420'))
  if (!page) throw new Error('没有找到 dev 页面，请先启动 app')
  const ws = new WebSocket(page.webSocketDebuggerUrl)
  await new Promise((resolve, reject) => {
    ws.addEventListener('open', resolve, { once: true })
    ws.addEventListener('error', reject, { once: true })
  })
  let id = 0
  const pending = new Map()
  ws.addEventListener('message', (event) => {
    const message = JSON.parse(String(event.data))
    if (!message.id) return
    const entry = pending.get(message.id)
    if (!entry) return
    pending.delete(message.id)
    message.error ? entry.reject(new Error(JSON.stringify(message.error))) : entry.resolve(message.result)
  })
  const send = (method, params = {}) => {
    const callId = ++id
    ws.send(JSON.stringify({ id: callId, method, params }))
    return new Promise((resolve, reject) => pending.set(callId, { resolve, reject }))
  }
  return { ws, send }
}

const { ws, send } = await connect()
const expression = `
(async () => {
  const cases = ${JSON.stringify(cases)};
  const negatives = ${JSON.stringify(negatives)};
  const settings = await window.__TAURI_INTERNALS__.invoke('production_settings');
  const retrieval = {
    enabled: settings.ragEnabled,
    hasKey: settings.hasRagKey,
    baseUrl: settings.ragBaseUrl,
    embeddingModel: settings.ragEmbeddingModel,
    rerankModel: settings.ragRerankModel,
  };
  const out = [];
  for (const item of cases) {
    const hits = await window.__TAURI_INTERNALS__.invoke('chat_search', {
      query: item.q, noteId: '', scope: 'library', limit: 5,
    });
    out.push({ q: item.q, ids: item.ids, hits: hits.map(h => ({ noteId: h.noteId, title: h.noteTitle, section: h.section })) });
  }
  const negativeHits = [];
  for (const q of negatives) {
    const hits = await window.__TAURI_INTERNALS__.invoke('chat_search', {
      query: q, noteId: '', scope: 'library', limit: 5,
    });
    negativeHits.push({ q, count: hits.length, hits: hits.map(h => h.noteTitle) });
  }
  return { cases: out, negatives: negativeHits, retrieval };
})()
`
const result = await send('Runtime.evaluate', { expression, awaitPromise: true, returnByValue: true })
if (result.exceptionDetails) {
  throw new Error(result.exceptionDetails.text || 'evaluation failed')
}
const data = result.result.value
const positives = data.cases.map((item) => {
  const ranks = []
  for (const id of item.ids) {
    const index = item.hits.findIndex((hit) => hit.noteId === id)
    if (index >= 0) ranks.push(index + 1)
  }
  const rank = ranks.length ? Math.min(...ranks) : 0
  return { ...item, rank, hit1: rank === 1, hit3: rank > 0 && rank <= 3, hit5: rank > 0 && rank <= 5 }
})
const positivesCount = positives.length
const metrics = {
  cases: positivesCount,
  hitAt1: positives.filter((item) => item.hit1).length / positivesCount,
  hitAt3: positives.filter((item) => item.hit3).length / positivesCount,
  hitAt5: positives.filter((item) => item.hit5).length / positivesCount,
  mrr: positives.reduce((sum, item) => sum + (item.rank ? 1 / item.rank : 0), 0) / positivesCount,
  abstention: data.negatives.filter((item) => item.count === 0).length / data.negatives.length,
}
const report = {
  generatedAt: new Date().toISOString(),
  source: data.retrieval.enabled && data.retrieval.hasKey
    ? 'chat_search (BM25 + API dense/rerank + metadata boosts + current-note boost); no chat LLM'
    : 'chat_search (BM25 + metadata boosts + current-note boost); no LLM',
  retrieval: data.retrieval,
  metrics,
  misses: positives.filter((item) => !item.hit5),
  cases: positives,
  negatives: data.negatives,
}
fs.mkdirSync('docs', { recursive: true })
fs.writeFileSync('docs/chat-eval.json', JSON.stringify(report, null, 2) + '\n')
console.log(JSON.stringify({ metrics, misses: report.misses.map((item) => ({ q: item.q, expected: item.ids, got: item.hits.slice(0, 3) })) }, null, 2))
ws.close()
