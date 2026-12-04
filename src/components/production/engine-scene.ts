export type Mode = 'zcode' | 'ai' | 'tech'
export type LayerKey = 'runtime' | 'prompt' | 'loop' | 'context' | 'tools' | 'output'

export interface Point3 {
  x: number
  y: number
  z: number
}

export interface Projected {
  x: number
  y: number
  depth: number
}

export interface View {
  yaw: number
  pitch: number
}

export interface LayerDef {
  key: LayerKey
  name: string
  hint: string
}

export type PartStatus = 'keep' | 'add' | 'change' | 'remove' | 'ref'

export interface LayerPart {
  label: string
  status: PartStatus
  detail?: string
  phase?: 'pre' | 'agent'
}

export interface ModeDef {
  label: string
  role: string
  summary: string
  count: string
  signature: LayerKey
  changed: LayerKey[]
  layers: Record<LayerKey, string>
  parts: Record<LayerKey, LayerPart[]>
}

export const STAGE = { w: 1160, h: 650, ox: 560, oy: 512 }
export const TOWER = {
  w: 370,
  d: 214,
  t: 44,
  gap: 66,
  firstZ: 44,
  baseW: 452,
  baseD: 310,
  baseT: 24,
  baseZ: 2,
}
export const LOOP = { cx: -246, cy: -340, r: 118, z: 150, tube: 9 }

export const LAYERS: LayerDef[] = [
  { key: 'runtime', name: '运行时', hint: '跑在哪里' },
  { key: 'prompt', name: '配方', hint: 'system 固定 · 配方在 user' },
  { key: 'loop', name: '循环', hint: '模型 → 工具 → 观察' },
  { key: 'context', name: '上下文', hint: '消息 / 证据 / 工作区' },
  { key: 'tools', name: '工具', hint: '能做什么' },
  { key: 'output', name: '产物', hint: 'note.md 之后' },
]

