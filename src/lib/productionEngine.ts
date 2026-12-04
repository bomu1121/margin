import type { ProductionPrompt, ProductionTemplate } from '../types'

/**
 * The production side has two generations of pipelines:
 *
 * - Engine presets (`ai-note`, `tech-note`) run the Rust agent loop: the model
 *   reads material, calls local tools, observes results and writes note.md.
 * - Legacy pipelines (`video-note`, `long-note`, …) are single-pass LLM
 *   generations with hard-coded stages.
 *
 * The UI should present the engine as the product and the legacy pipelines as
 * a compatibility shelf, not as equal peers.
 */
export const ENGINE_TEMPLATE_IDS = ['ai-note', 'tech-note'] as const
export type EngineTemplateId = (typeof ENGINE_TEMPLATE_IDS)[number]

export interface EnginePreset {
  id: EngineTemplateId
  name: string
  role: string
  description: string
  instruction: string
  context: string
  tools: string
  output: string
  accent: 'blue' | 'gold'
}

export const ENGINE_PRESETS: EnginePreset[] = [
  {
    id: 'ai-note',
    name: 'AI 成稿',
    role: '分析稿',
    description: '素材直接进引擎：引擎自己读素材、整理证据、决定段落、写完整篇笔记；正文写完后由独立视觉阶段排版配图。',
    instruction: '默认写作配方 + 可选额外要求',
    context: 'material.md、任务描述、可选搜索结果',
    tools: '6 个本地工具，按需调用',
    output: 'note.md → 视觉排版 → 入库 → 出处',
    accent: 'blue',
  },
  {
    id: 'tech-note',
    name: '技术笔记',
    role: '画面优先',
    description: '有画面时先读 OCR，再校正术语，然后把原始素材交给同一个 Agent；文本源只做术语校正，正文写完后由独立视觉阶段排版配图。',
    instruction: '技术写作 brief（走 user 消息，system 不替换）',
    context: '转写、画面 OCR、术语表、任务描述',
    tools: '同一套本地工具 + 画面证据',
    output: 'note.md → 技术校验 → 视觉排版 → 入库',
    accent: 'gold',
  },
]

export const ENGINE_TOOLS = [
  { name: 'read_file', label: '读文件' },
  { name: 'write_file', label: '写文件' },
  { name: 'edit_file', label: '改文件' },
  { name: 'list_dir', label: '列目录' },
  { name: 'bash', label: '执行命令' },
  { name: 'fetch_url', label: '抓网页' },
]

export const ENGINE_POLICY = [
  { label: '运行位置', value: 'Rust 进程内，不需要常驻窗口' },
  { label: '回合上限', value: '100 回合，无 finish 工具' },
  { label: '结束条件', value: '模型不再调用工具即结束' },
  { label: '取消', value: '任务取消会终止当前模型与工具调用' },
  { label: '模式差异', value: '体裁 brief 与写作配方走 user 消息，system 恒为 ZCode 基座 + 输出契约' },
  { label: '预处理', value: '只做 ASR、OCR、术语匹配等确定性步骤，不在 Agent 前再跑一次 LLM' },
  { label: '视觉阶段', value: 'Agent 写完后独立导演 + Rust 渲染；Edge 验 1120 / 575 / 350 明暗几何，VL 评审失败只剔除单图' },
  { label: '上下文', value: '仅 workspace 内的素材，不注入主会话历史' },
  { label: '可选能力', value: '联网搜索、MCP 工具按配置追加' },
]

export function isEngineTemplate(id: string): id is EngineTemplateId {
  return (ENGINE_TEMPLATE_IDS as readonly string[]).includes(id)
}

export function engineTemplates(list: ProductionTemplate[]): ProductionTemplate[] {
  const order = new Map(ENGINE_TEMPLATE_IDS.map((id, index) => [id, index]))
  return list
    .filter((item) => isEngineTemplate(item.id))
    .sort((left, right) => (order.get(left.id as EngineTemplateId) ?? 0) - (order.get(right.id as EngineTemplateId) ?? 0))
}

export function legacyTemplates(list: ProductionTemplate[]): ProductionTemplate[] {
  return list.filter((item) => !isEngineTemplate(item.id))
}

const TEXT_SKIPPED_STAGES = new Set(['转写', '画面', '画面识别'])

/**
 * The backend drops transcription and screen OCR for pasted text. Keep the
 * visible pipeline on the same rule so the wizard never promises work that
 * will not run.
 */
export function pipelineFor(template: ProductionTemplate, sourceKind: string): string[] {
  if (sourceKind !== 'text') return template.pipeline
  return template.pipeline.filter((item) => !TEXT_SKIPPED_STAGES.has(item))
}

export function enginePreset(id: string): EnginePreset | undefined {
  return ENGINE_PRESETS.find((item) => item.id === id)
}

/**
 * Prompt names are the selection key, and a custom prompt shadows a builtin
 * with the same name. Keep one entry per name and prefer the custom one so
 * the UI resolves the same text the backend will run.
 */
export function promptEntries(list: ProductionPrompt[]): ProductionPrompt[] {
  const byName = new Map<string, ProductionPrompt>()
  for (const item of list) {
    const existing = byName.get(item.name)
    if (!existing || (!item.builtin && existing.builtin)) byName.set(item.name, item)
  }
  return [...byName.values()]
}

export function promptNames(list: ProductionPrompt[]): string[] {
  return promptEntries(list).map((item) => item.name)
}

export function promptByName(list: ProductionPrompt[], name: string): ProductionPrompt | undefined {
  return promptEntries(list).find((item) => item.name === name)
}

/**
 * Pick the mode to preselect in the wizard. A stored default wins while it is
 * still available; otherwise fall back to the engine instead of whatever
 * legacy template happens to sort first.
 */
export function preferredTemplateId(list: ProductionTemplate[], preferred: string): string {
  if (preferred && list.some((item) => item.id === preferred)) return preferred
  const engine = engineTemplates(list)
  if (engine.some((item) => item.id === 'ai-note')) return 'ai-note'
  return engine[0]?.id ?? list[0]?.id ?? 'ai-note'
}
