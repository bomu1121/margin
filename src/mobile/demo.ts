import { mobileDb, setState } from './db'
import { parseNote } from '../lib/markdown'
import { noteIdForPath, noteMetadata } from './noteParser'
import type { MobileAnnotation, MobileNote } from './types'

const DEMO_NOTES = [
  {
    path: '地铁阅读/城市与时间.md',
    source: `---
标题: 城市与时间
创建日期: 2026-12-08
作者: 城市与媒介
tags:
  - 领域/城市研究
  - 主题/通勤
  - 类型/阅读笔记
人物:
  - 简·雅各布斯
时期:
  - 当代
---

# 城市与时间

## 速览

- 通勤不是生活的空白，它也在塑造一个人如何理解城市。
- 阅读真正占用的不是整块时间，而是被路线切开的注意力。
- 手机端应该让“打开、读、划线、离开”只发生在一个动作链里。
- 地铁里的连续性来自本地缓存，不来自网络质量。

## 正文

### 一段被低估的阅读时间

人们习惯把地铁时间称作碎片时间。这个说法容易让人只关注时长，却忽略了空间。车厢里的座位、扶手、噪音和换乘节奏，共同决定了一个人能不能进入文本。

对阅读工具来说，真正要保住的是连续性。上一站留下的位置、划线和批注，在下一站打开时仍然在那里。网络可以暂时消失，阅读状态不应跟着消失。

> 好的移动阅读不是把桌面版缩小，而是把一次完整动作压缩到拇指能够到达的范围内。

### 离线不是附加功能

如果每次打开笔记本都要等待索引和正文下载，地铁阅读就会被网络条件接管。移动端应先把正在读的几篇笔记、标注和检索词放进本地，再在联网时同步变化。

### 标注应该保持轻

看到一句重要的话，先划线。需要解释时再补一句批注。颜色不是装饰，它是在下一次翻阅时帮助找回注意力的线索。

## 速查

- **可用性**（usability）：完成一项任务时需要付出的理解和操作成本。
- **离线优先**（offline-first）：网络不可用时仍能完成核心任务。
`,
  },
  {
    path: '地铁阅读/如何读长文.md',
    source: `---
标题: 如何读一篇长文
创建日期: 2026-12-06
作者: 长文阅读方法
tags:
  - 领域/阅读方法
  - 主题/注意力
  - 类型/方法
---

# 如何读一篇长文

## 速览

- 先读标题、速览和小节标题，建立文章骨架。
- 不要求一次读完，给下一次回来留一个清晰入口。
- 划线记录判断发生的瞬间，批注记录判断为什么发生。

## 正文

### 先看结构

长文最难的部分往往不是句子，而是读者不知道当前段落为什么存在。先浏览小节标题，可以帮助大脑给后面的信息预留位置。

### 用问题打断

每隔几节停下来问：作者现在回答的是哪个问题？这一段证据支持了哪一句话？如果没有答案，就先把疑问写在页边。

### 留下回来的路

阅读被站台、换乘和消息打断是常态。一个可靠的阅读器应该记住位置、标注和最近读过的内容，让回来不需要重新寻找上下文。
`,
  },
  {
    path: '地铁阅读/移动研究.md',
    source: `---
标题: 移动研究工具的三个约束
创建日期: 2026-12-03
作者: 城市与媒介
tags:
  - 领域/软件设计
  - 主题/移动端
  - 类型/设计备忘
---

# 移动研究工具的三个约束

## 速览

- 首屏只服务一个任务。
- 触摸目标比信息密度更重要。
- 离线状态必须明确，但不能打断阅读。

## 正文

### 一个任务

手机阅读端不是桌面工作台的导航压缩。进入应用后，用户应该立即看到最近阅读、搜索和已经缓存的笔记，而不是制作、插件或资源管理。

### 触摸与注意力

手势区域、系统返回、软键盘和网络切换都会改变界面可用空间。交互需要围绕拇指位置设计，并允许用户在阅读中途快速退出再恢复。

### 可解释的状态

“已下载”“待同步”“上次同步失败”是三类不同状态。只用一个云朵图标会让用户无法判断现在是否安全地带走了内容。
`,
  },
]

async function createDemoNote(path: string, source: string, index: number): Promise<MobileNote> {
  const meta = noteMetadata(source, path)
  const id = await noteIdForPath(path, meta.id)
  return {
    id,
    relPath: path,
    title: meta.title,
    body: meta.body,
    text: meta.text,
    tags: meta.tags,
    people: meta.people,
    events: meta.events,
    periods: meta.periods,
    author: meta.author,
    date: meta.date,
    published: meta.published,
    chars: meta.chars,
    blobHash: `demo-${index}`,
    remoteHlc: `000000000000${index}-00000-demo`,
    updatedAt: Date.now() - index * 86_400_000,
    downloadedAt: Date.now(),
    hasAnnotations: index === 0,
  }
}

export async function seedDemoLibrary(): Promise<void> {
  const notes = await Promise.all(
    DEMO_NOTES.map((note, index) => createDemoNote(note.path, note.source, index)),
  )
  await mobileDb.transaction('rw', mobileDb.notes, mobileDb.annotations, async () => {
    await mobileDb.notes.clear()
    await mobileDb.annotations.clear()
    await mobileDb.notes.bulkPut(notes)
    const note = notes[0]
    const quote = '好的移动阅读不是把桌面版缩小'
    const parsed = parseNote(note.body)
    const matchingBlock = parsed.allBlocks.find((block) => block.text.includes(quote))
    const block = matchingBlock?.id ?? ''
    const start = matchingBlock ? Math.max(0, matchingBlock.text.indexOf(quote)) : 0
    const annotation: MobileAnnotation = {
      id: 'a-demo-mobile-reading',
      noteId: note.id,
      blockId: block,
      segments: block ? [{
        blockId: block,
        start,
        end: start + quote.length,
      }] : [],
      quote,
      body: '这里的重点是把一次完整动作留在同一个界面里。',
      kind: '标记',
      color: 'gold',
      style: 'underline',
      createdAt: Date.now() - 3_600_000,
      remoteHlc: '',
      pending: false,
    }
    await mobileDb.annotations.put(annotation)
  })
  await setState('demo', true)
}