export const MODES: Record<Mode, ModeDef> = {
  zcode: {
    label: 'ZCode Agent',
    role: '参照原型',
    summary: '只对照这次写笔记实际跑的 general-purpose 子代理：短提示、全部工具、多回合、文件产出。它不是产品里的模式。',
    count: '6 层参照',
    signature: 'prompt',
    changed: [],
    layers: {
      runtime: 'Electron / Node CLI',
      prompt: 'general-purpose 子代理短提示',
      loop: '原生 tool calling · 多回合 · 无 finish',
      context: '任务 + 文件；不继承主会话 110KB',
      tools: '全部工具 tools:["*"]',
      output: '写文件，调用方读取',
    },
    parts: {
      runtime: [
        { label: 'Electron / Node 宿主', status: 'ref' },
        { label: '本地 CLI 进程', status: 'ref' },
      ],
      prompt: [
        { label: 'general-purpose 短提示', status: 'ref' },
        { label: '任务直接进入', status: 'ref' },
      ],
      loop: [
        { label: '原生 tool calling', status: 'ref' },
        { label: '多回合', status: 'ref' },
        { label: '无 finish', status: 'ref' },
        { label: '不调工具即结束', status: 'ref' },
      ],
      context: [
        { label: '任务 + 文件', status: 'ref' },
        { label: '不继承 110KB 主会话', status: 'ref' },
      ],
      tools: [
        { label: 'tools:["*"] 全部工具', status: 'ref' },
        { label: '由模型选择', status: 'ref' },
      ],
      output: [
        { label: '写文件 note.md', status: 'ref' },
        { label: '调用方读取', status: 'ref' },
      ],
    },
  },
  ai: {
    label: 'AI 成稿',
    role: '通用成稿',
    summary: '在共享底座上加写作 brief、配方、素材覆盖、视觉排版和出处；system 仍是 ZCode 基座 + 输出契约。',
    count: '改动 3 层',
    signature: 'context',
    changed: ['prompt', 'context', 'output'],
    layers: {
      runtime: 'Rust 进程内 · 与底座同一运行时',
      prompt: 'system 固定；brief / 配方 / 素材规则在 user',
      loop: '同一循环 · 100 回合 / 预算 / 取消',
      context: 'workspace：material.md + note.md',
      tools: '同一 6 个本地工具 + 可选 search / MCP',
      output: 'note.md + 视觉排版 + Outbox + 出处',
    },
    parts: {
      runtime: [
        { label: 'Rust 进程内', status: 'keep' },
        { label: '单进程本地引擎', status: 'keep' },
        { label: '无 Node sidecar', status: 'keep' },
      ],
      prompt: [
        { label: '基座 system 不替换', status: 'keep' },
        { label: '输出契约', status: 'keep' },
        { label: 'AI 成稿 brief', status: 'add' },
        { label: '写作配方进 user', status: 'add' },
        { label: '素材覆盖规则', status: 'add' },
        { label: '史源清单', status: 'add' },
        { label: '无 AGENTS / skills 注入', status: 'keep' },
      ],
      loop: [
        { label: '原生 tool_calls', status: 'keep' },
        { label: '观察后回到模型', status: 'keep' },
        { label: '100 回合 / 预算 / 取消', status: 'keep' },
        { label: '无 finish', status: 'keep' },
      ],
      context: [
        { label: 'workspace 沙箱', status: 'keep' },
        { label: '任务描述', status: 'keep' },
        { label: 'material.md 直入', status: 'add' },
      ],
      tools: [
        { label: '6 个本地文件工具', status: 'keep' },
        { label: '可选 search / MCP', status: 'keep' },
        { label: '原生 tool calling', status: 'keep' },
      ],
      output: [
        { label: 'note.md', status: 'keep' },
        { label: '视觉导演 + 确定性渲染', status: 'add', detail: '8 种图型；只读正文事实' },
        { label: 'Edge QA + VL 评审', status: 'add', detail: '1120 / 575 / 350 明暗验收' },
        { label: 'Outbox 入库', status: 'keep' },
        { label: '成本 / 断点', status: 'keep' },
        { label: '出处', status: 'add', detail: '按正文 claims 生成' },
      ],
    },
  },
  tech: {
    label: '技术笔记',
    role: '技术成稿',
    summary: '在共享底座上加技术 brief、转写 / OCR / 术语前置、技术校验和视觉排版；文本源跳过画面，只做术语校正。',
    count: '改动 3 层',
    signature: 'context',
    changed: ['prompt', 'context', 'output'],
    layers: {
      runtime: 'Rust 进程内 · 与底座同一运行时',
      prompt: '技术写作 brief 进 user；system 不替换',
      loop: '同一循环；画面工具不在循环里',
      context: '转写 + 画面 OCR + 术语校正（文本源只做术语）',
      tools: '同一 6 个本地工具（画面工具在外）',
      output: 'note.md + 技术校验 + 视觉排版 + 类型',
    },
    parts: {
      runtime: [
        { label: 'Rust 进程内', status: 'keep' },
        { label: '单进程本地引擎', status: 'keep' },
        { label: '无 Node sidecar', status: 'keep' },
      ],
      prompt: [
        { label: '基座 system 不替换', status: 'keep' },
        { label: '输出契约', status: 'keep' },
        { label: '技术写作 brief', status: 'add' },
        { label: '无 AGENTS / skills 注入', status: 'keep' },
      ],
      loop: [
        { label: '同一循环', status: 'keep' },
        { label: '原生 tool_calls', status: 'keep' },
        { label: '100 回合 / 预算 / 取消', status: 'keep' },
        { label: '无 finish', status: 'keep' },
      ],
      context: [
        { label: 'workspace 沙箱', status: 'keep' },
        { label: '任务描述', status: 'keep' },
        { label: '转写稿（视频）', status: 'add', phase: 'pre' },
        { label: '画面 OCR（视频）', status: 'add', phase: 'pre' },
        { label: '术语校正（所有来源）', status: 'add', phase: 'pre' },
      ],
      tools: [
        { label: '6 个本地文件工具', status: 'keep' },
        { label: '可选 search / MCP', status: 'keep' },
        { label: '原生 tool_calls', status: 'keep' },
      ],
      output: [
        { label: 'note.md', status: 'keep' },
        { label: '视觉导演 + 确定性渲染', status: 'add', detail: '8 种图型；只读正文事实' },
        { label: 'Edge QA + VL 评审', status: 'add', detail: '1120 / 575 / 350 明暗验收' },
        { label: 'Outbox 入库', status: 'keep' },
        { label: '成本 / 断点', status: 'keep' },
        { label: '技术校验', status: 'add' },
        { label: '类型：技术笔记', status: 'add' },
      ],
    },
  },
}

export function layerZ(index: number): number {
  return TOWER.firstZ + index * TOWER.gap
}

export function project(point: Point3, view: View): Projected {
  const yaw = (view.yaw * Math.PI) / 180
  const pitch = (view.pitch * Math.PI) / 180
  const x1 = point.x * Math.cos(yaw) - point.y * Math.sin(yaw)
  const y1 = point.x * Math.sin(yaw) + point.y * Math.cos(yaw)
  return {
    x: STAGE.ox + x1,
    y: STAGE.oy - point.z * Math.cos(pitch) - y1 * Math.sin(pitch),
    depth: y1,
  }
}

export function pointsAttr(points: Projected[]): string {
  return points.map((point) => `${point.x.toFixed(1)},${point.y.toFixed(1)}`).join(' ')
}

export function insetPolygon(points: Projected[], scale: number): Projected[] {
  const cx = points.reduce((sum, point) => sum + point.x, 0) / points.length
  const cy = points.reduce((sum, point) => sum + point.y, 0) / points.length
  return points.map((point) => ({
    x: cx + (point.x - cx) * scale,
    y: cy + (point.y - cy) * scale,
    depth: point.depth,
  }))
}

export interface BoxFaces {
  top: Projected[]
  front: Projected[]
  side: Projected[]
}

export function boxTop(cx: number, cy: number, cz: number, w: number, d: number, view: View): Projected[] {
  const x0 = cx - w / 2
  const x1 = cx + w / 2
  const y0 = cy - d / 2
  const y1 = cy + d / 2
  return [
    project({ x: x0, y: y0, z: cz }, view),
    project({ x: x1, y: y0, z: cz }, view),
    project({ x: x1, y: y1, z: cz }, view),
    project({ x: x0, y: y1, z: cz }, view),
  ]
}

export function boxFaces(cx: number, cy: number, cz: number, w: number, d: number, t: number, view: View): BoxFaces {
  const x0 = cx - w / 2
  const x1 = cx + w / 2
  const y0 = cy - d / 2
  const y1 = cy + d / 2
  const zb = cz - t / 2
  const zt = cz + t / 2
  return {
    top: boxTop(cx, cy, zt, w, d, view),
    front: [
      project({ x: x0, y: y0, z: zb }, view),
      project({ x: x1, y: y0, z: zb }, view),
      project({ x: x1, y: y0, z: zt }, view),
      project({ x: x0, y: y0, z: zt }, view),
    ],
    side: [
      project({ x: x1, y: y0, z: zb }, view),
      project({ x: x1, y: y1, z: zb }, view),
      project({ x: x1, y: y1, z: zt }, view),
      project({ x: x1, y: y0, z: zt }, view),
    ],
  }
}

export function layerAnchor(index: number, view: View): Projected {
  return project({ x: TOWER.w / 2, y: 0, z: layerZ(index) }, view)
}

export function layerLeftAnchor(index: number, view: View): Projected {
  return project({ x: -TOWER.w / 2, y: 0, z: layerZ(index) }, view)
}

export function loopPoint(deg: number, view: View, radius = LOOP.r, z = LOOP.z): Projected {
  const angle = (deg * Math.PI) / 180
  return project({ x: LOOP.cx + radius * Math.cos(angle), y: LOOP.cy, z: z + radius * Math.sin(angle) }, view)
}

export function loopPath(view: View, radius = LOOP.r, z = LOOP.z): string {
  const points: Projected[] = []
  const steps = 96
  for (let i = 0; i < steps; i += 1) points.push(loopPoint((360 * i) / steps, view, radius, z))
  return `M ${points.map((point) => `${point.x.toFixed(1)} ${point.y.toFixed(1)}`).join(' L ')} Z`
}

export function loopBandPath(view: View): string {
  return `${loopPath(view, LOOP.r + LOOP.tube)} ${loopPath(view, LOOP.r - LOOP.tube)}`
}

export function loopTicks(view: View): Array<[Projected, Projected]> {
  const ticks: Array<[Projected, Projected]> = []
  for (let deg = 0; deg < 360; deg += 15) {
    const long = deg % 45 === 0
    const outer = loopPoint(deg, view, LOOP.r + LOOP.tube - (long ? 1 : 3))
    const inner = loopPoint(deg, view, LOOP.r - LOOP.tube + (long ? 1 : 3))
    ticks.push([inner, outer])
  }
  return ticks
}

export function loopHub(view: View): Projected {
  return project({ x: LOOP.cx, y: LOOP.cy, z: LOOP.z }, view)
}

export function floorGrid(view: View): Array<[Projected, Projected]> {
  const lines: Array<[Projected, Projected]> = []
  for (let x = -460; x <= 460; x += 80) {
    lines.push([project({ x, y: -340, z: 0 }, view), project({ x, y: 340, z: 0 }, view)])
  }
  for (let y = -340; y <= 340; y += 80) {
    lines.push([project({ x: -460, y, z: 0 }, view), project({ x: 460, y, z: 0 }, view)])
  }
  return lines
}
