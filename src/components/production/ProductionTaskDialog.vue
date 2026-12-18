<script setup lang="ts">
import { computed, nextTick, onBeforeUnmount, onMounted, ref, watch } from 'vue'
import { useRouter } from 'vue-router'
import {
  Check,
  CircleAlert,
  Copy,
  Download,
  ExternalLink,
  FileText,
  History,
  LoaderCircle,
  MoreHorizontal,
  Pencil,
  Play,
  RotateCcw,
  Square,
  Trash2,
  Wrench,
  X,
} from 'lucide-vue-next'

import * as api from '../../lib/api'
import { useModalDialog } from '../../lib/modalDialog'
import { renderRichText } from '../../lib/richText'
import { buildRunNodes, stepLabel, type RunNode } from '../../lib/runModel'
import {
  formatBytes,
  formatDate,
  formatDuration,
  formatTokens,
  progressOf,
  sourceSummary,
  displayError,
  statusClass,
  jobStatusLabel,
  templateById,
} from '../../lib/production'
import {
  deleteProduction,
  production,
  refreshJobs,
  resumeProduction,
  retryProduction,
  upsertJob,
} from '../../stores/production'
import type { Fact, ProductionDrillItem, ProductionJob, ProductionJobDetail, ProductionLog, ProductionResumeInfo, ProductionRunArtifact, ProductionRunGraph, ProductionVersion } from '../../types'

interface ActivityToolView {
  id: string
  name: string
  label: string
  target: string
  excerpt: string
}

interface ActivityEntryView {
  id: string
  kind: 'start' | 'round' | 'progress' | 'review' | 'result' | 'artifact' | 'system' | 'section' | 'warning' | 'error' | 'message'
  title: string
  detail: string
  time: string
  raw: string
  status?: string
  tokens?: { input: number; output: number }
  tools?: ActivityToolView[]
  progress?: { current: number; total: number }
  score?: string
  verdict?: string
  artifact?: ProductionRunArtifact
}

const props = defineProps<{ jobId: string }>()
const emit = defineEmits<{ close: [] }>()
const router = useRouter()

const detail = ref<ProductionJobDetail | null>(null)
const runGraph = ref<ProductionRunGraph | null>(null)
const graphLoading = ref(false)
const artifactPreview = ref<{ artifact: ProductionRunArtifact; text: string } | null>(null)
const artifactLoading = ref(false)
const artifactCopied = ref(false)
const artifactCopyError = ref('')
const artifactReadError = ref('')
const artifactView = ref<'preview' | 'source'>('preview')
const taskMoreOpen = ref(false)
const noteDocumentRef = ref<HTMLElement | null>(null)
const selectedStageKey = ref('')
const stagePicked = ref(false)
const logScope = ref<'stage' | 'all'>('stage')
const logRef = ref<HTMLElement | null>(null)
const logStick = ref(true)
// Programmatic scroll also fires `scroll`; without this flag it can briefly look
// like the user scrolled away and make the "jump to latest" pill flicker.
let logAutoScrolling = false
const loading = ref(false)
const error = ref('')
const activeTab = ref('run')
const lastResultTab = ref('')
const tabInitialized = ref(false)
const quizChoices = ref<Record<string, number>>({})
const renaming = ref(false)
const renameValue = ref('')
const renameInput = ref<HTMLInputElement | null>(null)
const confirmDelete = ref(false)
const detailLoading = ref(false)
const versions = ref<ProductionVersion[]>([])
const versionLoading = ref(false)
const versionError = ref('')
const selectedVersionId = ref('')
const versionBody = ref('')
const versionView = ref<'preview' | 'source'>('preview')

function versionPreviewBody(value: string): string {
  if (!value.startsWith('---')) return value
  const end = value.indexOf('\n---', 3)
  if (end < 0) return value
  return value.slice(end + 4).replace(/^\s*\n/, '')
}
const versionBodyLoading = ref(false)
const confirmRestoreId = ref('')
const restoreNotice = ref('')
const resumeInfo = ref<ProductionResumeInfo | null>(null)
const resumeInfoLoading = ref(false)
const resumeLoading = ref(false)
const confirmRerun = ref(false)
const traceFacts = ref<Fact[]>([])
const traceFactsLoading = ref(false)
const traceFactsError = ref('')
let pollTimer: number | undefined
let copyTimer: number | undefined
let artifactLoadToken = 0

const job = computed<ProductionJob | null>(() => {
  return production.jobs.find((item) => item.id === props.jobId) ?? detail.value?.job ?? null
})
const template = computed(() => (job.value ? templateById(production.templates, job.value.templateId) : undefined))
const result = computed(() => job.value?.result ?? null)
const hasNote = computed(() => Boolean(result.value?.body?.trim()))
const tabs = computed(() => {
  const items: Array<{ id: string; label: string }> = []
  // The note and the run are deliberately separate: one is the reading surface,
  // the other is the evidence surface. Neither repeats the other's summary.
  // Keep 运行 first: the note tab appears only after publish, and inserting it
  // before 运行 used to shift every tab (and the active underline) mid-run.
  items.push({ id: 'run', label: '运行' })
  if (hasNote.value) items.push({ id: 'note', label: '笔记' })
  if ((result.value?.variants.length ?? 0) >= 2) items.push({ id: 'compare', label: '对照' })
  if (result.value?.mindmap) items.push({ id: 'mindmap', label: '思维导图' })
  if ((result.value?.drill.length ?? 0) > 0) items.push({ id: 'drill', label: '练一练' })
  if ((result.value?.trace.length ?? 0) > 0) items.push({ id: 'trace', label: '溯源' })
  items.push({ id: 'usage', label: '用量' })
  if (hasNote.value && job.value?.noteId) items.push({ id: 'versions', label: '版本' })
  return items
})
const resultTabs = computed(() => tabs.value.filter((item) => !['run', 'usage'].includes(item.id)))
const primaryResultTab = computed(() => resultTabs.value[0]?.id ?? '')
const topTab = computed(() => {
  if (activeTab.value === 'run') return 'run'
  if (activeTab.value === 'usage') return 'usage'
  return 'result'
})
const currentTab = computed(() => (
  tabs.value.some((item) => item.id === activeTab.value)
    ? activeTab.value
    : (hasNote.value ? 'note' : 'run')
))
const selectedVersion = computed(() => versions.value.find((item) => item.id === selectedVersionId.value))
const tokens = computed(() => (job.value?.usage.promptTokens ?? 0) + (job.value?.usage.completionTokens ?? 0))
const isActive = computed(() => ['running', 'queued'].includes(job.value?.status ?? ''))
const doneStepCount = computed(() => job.value?.steps.filter((step) => step.status === 'done').length ?? 0)
const runningStep = computed(() => job.value?.steps.find((step) => step.status === 'running') ?? null)
const stages = computed<RunNode[]>(() => (job.value ? buildRunNodes(job.value, runGraph.value) : []))
const stageGroups = computed(() => {
  const groups: Array<{ key: string; label: string; stages: RunNode[] }> = []
  for (const stage of stages.value) {
    let group = groups.find((item) => item.key === stage.phase.key)
    if (!group) {
      group = { key: stage.phase.key, label: stage.phase.label, stages: [] }
      groups.push(group)
    }
    group.stages.push(stage)
  }
  return groups
})
const autoStageKey = computed(() => {
  if (!stages.value.length) return ''
  const running = stages.value.find((stage) => stage.status === 'running')
  if (running) return running.key
  const failed = stages.value.find((stage) => ['error', 'interrupted', 'cancelled'].includes(stage.status))
  if (failed) return failed.key
  const agent = stages.value.find((stage) => stage.key === 'agent_note')
  if (agent) return agent.key
  const publish = stages.value.find((stage) => stage.key === 'publish')
  if (publish) return publish.key
  const withArtifacts = [...stages.value].reverse().find((stage) => stage.artifacts.length)
  return withArtifacts?.key ?? stages.value[stages.value.length - 1]?.key ?? ''
})
const selectedStage = computed(() => stages.value.find((stage) => stage.key === selectedStageKey.value) ?? null)
const selectedStageLogs = computed(() => {
  const stage = selectedStage.value
  if (!stage || stage.stepIndex < 0) return []
  return (detail.value?.logs ?? []).filter((log) => log.stepIndex === stage.stepIndex)
})
const stageArtifacts = computed(() => selectedStage.value?.artifacts ?? [])
const activityEntries = computed(() => {
  if (logScope.value === 'all') return buildActivityEntries(detail.value?.logs ?? [], '')
  const stage = selectedStage.value
  if (!stage) return []
  let entries = buildActivityEntries(selectedStageLogs.value, stage.key)
  if (!entries.length) entries = buildStageFallbackEntries(stage)
  return entries
})
const activitySubtitle = computed(() => (
  logScope.value === 'all'
    ? '按执行阶段查看全部记录'
    : selectedStage.value
      ? `${selectedStage.value.label}的执行过程`
      : '当前阶段的执行过程'
))
const activityStats = computed(() => {
  const entries = activityEntries.value.filter((entry) => entry.kind !== 'section')
  const rounds = entries.filter((entry) => entry.kind === 'round')
  const reviews = entries.filter((entry) => entry.kind === 'review')
  const tools = rounds.reduce((count, entry) => count + (entry.tools?.length ?? 0), 0)
  const input = rounds.reduce((count, entry) => count + (entry.tokens?.input ?? 0), 0)
  const output = rounds.reduce((count, entry) => count + (entry.tokens?.output ?? 0), 0)
  const issues = entries.filter((entry) => ['warning', 'error'].includes(entry.kind)).length
  const progress = [...entries].reverse().find((entry) => entry.progress)?.progress
  const plannedImages = entries
    .map((entry) => entry.detail.match(/计划\s+(\d+)\s+张图/)?.[1])
    .find(Boolean)
  const transcriptChars = entries
    .map((entry) => entry.detail.match(/(?:共\s+)?([\d,]+)\s*字/)?.[1])
    .find(Boolean)
  const stats: Array<{ label: string; value: string }> = []
  if (rounds.length) stats.push({ label: '模型回合', value: String(rounds.length) })
  if (tools) stats.push({ label: '工具调用', value: String(tools) })
  if (input || output) stats.push({ label: 'Tokens', value: formatTokens(input + output) })
  if (progress) stats.push({ label: '完成片段', value: `${progress.current} / ${progress.total}` })
  if (transcriptChars) stats.push({ label: '转写量', value: `${Number(transcriptChars.replace(/,/g, '')).toLocaleString()} 字` })
  if (plannedImages) stats.push({ label: '计划配图', value: `${plannedImages} 张` })
  if (reviews.length) stats.push({ label: '审美评审', value: `${reviews.length} 次` })
  if (issues) stats.push({ label: '需关注', value: String(issues) })
  if (logScope.value === 'stage' && selectedStage.value?.artifacts.length) {
    stats.push({ label: '阶段产物', value: `${selectedStage.value.artifacts.length} 个` })
  }
  const duration = selectedStage.value ? activityDuration(selectedStage.value) : ''
  if (logScope.value === 'stage' && duration && stats.length < 5) {
    stats.push({ label: '耗时', value: duration })
  }
  if (!stats.length && entries.length) stats.push({ label: '活动', value: String(entries.length) })
  return stats.slice(0, 6)
})
const transcriptArtifact = computed(() => (
  stageArtifacts.value.find((artifact) => /^transcript-\d+\.md$/i.test(artifact.name)) ?? null
))
const artifactExtension = computed(() => (
  artifactPreview.value?.artifact.name.split('.').pop()?.toLowerCase() ?? ''
))
const artifactIsMarkdown = computed(() => ['md', 'markdown'].includes(artifactExtension.value))
const artifactDisplayText = computed(() => {
  const text = artifactPreview.value?.text ?? ''
  if (!text || artifactExtension.value !== 'json') return text
  try {
    return JSON.stringify(JSON.parse(text), null, 2)
  } catch {
    return text
  }
})
const artifactLineCount = computed(() => (
  artifactDisplayText.value ? artifactDisplayText.value.split(/\r?\n/).length : 0
))
const artifactTypeLabel = computed(() => {
  return artifactTypeOf(artifactPreview.value?.artifact.name ?? '')
})
const artifactMetaSummary = computed(() => {
  const artifact = artifactPreview.value?.artifact
  if (!artifact) return []
  let meta: Record<string, unknown> = {}
  try {
    meta = JSON.parse(artifact.meta || '{}') as Record<string, unknown>
  } catch {
    meta = {}
  }
  const values: string[] = []
  if (typeof meta.chars === 'number') values.push(`${meta.chars.toLocaleString()} 字`)
  if (typeof meta.rounds === 'number') values.push(`${meta.rounds} 回合`)
  if (typeof meta.visuals === 'number') values.push(`${meta.visuals} 张配图`)
  if (typeof meta.notePath === 'string' && meta.notePath) values.push(meta.notePath.split('/').pop() ?? meta.notePath)
  return values
})
const runHeroLabel = computed(() => {
  if (!job.value) return ''
  if (job.value.status === 'queued') return '排队中'
  if (job.value.status === 'running') return runningLabel.value
  if (job.value.status === 'success') return '制作完成'
  if (job.value.status === 'error') return '制作失败'
  if (job.value.status === 'cancelled') return '已取消'
  if (job.value.status === 'interrupted') return '任务被中断'
  return jobStatusLabel(job.value)
})
const runHeroDetail = computed(() => {
  if (!job.value) return ''
  if (job.value.status === 'running' || job.value.status === 'queued') return runningDetail.value
  if (job.value.status === 'success') return '每一步都保留了可查看的产物和日志，可在左侧逐段校对。'
  if (job.value.status === 'error') return displayError(job.value.error) || '某个步骤失败。'
  return job.value.status === 'cancelled' ? '这次制作被取消；已完成的阶段仍可查看。' : '应用在运行中退出；已完成的阶段仍可查看。'
})
const runningDetail = computed(() => {
  const step = runningStep.value
  if (step?.detail) return step.detail
  if (step) return `${stepLabel(step.key, step.label)}进行中`
  return job.value?.currentStep?.trim() || (job.value?.status === 'queued' ? '等待开始…' : '正在准备素材…')
})
// One fixed-height line in the header carries the live step. Keeping it to a
// single line (CSS clamps it) is what stops the sheet from resizing as stage
// details get longer or shorter.
const headerRunLine = computed(() => {
  if (!job.value) return ''
  if (!isActive.value) return runHeroDetail.value
  return runHeroLabel.value
})
const costBreakdown = computed(() => detail.value?.cost ?? null)
const costText = computed(() => {
  const cost = job.value?.usage.estimatedCost ?? 0
  return cost ? `¥${cost.toFixed(2)}` : '—'
})
const costNote = computed(() => {
  const breakdown = costBreakdown.value
  if (!breakdown) return ''
  if (!breakdown.fullyPriced) return breakdown.asrPriced ? 'AI 未计价' : 'ASR 未计价'
  const ai = breakdown.aiCostSource === 'provider' ? 'AI 服务商实报' : 'AI 目录估算'
  return `${ai} + ASR 估算`
})

function formatCost(value: number): string {
  return `¥${value.toFixed(4)}`
}
const sourceAuthor = computed(() => {
  const source = job.value?.source
  if (!source || (source.kind !== 'bili' && source.kind !== 'favorites')) return ''
  return source.videos[0]?.author || ''
})
const noteTitle = computed(() => {
  const body = result.value?.body ?? ''
  const line = body.split('\n').find((item) => item.startsWith('# '))
  return line?.slice(2).trim() || job.value?.title || ''
})
// Note titles often differ from the task title only by trailing punctuation;
// treat those as the same title so the note tab does not print it twice.
const noteTitleDiffers = computed(() => {
  const strip = (value: string) => value.trim().replace(/[。！？!?.,，、；;：:\s]+$/, '')
  return strip(noteTitle.value) !== strip(job.value?.title ?? '')
})
const runningLabel = computed(() => {
  const current = job.value
  if (!current) return ''
  if (current.status === 'queued') return '排队中'
  const step = (current.currentStep || '').trim()
  if (!step) return '正在处理'
  return /^[A-Za-z0-9]/.test(step) ? `正在 ${step}` : `正在${step}`
})
const elapsedSeconds = computed(() => {
  const current = job.value
  if (!current?.startedAt) return 0
  const end = current.finishedAt || Date.now()
  return Math.max(0, (end - current.startedAt) / 1000)
})
const noteFile = computed(() => {
  const rel = job.value?.noteRelPath || ''
  return rel.split('/').filter(Boolean).pop() || ''
})
const noteDir = computed(() => {
  const parts = (job.value?.noteRelPath || '').split('/').filter(Boolean)
  parts.pop()
  return parts.join('/')
})

const bodyWithoutTitle = computed(() => (result.value?.body ?? '').replace(/^#\s+.*(?:\r?\n)+/, ''))
const noteOutline = computed(() => {
  const headings = [...bodyWithoutTitle.value.matchAll(/^(#{1,3})\s+(.+)$/gm)]
  return headings.map((match) => ({
    level: match[1].length,
    label: match[2].replace(/[*_`]/g, '').trim(),
  }))
})
const mindmapOutline = computed(() => (
  (result.value?.mindmap ?? '')
    .split(/\r?\n/)
    .map((line) => line.trim())
    .filter(Boolean)
    .slice(0, 48)
))
const traceEvidenceCount = computed(() => traceFacts.value.reduce((total, fact) => total + fact.evidence.length, 0))
const traceVerifiedCount = computed(() => traceFacts.value.filter((fact) => fact.status === 'verified').length)
const traceReviewCount = computed(() => traceFacts.value.filter((fact) => ['candidate', 'disputed'].includes(fact.status)).length)

const renderMarkdown = renderRichText

function selectTopTab(next: 'run' | 'result' | 'usage'): void {
  taskMoreOpen.value = false
  if (next === 'run') {
    selectTab('run')
    return
  }
  if (next === 'usage') {
    selectTab('usage')
    return
  }
  const remembered = resultTabs.value.some((tab) => tab.id === lastResultTab.value)
    ? lastResultTab.value
    : primaryResultTab.value
  if (remembered) selectTab(remembered)
}

function scrollToNoteHeading(label: string): void {
  const root = noteDocumentRef.value
  if (!root) return
  const heading = [...root.querySelectorAll<HTMLElement>('h1, h2, h3')]
    .find((item) => item.textContent?.trim() === label)
  heading?.scrollIntoView({ block: 'start', behavior: 'smooth' })
}

function activityTime(log: ProductionLog): string {
  return formatDate(log.createdAt).slice(6)
}

function activityEntry(log: ProductionLog, overrides: Partial<ActivityEntryView> = {}): ActivityEntryView {
  const kind = log.level === 'error' ? 'error' : log.level === 'warn' ? 'warning' : 'message'
  const message = log.message.trim()
  return {
    id: `log-${log.id}`,
    kind,
    title: message.split('\n')[0] || `日志 ${log.id}`,
    detail: '',
    time: activityTime(log),
    raw: message,
    ...overrides,
  }
}

function syntheticActivityEntry(
  id: string,
  kind: ActivityEntryView['kind'],
  title: string,
  detail: string,
  timestamp: number,
): ActivityEntryView {
  return {
    id,
    kind,
    title,
    detail,
    time: timestamp ? formatDate(timestamp).slice(6) : '—',
    raw: '',
  }
}

function buildStageFallbackEntries(stage: RunNode): ActivityEntryView[] {
  const entries: ActivityEntryView[] = []
  if (stage.startedAt) {
    entries.push(syntheticActivityEntry(
      `stage-start-${stage.key}`,
      'start',
      '开始执行',
      stage.label,
      stage.startedAt,
    ))
  }
  if (['done', 'error', 'interrupted', 'cancelled', 'skipped'].includes(stage.status)) {
    entries.push(syntheticActivityEntry(
      `stage-end-${stage.key}`,
      stage.status === 'error' || stage.status === 'interrupted' ? 'error' : 'result',
      stage.status === 'done' ? '阶段完成' : stage.status === 'skipped' ? '阶段已跳过' : '阶段结束',
      stage.error || stage.summary || stepStatusLabel(stage.status),
      stage.endedAt,
    ))
  }
  for (const artifact of stage.artifacts) {
    const entry = syntheticActivityEntry(
      `stage-artifact-${artifact.id}`,
      'artifact',
      artifact.name,
      `阶段产物 · ${formatBytes(artifact.bytes)}`,
      artifact.createdAt,
    )
    entry.artifact = artifact
    entries.push(entry)
  }
  return entries
}

function taskLevelEntry(log: ProductionLog): ActivityEntryView | null {
  if (log.stepIndex !== null) return null
  const message = log.message.trim()
  if (/^自动打标：/.test(message)) {
    return activityEntry(log, {
      kind: 'system',
      title: '内容标签已生成',
      detail: message.replace(/^自动打标：/, ''),
    })
  }
  if (/^入库位置：/.test(message)) {
    return activityEntry(log, {
      kind: 'system',
      title: `归入「${message.replace(/^入库位置：/, '').trim()}」`,
      detail: '笔记入库位置已记录',
    })
  }
  if (/自动归类/.test(message)) {
    return activityEntry(log, {
      kind: 'system',
      title: '自动归档完成',
      detail: message,
    })
  }
  return null
}

function toolLabel(name: string, header: string): string {
  if (name === 'read_file') return header.includes('note.md') ? '检查笔记草稿' : '读取素材'
  if (name === 'write_file') return '写入笔记草稿'
  if (name === 'edit_file') return '修订笔记草稿'
  if (name === 'search_web') return '联网检索'
  if (name === 'fetch_url') return '读取网页'
  if (name === 'list_files') return '查看工作区'
  return `调用 ${name}`
}

function parseToolHeader(name: string, value: string): { target: string; excerpt: string } {
  const [header = '', ...body] = value.trim().split(/\r?\n/)
  const compactHeader = header.replace(/^·\s*/, '').trim()
  let target = compactHeader
  if (name === 'write_file' || name === 'edit_file') {
    target = compactHeader.replace(/^已(?:写|改)\s*/, '').trim()
  }
  return {
    target: target || '工作区文件',
    excerpt: body.join('\n').trim(),
  }
}

function roundOutcome(tools: ActivityToolView[]): string {
  if (tools.some((tool) => tool.name === 'edit_file')) return '修订笔记草稿'
  if (tools.some((tool) => tool.name === 'write_file')) return '写入笔记草稿'
  if (tools.some((tool) => tool.name === 'read_file' && tool.target.includes('note.md'))) return '检查笔记草稿'
  if (tools.some((tool) => tool.name === 'read_file')) return '阅读与整理素材'
  if (tools.some((tool) => ['search_web', 'fetch_url'].includes(tool.name))) return '补充外部资料'
  if (tools.some((tool) => tool.name === 'list_files')) return '查看工作区'
  if (tools.length) return '调用工具继续写作'
  return '整理成稿'
}

function buildAgentActivity(logs: ProductionLog[]): ActivityEntryView[] {
  const entries: ActivityEntryView[] = []
  let currentRound: ActivityEntryView | null = null
  let roundNumber = 0

  for (const log of logs) {
    const message = log.message.trim()
    const taskLevel = taskLevelEntry(log)
    if (taskLevel) {
      entries.push(taskLevel)
      continue
    }
    if (/^引擎第 \d+ 回合：请求模型$/.test(message)) continue

    const model = message.match(/^#(\d+)\s+model\s*·\s*(\d+)\/(\d+)\s+tok/i)
    if (model) {
      roundNumber += 1
      currentRound = activityEntry(log, {
        id: `round-${log.id}`,
        kind: 'round',
        title: `第 ${roundNumber} 轮`,
        detail: '模型完成本轮推理',
        tokens: { input: Number(model[2]), output: Number(model[3]) },
        tools: [],
      })
      entries.push(currentRound)
      continue
    }

    const tool = message.match(/^#(\d+)\s+([a-z_]+)(.*)$/is)
    if (tool) {
      if (!currentRound) {
        currentRound = activityEntry(log, {
          id: `round-${log.id}`,
          kind: 'round',
          title: '模型与工具',
          detail: '',
          tools: [],
        })
        entries.push(currentRound)
      }
      const name = tool[2]
      const parsed = parseToolHeader(name, tool[3] ?? '')
      currentRound.tools?.push({
        id: `tool-${log.id}`,
        name,
        label: toolLabel(name, parsed.target),
        target: parsed.target,
        excerpt: parsed.excerpt,
      })
      continue
    }

    if (/AI 成稿.*完成|引擎完成/.test(message)) {
      const summary = message.match(/(\d+)\s*回合，([\d,]+)\/([\d,]+)\s*tokens/i)
      entries.push(activityEntry(log, {
        kind: 'result',
        title: 'AI 成稿完成',
        detail: summary
          ? `${summary[1]} 轮模型调用 · 输入 ${summary[2]} · 输出 ${summary[3]} tokens`
          : message,
      }))
      continue
    }
    if (/^已启动 AI 成稿/.test(message)) {
      entries.push(activityEntry(log, {
        kind: 'start',
        title: '开始生成正文',
        detail: '模型会读取素材、写草稿并按产出校验继续修订。',
      }))
      continue
    }
    if (/产出校验未通过|请求模型修复|达到最大回合|token 预算耗尽/i.test(message)) {
      entries.push(activityEntry(log, { kind: log.level === 'error' ? 'error' : 'warning' }))
      continue
    }
    if (message.length > 280 || message.includes('\n')) {
      const [title, ...rest] = message.split('\n')
      entries.push(activityEntry(log, {
        kind: log.level === 'warn' ? 'warning' : 'result',
        title,
        detail: rest.join('\n').trim().slice(0, 240),
      }))
      continue
    }
    entries.push(activityEntry(log))
  }
  for (const entry of entries) {
    if (entry.kind !== 'round') continue
    const tools = entry.tools ?? []
    entry.title = `${entry.title} · ${roundOutcome(tools)}`
    entry.detail = tools.length
      ? `${tools.length} 次工具调用，相关输入和返回已折叠在下方。`
      : '本轮没有调用工具，模型正在整理并确认成稿。'
  }
  return entries
}

function buildTranscribeActivity(logs: ProductionLog[]): ActivityEntryView[] {
  const entries: ActivityEntryView[] = []
  let progress: ActivityEntryView | null = null
  let activeAudio = ''

  for (const log of logs) {
    const message = log.message.trim()
    const taskLevel = taskLevelEntry(log)
    if (taskLevel) {
      entries.push(taskLevel)
      continue
    }
    if (/^开始转写：/.test(message)) {
      entries.push(activityEntry(log, {
        kind: 'start',
        title: '开始转写',
        detail: message.replace(/^开始转写：/, ''),
      }))
      continue
    }
    const segment = message.match(/^识别第\s+(\d+)\/(\d+)\s+段/)
    if (segment) {
      const current = Number(segment[1])
      const total = Number(segment[2])
      if (!progress) {
        progress = activityEntry(log, {
          id: `progress-${log.id}`,
          kind: 'progress',
          title: activeAudio ? `音频 ${activeAudio} · 分段识别` : '分段识别',
          detail: `正在识别第 ${current} / ${total} 段`,
          progress: { current, total },
        })
        entries.push(progress)
      } else {
        progress.progress = { current, total }
        progress.detail = current >= total
          ? `已识别全部 ${total} 段，正在合并文字`
          : `正在识别第 ${current} / ${total} 段`
        progress.time = activityTime(log)
      }
      continue
    }
    const audio = message.match(/^音频\s+(\d+\/\d+)\s+已就绪[，,]\s*(.*)$/)
    if (audio) {
      activeAudio = audio[1]
      progress = null
      entries.push(activityEntry(log, {
        kind: 'message',
        title: `音频 ${audio[1]} 已切分`,
        detail: audio[2].replace(/^切成\s*/, '已切成 '),
      }))
      continue
    }
    if (/^转写稿\s+\d+/.test(message)) {
      const chars = message.match(/（(\d+)\s*字）/)?.[1]
      entries.push(activityEntry(log, {
        kind: 'artifact',
        title: '转写稿已保存',
        detail: chars ? `${Number(chars).toLocaleString()} 字，全文保留在阶段产物中。` : '全文已保存到阶段产物。',
      }))
      continue
    }
    if (/^转写分段\s+\d+\s+段/.test(message)) {
      entries.push(activityEntry(log, {
        kind: 'result',
        title: '转写完整性检查',
        detail: message.replace(/^转写分段\s+\d+\s+段[，,]\s*/, ''),
      }))
      continue
    }
    if (/已取消|失败|拒绝|覆盖不足/.test(message) || log.level === 'error') {
      entries.push(activityEntry(log, { kind: 'error' }))
      continue
    }
    if (log.level === 'warn') {
      entries.push(activityEntry(log, { kind: 'warning' }))
      continue
    }
    entries.push(activityEntry(log))
  }
  return entries
}

function buildVisualActivity(logs: ProductionLog[]): ActivityEntryView[] {
  return logs.map((log) => {
    const message = log.message.trim()
    const taskLevel = taskLevelEntry(log)
    if (taskLevel) return taskLevel
    const review = message.match(/^视觉评审\s+#(\d+)：([\d.]+)\/5\s*·\s*(keep|revise)/i)
    if (review) {
      return activityEntry(log, {
        kind: 'review',
        title: `配图 ${review[1]} · 审美评审`,
        detail: review[3] === 'keep' ? '达到采用标准' : '需要重新排版',
        score: `${review[2]}/5`,
        verdict: review[3] === 'keep' ? '通过' : '重排',
      })
    }
    if (/^视觉评审\s+#\d+\s+问题：/.test(message)) {
      return activityEntry(log, {
        kind: 'warning',
        title: '视觉评审提出修改意见',
        detail: message.replace(/^视觉评审\s+#\d+\s+问题：/, ''),
      })
    }
    if (/视觉排版完成/.test(message)) {
      return activityEntry(log, { kind: 'result', title: '视觉排版完成', detail: message.replace(/^视觉排版完成：/, '') })
    }
    if (/视觉导演：计划/.test(message)) {
      return activityEntry(log, { kind: 'result', title: '配图方案已确定', detail: message.replace(/^视觉导演：/, '') })
    }
    if (/视觉导演：分析正文/.test(message)) {
      return activityEntry(log, { kind: 'start', title: '开始规划配图', detail: '分析正文结构与配图需求' })
    }
    if (/^视觉 Skill：/.test(message)) {
      return activityEntry(log, { kind: 'start', title: '启动视觉 Skill', detail: message.replace(/^视觉 Skill：/, '') })
    }
    if (/^使用视觉 Skill：/.test(message)) {
      return activityEntry(log, { kind: 'system', title: '本次视觉 Skill', detail: message.replace(/^使用视觉 Skill：/, '') })
    }
    if (/^审美评审：/.test(message)) {
      return activityEntry(log, { kind: 'system', title: '启动审美评审', detail: message.replace(/^审美评审：/, '') })
    }
    if (/^审美评审（Skill/.test(message)) {
      return activityEntry(log, { kind: 'system', title: '启动审美评审', detail: message })
    }
    if (/审美评审要求重排/.test(message)) {
      return activityEntry(log, { kind: 'warning', title: '正在重新排版', detail: message })
    }
    if (/不可用|失败|降级/.test(message)) {
      return activityEntry(log, { kind: 'warning' })
    }
    if (log.level === 'error') return activityEntry(log, { kind: 'error' })
    if (log.level === 'warn') return activityEntry(log, { kind: 'warning' })
    return activityEntry(log)
  })
}

function buildRefineActivity(logs: ProductionLog[]): ActivityEntryView[] {
  return logs.map((log) => {
    const message = log.message.trim()
    const taskLevel = taskLevelEntry(log)
    if (taskLevel) return taskLevel
    const summary = message.match(/^术语校正\s+\d+：(\d+)\s+处(?:变更|校正)，(\d+)\s+条待确认/)
    if (summary) {
      return activityEntry(log, {
        kind: 'result',
        title: '术语校正完成',
        detail: `${summary[1]} 处变更 · ${summary[2]} 条待确认`,
      })
    }
    if (log.level === 'error') return activityEntry(log, { kind: 'error' })
    if (log.level === 'warn') return activityEntry(log, { kind: 'warning' })
    return activityEntry(log)
  })
}

function buildGenericActivity(logs: ProductionLog[]): ActivityEntryView[] {
  return logs.map((log) => {
    const message = log.message.trim()
    const taskLevel = taskLevelEntry(log)
    if (taskLevel) return taskLevel
    if (log.level === 'error') return activityEntry(log, { kind: 'error' })
    if (log.level === 'warn') return activityEntry(log, { kind: 'warning' })
    if (message.length > 280 || message.includes('\n')) {
      const [title, ...rest] = message.split('\n')
      return activityEntry(log, {
        kind: 'result',
        title,
        detail: rest.join('\n').trim().slice(0, 240),
      })
    }
    return activityEntry(log)
  })
}

function inferredStage(logs: ProductionLog[]): string {
  if (logs.some((log) => /^识别第\s+\d+\/\d+\s+段/.test(log.message))) return 'transcribe'
  if (logs.some((log) => /^#\d+\s+model\s*·/i.test(log.message))) return 'agent_note'
  if (logs.some((log) => /视觉评审|视觉排版|视觉导演|审美评审/.test(log.message))) return 'visual'
  return ''
}

function buildActivityEntries(logs: ProductionLog[], stageKey: string): ActivityEntryView[] {
  if (stageKey) {
    if (stageKey === 'transcribe') return buildTranscribeActivity(logs)
    if (stageKey === 'agent_note') return buildAgentActivity(logs)
    if (stageKey === 'visual') return buildVisualActivity(logs)
    if (stageKey === 'terms' || stageKey === 'refine') return buildRefineActivity(logs)
    return buildGenericActivity(logs)
  }

  const groups = new Map<number | null, ProductionLog[]>()
  for (const log of logs) {
    const key = log.stepIndex
    const bucket = groups.get(key) ?? []
    bucket.push(log)
    groups.set(key, bucket)
  }
  const entries: ActivityEntryView[] = []
  const indexedStages = stages.value.filter((stage) => stage.stepIndex >= 0)
  const orderedIndexes = indexedStages.map((stage) => stage.stepIndex)
  for (const index of groups.keys()) {
    if (index !== null && !orderedIndexes.includes(index)) orderedIndexes.push(index)
  }
  orderedIndexes.sort((a, b) => a - b)

  for (const index of orderedIndexes) {
    const group = groups.get(index) ?? []
    const stage = stages.value.find((item) => item.stepIndex === index)
    const inferred = inferredStage(group)
    let view = stage
      ? buildActivityEntries(group, stage.key)
      : inferred === 'transcribe'
        ? buildTranscribeActivity(group)
        : inferred === 'agent_note'
          ? buildAgentActivity(group)
          : inferred === 'visual'
            ? buildVisualActivity(group)
            : buildGenericActivity(group)
    if (!view.length && stage) view = buildStageFallbackEntries(stage)
    if (!view.length) continue
    const summary = stage?.summary || stage?.stepDetail || stage?.error || ''
    entries.push({
      id: `section-stage-${index}`,
      kind: 'section',
      title: `阶段 ${String(index + 1).padStart(2, '0')} · ${stage?.label ?? `阶段 ${index + 1}`}`,
      detail: stage
        ? [stepStatusLabel(stage.status), summary, activityDuration(stage)].filter(Boolean).join(' · ')
        : '按执行顺序归并的阶段记录',
      time: '',
      raw: '',
      status: stage?.status,
    })
    entries.push(...view)
  }

  const globalGroup = groups.get(null) ?? []
  if (globalGroup.length) {
    entries.push({
      id: 'section-global',
      kind: 'section',
      title: '任务级结果',
      detail: '运行结束后写入的归档与收尾记录',
      time: '',
      raw: '',
      status: 'done',
    })
    entries.push(...buildGenericActivity(globalGroup))
  }
  return entries
}

async function loadTraceFacts(): Promise<void> {
  const noteId = job.value?.noteId
  const runId = job.value?.id
  if (!noteId || !runId) {
    traceFacts.value = []
    return
  }
  traceFactsLoading.value = true
  traceFactsError.value = ''
  try {
    traceFacts.value = await api.productionNoteFacts(noteId, runId)
  } catch (cause) {
    traceFactsError.value = api.errorText(cause)
    traceFacts.value = []
  } finally {
    traceFactsLoading.value = false
  }
}

function factStatusLabel(status: string): string {
  return ({
    candidate: '未核验',
    verified: '有证据支持',
    disputed: '有不同记载',
    unsupported: '暂无出处',
  } as Record<string, string>)[status] ?? status
}

function factStatusClass(status: string): string {
  if (status === 'verified') return 'is-verified'
  if (status === 'disputed') return 'is-disputed'
  if (status === 'unsupported') return 'is-unsupported'
  return 'is-candidate'
}

async function loadVersions(): Promise<void> {
  const noteId = job.value?.noteId
  if (!noteId) {
    versions.value = []
    return
  }
  versionLoading.value = true
  versionError.value = ''
  try {
    versions.value = await api.productionVersions(noteId)
    if (!versions.value.some((item) => item.id === selectedVersionId.value)) {
      selectedVersionId.value = versions.value[0]?.id ?? ''
      versionBody.value = ''
      if (versions.value[0]) void viewVersion(versions.value[0])
    }
  } catch (cause) {
    versionError.value = api.errorText(cause)
    versions.value = []
  } finally {
    versionLoading.value = false
  }
}

async function viewVersion(version: ProductionVersion): Promise<void> {
  const noteId = job.value?.noteId
  if (!noteId) return
  selectedVersionId.value = version.id
  versionBody.value = ''
  versionBodyLoading.value = true
  versionError.value = ''
  try {
    versionBody.value = await api.productionVersionContent(noteId, version.id)
  } catch (cause) {
    versionError.value = api.errorText(cause)
  } finally {
    versionBodyLoading.value = false
  }
}

function requestRestore(version: ProductionVersion): void {
  selectedVersionId.value = version.id
  confirmRestoreId.value = version.id
}

async function restoreVersion(): Promise<void> {
  const noteId = job.value?.noteId
  const versionId = confirmRestoreId.value
  if (!noteId || !versionId) return
  try {
    await api.productionRestoreVersion(noteId, versionId)
    confirmRestoreId.value = ''
    restoreNotice.value = '已恢复。当前笔记已替换，恢复前的内容也保存成了手改备份。'
    await loadVersions()
    await loadDetail(true)
  } catch (cause) {
    versionError.value = api.errorText(cause)
    confirmRestoreId.value = ''
  }
}

function syncPolling(): void {
  window.clearInterval(pollTimer)
  pollTimer = undefined
  if (job.value && ['running', 'queued'].includes(job.value.status)) {
    pollTimer = window.setInterval(() => {
      void loadDetail(true)
      void loadRunGraph(true)
    }, 1500)
  }
}

let graphLoadingGuard = false

async function loadRunGraph(silent = false): Promise<void> {
  if (!props.jobId || graphLoadingGuard) return
  graphLoadingGuard = true
  // Only the first load may show the "正在读取…" state. Silent polling used
  // to toggle it every 1.5s, which made the artifact slot flash between two
  // empty-state labels for the whole run.
  const showLoading = !silent && !runGraph.value
  if (showLoading) graphLoading.value = true
  try {
    runGraph.value = await api.productionRunGraph(props.jobId)
  } catch (cause) {
    if (!silent) error.value = api.errorText(cause)
  } finally {
    graphLoadingGuard = false
    if (showLoading) graphLoading.value = false
  }
}

watch(autoStageKey, (key) => {
  if (!stagePicked.value && key) selectedStageKey.value = key
}, { immediate: true })

watch(stages, (items) => {
  if (!items.length) {
    selectedStageKey.value = ''
    return
  }
  if (!items.some((item) => item.key === selectedStageKey.value)) {
    selectedStageKey.value = autoStageKey.value
  }
}, { immediate: true })

function selectStage(key: string): void {
  stagePicked.value = key !== autoStageKey.value
  selectedStageKey.value = key
}

function followCurrentStage(): void {
  stagePicked.value = false
  selectedStageKey.value = autoStageKey.value
}

function stageIndexLabel(stage: RunNode): string {
  return stage.stepIndex >= 0 ? String(stage.stepIndex + 1).padStart(2, '0') : '·'
}

function stageMeta(stage: RunNode): string {
  const parts: string[] = []
  if (stage.startedAt) parts.push(nodeDuration(stage))
  // Node summaries often already include the exact split (e.g. 1986/44 tok);
  // only add the aggregate when the summary does not carry it.
  if (stage.tokens && !/tokens?/i.test(stage.summary)) parts.push(`${formatTokens(stage.tokens)} tok`)
  if (stage.cost) parts.push(`¥${stage.cost.toFixed(3)}`)
  return parts.join(' · ')
}

function stageSummary(stage: RunNode): string {
  return stage.error || stage.summary || stepStatusLabel(stage.status)
}

function stageRowSummary(stage: RunNode): string {
  return stageSummary(stage).replace(/\s*·\s*\d+\/\d+\s*tokens?$/i, '')
}

function nodeDuration(node: { startedAt: number; endedAt: number }): string {
  if (!node.startedAt) return '—'
  const end = node.endedAt || Date.now()
  const seconds = Math.max(0, Math.round((end - node.startedAt) / 1000))
  return formatDuration(seconds)
}

function activityDuration(node: { startedAt: number; endedAt: number }): string {
  const value = nodeDuration(node)
  return value === '—' ? '' : value
}

function artifactTypeOf(name: string): string {
  const extension = name.split('.').pop()?.toLowerCase() ?? ''
  if (extension === 'md' || extension === 'markdown') return 'Markdown'
  if (extension === 'json') return 'JSON'
  if (extension === 'html' || extension === 'htm') return 'HTML'
  return extension ? extension.toUpperCase() : '文本'
}

async function openArtifact(artifact: ProductionRunArtifact): Promise<void> {
  const token = ++artifactLoadToken
  artifactPreview.value = { artifact, text: '' }
  artifactView.value = /\.(md|markdown)$/i.test(artifact.name) ? 'preview' : 'source'
  artifactCopied.value = false
  artifactCopyError.value = ''
  artifactReadError.value = ''
  artifactLoading.value = true
  try {
    const text = await api.productionArtifactText(artifact.id)
    if (token !== artifactLoadToken) return
    window.clearTimeout(copyTimer)
    artifactPreview.value = { artifact, text }
  } catch (cause) {
    if (token !== artifactLoadToken) return
    artifactReadError.value = api.errorText(cause)
  } finally {
    if (token === artifactLoadToken) artifactLoading.value = false
  }
}

function closeArtifact(): void {
  artifactLoadToken += 1
  artifactPreview.value = null
  artifactLoading.value = false
  artifactCopied.value = false
  artifactCopyError.value = ''
  artifactReadError.value = ''
}

async function copyArtifact(): Promise<void> {
  if (!artifactPreview.value) return
  artifactCopyError.value = ''
  try {
    await navigator.clipboard.writeText(artifactDisplayText.value)
    artifactCopied.value = true
    window.clearTimeout(copyTimer)
    copyTimer = window.setTimeout(() => { artifactCopied.value = false }, 1400)
  } catch {
    artifactCopyError.value = '复制失败'
  }
}

function downloadArtifact(): void {
  const artifact = artifactPreview.value?.artifact
  if (!artifact) return
  const mime = artifactExtension.value === 'json'
    ? 'application/json;charset=utf-8'
    : artifactExtension.value === 'html'
      ? 'text/html;charset=utf-8'
      : 'text/plain;charset=utf-8'
  const blob = new Blob([artifactDisplayText.value], { type: mime })
  const link = document.createElement('a')
  link.href = URL.createObjectURL(blob)
  link.download = artifact.name
  link.click()
  window.setTimeout(() => URL.revokeObjectURL(link.href), 1000)
}

function onPreviewKeydown(event: KeyboardEvent): void {
  if (event.key === 'Escape' && taskMoreOpen.value) {
    event.preventDefault()
    taskMoreOpen.value = false
    return
  }
  if (event.key !== 'Escape' || !artifactPreview.value) return
  event.preventDefault()
  closeArtifact()
  event.stopPropagation()
}

function onDocumentPointerDown(event: PointerEvent): void {
  if (!taskMoreOpen.value) return
  const target = event.target
  if (target instanceof Element && target.closest('.ptd-more-wrap')) return
  taskMoreOpen.value = false
}

function onLogScroll(): void {
  if (logAutoScrolling) return
  const el = logRef.value
  if (!el) return
  logStick.value = el.scrollHeight - el.scrollTop - el.clientHeight < 28
}

async function scrollLogsToEnd(): Promise<void> {
  await nextTick()
  const el = logRef.value
  if (!el) return
  logAutoScrolling = true
  el.scrollTop = el.scrollHeight
  window.requestAnimationFrame(() => {
    window.setTimeout(() => {
      logAutoScrolling = false
    }, 80)
  })
}

async function scrollLogsToStart(): Promise<void> {
  await nextTick()
  const el = logRef.value
  if (el) el.scrollTop = 0
}

function stageIsLive(): boolean {
  return isActive.value && selectedStage.value?.status === 'running'
}

watch(selectedStageKey, async () => {
  closeArtifact()
  logStick.value = stageIsLive()
  if (logStick.value) await scrollLogsToEnd()
  else await scrollLogsToStart()
})

watch(logScope, async () => {
  logStick.value = stageIsLive()
  if (logStick.value) await scrollLogsToEnd()
  else await scrollLogsToStart()
})

watch(
  () => activityEntries.value.length,
  async () => {
    if (logStick.value) await scrollLogsToEnd()
  },
)

async function loadDetail(silent = false): Promise<void> {
  if (!props.jobId || detailLoading.value) return
  detailLoading.value = true
  if (!silent) loading.value = true
  try {
    const data = await api.productionGet(props.jobId)
    if (data) {
      detail.value = data
      upsertJob(data.job)
      error.value = ''
      if (!tabInitialized.value) {
        tabInitialized.value = true
        activeTab.value = data.job.status === 'success' && data.job.result?.body?.trim() ? 'note' : 'run'
      }
      if (['error', 'interrupted', 'cancelled'].includes(data.job.status)) {
        resumeInfoLoading.value = true
        void loadResumeInfo()
      } else {
        resumeInfo.value = null
        resumeInfoLoading.value = false
      }
    }
  } catch (cause) {
    if (!silent) error.value = api.errorText(cause)
  } finally {
    loading.value = false
    detailLoading.value = false
    syncPolling()
  }
}

async function beginRename(): Promise<void> {
  if (!job.value) return
  taskMoreOpen.value = false
  renameValue.value = job.value.title
  renaming.value = true
  await nextTick()
  renameInput.value?.focus()
  renameInput.value?.select()
}

function cancelRename(): void {
  renaming.value = false
  renameValue.value = ''
}

async function commitRename(): Promise<void> {
  if (!job.value) return
  const title = renameValue.value.trim()
  if (!title) {
    cancelRename()
    return
  }
  try {
    const updated = await api.productionRename(job.value.id, title)
    upsertJob(updated)
    if (detail.value) detail.value = { ...detail.value, job: updated }
    renaming.value = false
    renameValue.value = ''
  } catch (cause) {
    error.value = api.errorText(cause)
  }
}

function requestDelete(): void {
  taskMoreOpen.value = false
  confirmDelete.value = true
}

function close(): void {
  emit('close')
}

const { dialogRef: taskDialogRef, onDialogKeydown } = useModalDialog({
  open: () => Boolean(props.jobId) && Boolean(job.value),
  close,
  canClose: () => !artifactPreview.value && !taskMoreOpen.value && !confirmDelete.value && !confirmRerun.value,
  initialFocus: () => taskDialogRef.value,
})

const { dialogRef: deleteConfirmRef, onDialogKeydown: onDeleteConfirmKeydown } = useModalDialog({
  open: () => confirmDelete.value,
  close: () => {
    confirmDelete.value = false
  },
  initialFocus: () => deleteConfirmRef.value?.querySelector<HTMLElement>('.ptd-confirm footer .ptd-btn') ?? null,
})

const { dialogRef: rerunConfirmRef, onDialogKeydown: onRerunConfirmKeydown } = useModalDialog({
  open: () => confirmRerun.value,
  close: () => {
    confirmRerun.value = false
  },
  initialFocus: () => rerunConfirmRef.value?.querySelector<HTMLElement>('.ptd-confirm footer .ptd-btn') ?? null,
})

const { dialogRef: artifactDialogRef, onDialogKeydown: onArtifactDialogKeydown } = useModalDialog({
  open: () => Boolean(artifactPreview.value),
  close: closeArtifact,
  initialFocus: () => artifactDialogRef.value?.querySelector<HTMLElement>('button') ?? artifactDialogRef.value,
})

async function cancel(): Promise<void> {
  if (!job.value) return
  try {
    await api.productionCancel(job.value.id)
    await loadDetail()
  } catch (cause) {
    error.value = api.errorText(cause)
  }
}

async function loadResumeInfo(): Promise<void> {
  if (!job.value) return
  try {
    resumeInfo.value = await api.productionResumeInfo(job.value.id)
  } catch {
    resumeInfo.value = null
  } finally {
    resumeInfoLoading.value = false
  }
}

function focusRun(): void {
  activeTab.value = 'run'
  stagePicked.value = false
  selectedStageKey.value = autoStageKey.value
  logScope.value = 'stage'
  logStick.value = true
  // Drop the previous run's graph so its artifacts do not linger next to the
  // newly queued stage while the first refresh is in flight.
  runGraph.value = null
  syncPolling()
  void loadRunGraph()
}

async function resume(): Promise<void> {
  if (!job.value) return
  resumeLoading.value = true
  error.value = ''
  try {
    const next = await resumeProduction(job.value.id)
    upsertJob(next)
    resumeInfo.value = null
    confirmRerun.value = false
    focusRun()
    await loadDetail()
  } catch (cause) {
    error.value = api.errorText(cause)
  } finally {
    resumeLoading.value = false
  }
}

function requestRerun(): void {
  taskMoreOpen.value = false
  confirmRerun.value = true
}

async function rerunAll(): Promise<void> {
  if (!job.value) return
  try {
    const next = await retryProduction(job.value.id)
    upsertJob(next)
    resumeInfo.value = null
    confirmRerun.value = false
    focusRun()
    await loadDetail()
  } catch (cause) {
    error.value = api.errorText(cause)
    confirmRerun.value = false
  }
}

async function remove(): Promise<void> {
  if (!job.value) return
  try {
    await deleteProduction(job.value.id)
    close()
  } catch (cause) {
    error.value = api.errorText(cause)
    confirmDelete.value = false
  }
}

function exportMarkdown(): void {
  if (!result.value) return
  taskMoreOpen.value = false
  const blob = new Blob([result.value.body], { type: 'text/markdown;charset=utf-8' })
  const link = document.createElement('a')
  link.href = URL.createObjectURL(blob)
  link.download = `${noteTitle.value || '笔记'}.md`
  link.click()
  window.setTimeout(() => URL.revokeObjectURL(link.href), 1000)
}

function openNote(): void {
  if (!job.value?.noteId) return
  taskMoreOpen.value = false
  void router.push(`/note/${job.value.noteId}`)
  close()
}

function selectTab(next: string): void {
  taskMoreOpen.value = false
  if (resultTabs.value.some((tab) => tab.id === next)) lastResultTab.value = next
  if (next !== 'run') {
    closeArtifact()
  }
  activeTab.value = next
}

function chooseQuiz(item: ProductionDrillItem, index: number): void {
  quizChoices.value = { ...quizChoices.value, [item.id]: index }
}

function optionClass(item: ProductionDrillItem, index: number): string {
  if (quizChoices.value[item.id] === undefined) return ''
  if (quizChoices.value[item.id] !== index) return ''
  return String(item.answer).includes(item.options[index] ?? '') ? 'is-correct' : 'is-wrong'
}

function stepStatusLabel(status: string): string {
  return ({ pending: '等待', queued: '等待', running: '进行中', done: '完成', error: '失败', cancelled: '已取消', skipped: '跳过' } as Record<string, string>)[status] ?? status
}

watch(() => props.jobId, () => {
  activeTab.value = 'run'
  lastResultTab.value = ''
  tabInitialized.value = false
  quizChoices.value = {}
  void loadDetail()
}, { immediate: true })

watch(tabs, (items) => {
  if (!items.some((item) => item.id === activeTab.value)) {
    activeTab.value = hasNote.value ? 'note' : 'run'
  }
})

onMounted(() => {
  if (!production.templates.length) void refreshJobs()
  void loadRunGraph()
  syncPolling()
  void loadVersions()
  window.addEventListener('keydown', onPreviewKeydown)
  document.addEventListener('pointerdown', onDocumentPointerDown)
})

watch(currentTab, (tab) => {
  if (tab === 'versions') void loadVersions()
  if (tab === 'run') void loadRunGraph()
  if (tab === 'trace') void loadTraceFacts()
})

watch(
  () => props.jobId,
  () => {
    confirmDelete.value = false
    renaming.value = false
    renameValue.value = ''
    activeTab.value = 'run'
    lastResultTab.value = ''
    tabInitialized.value = false
    quizChoices.value = {}
    versions.value = []
    selectedVersionId.value = ''
    versionBody.value = ''
    confirmRestoreId.value = ''
    restoreNotice.value = ''
    traceFacts.value = []
    traceFactsError.value = ''
    runGraph.value = null
    closeArtifact()
    selectedStageKey.value = ''
    stagePicked.value = false
    logScope.value = 'stage'
    logStick.value = true
    taskMoreOpen.value = false
  },
)

watch(
  () => job.value?.status,
  (next, previous) => {
    if (next && next !== previous) {
      syncPolling()
      void loadDetail(true)
      void loadRunGraph(true)
    }
  },
)

onBeforeUnmount(() => {
  window.clearInterval(pollTimer)
  window.clearTimeout(copyTimer)
  window.removeEventListener('keydown', onPreviewKeydown)
  document.removeEventListener('pointerdown', onDocumentPointerDown)
})
</script>

<template>
  <div v-if="jobId" class="prod-overlay ptd-overlay" @click.self="close">
    <div
      v-if="job"
      ref="taskDialogRef"
      class="prod-dialog ptd-dialog"
      role="dialog"
      aria-modal="true"
      aria-labelledby="prodTaskTitle"
      tabindex="-1"
      @keydown="onDialogKeydown"
    >
      <header class="ptd-head">
        <div class="ptd-heading">
          <div class="ptd-eyebrow">
            <b>{{ template?.name ?? job.templateId }}</b>
            <span>/</span>
            <span v-if="job.templateId === 'ai-note' && job.options.prompt">{{ job.options.prompt }}</span>
            <span v-else>任务运行</span>
            <template v-if="job.options.noteMode === 'operation'"><span>·</span><span>操作稿</span></template>
            <template v-if="job.options.auto"><span>·</span><span>UP 自动</span></template>
            <span class="ptd-status" :class="statusClass(job.status)"><i />{{ jobStatusLabel(job) }}</span>
          </div>

          <div class="ptd-title-row">
            <template v-if="renaming">
              <input ref="renameInput" v-model="renameValue" class="ptd-rename" maxlength="120" @keyup.enter="commitRename" @keyup.esc="cancelRename" />
              <button type="button" class="ptd-icon-btn" aria-label="保存标题" @click="commitRename"><Check :size="14" /></button>
              <button type="button" class="ptd-icon-btn" aria-label="取消重命名" @click="cancelRename"><X :size="14" /></button>
            </template>
            <h2 v-else id="prodTaskTitle" :title="job.title">{{ job.title }}</h2>
          </div>

          <div class="ptd-meta">
            <span>{{ sourceSummary(job.source) }}</span>
            <template v-if="sourceAuthor"><span>·</span><span>{{ sourceAuthor }}</span></template>
            <span>·</span><span>{{ formatDate(job.updatedAt) }}</span>
            <span class="ptd-live-line" :title="headerRunLine">{{ headerRunLine }}</span>
            <span class="ptd-runtime">{{ doneStepCount }} / {{ job.steps.length }} 步 · {{ formatDuration(elapsedSeconds) }} · {{ formatTokens(tokens) }} tok · {{ job.progress }}%</span>
          </div>
        </div>

        <div class="ptd-actions">
          <button v-if="isActive" type="button" class="ptd-btn is-danger" @click="cancel"><Square :size="12" />取消制作</button>
          <template v-if="['error', 'cancelled', 'interrupted'].includes(job.status)">
            <button v-if="resumeInfoLoading" type="button" class="ptd-btn" disabled>检查可继续…</button>
            <button v-else-if="resumeInfo?.canResume" type="button" class="ptd-btn is-primary" :disabled="resumeLoading" @click="resume">
              <Play :size="12" />{{ resumeLoading ? '启动中' : '继续制作' }}
            </button>
            <button v-else type="button" class="ptd-btn is-primary" @click="requestRerun"><RotateCcw :size="12" />重试</button>
            <button v-if="resumeInfo?.canResume" type="button" class="ptd-btn" :disabled="resumeLoading" @click="requestRerun"><RotateCcw :size="12" />重跑全部</button>
          </template>
          <button v-if="job.status === 'success'" type="button" class="ptd-btn" @click="requestRerun"><RotateCcw :size="12" />重新制作</button>
          <button v-if="job.noteId" type="button" class="ptd-btn" @click="openNote"><ExternalLink :size="12" />打开笔记</button>
          <div class="ptd-more-wrap">
            <button type="button" class="ptd-icon-btn" aria-label="更多任务操作" :aria-expanded="taskMoreOpen" @click="taskMoreOpen = !taskMoreOpen"><MoreHorizontal :size="15" /></button>
            <div v-if="taskMoreOpen" class="ptd-more-menu">
              <button v-if="result" type="button" @click="exportMarkdown"><Download :size="13" />导出 Markdown</button>
              <button type="button" @click="beginRename"><Pencil :size="13" />重命名任务</button>
              <button v-if="!isActive" type="button" class="is-danger" @click="requestDelete"><Trash2 :size="13" />删除任务记录</button>
            </div>
          </div>
          <button type="button" class="ptd-icon-btn" aria-label="关闭" @click="close"><X :size="15" /></button>
        </div>
      </header>

      <div class="ptd-progress" :class="statusClass(job.status)" role="progressbar" :aria-valuenow="job.progress" aria-valuemin="0" aria-valuemax="100">
        <i :style="{ width: `${progressOf(job)}%` }" />
      </div>

      <nav class="ptd-tabs" role="tablist" aria-label="任务视图">
        <button type="button" role="tab" :aria-selected="topTab === 'run'" :class="{ 'is-active': topTab === 'run' }" @click="selectTopTab('run')">运行</button>
        <button type="button" role="tab" :aria-selected="topTab === 'result'" :class="{ 'is-active': topTab === 'result' }" :disabled="!resultTabs.length" @click="selectTopTab('result')">
          结果<span v-if="resultTabs.length">{{ resultTabs.length }}</span>
        </button>
        <button type="button" role="tab" :aria-selected="topTab === 'usage'" :class="{ 'is-active': topTab === 'usage' }" @click="selectTopTab('usage')">用量</button>
        <span class="ptd-tab-spacer" />
        <span class="ptd-tab-note"><i :class="{ 'is-running': isActive }" />{{ isActive ? '任务正在本机运行' : '任务记录保存在本机' }}</span>
      </nav>

      <main class="ptd-body">
        <div v-if="error" class="ptd-error"><CircleAlert :size="14" /><div><b>操作失败</b><span>{{ error }}</span></div><button type="button" @click="error = ''"><X :size="12" /></button></div>

        <section v-if="currentTab === 'run'" class="ptd-run-grid">
          <aside class="ptd-stage-rail">
            <div class="ptd-rail-head">
              <div><b>执行阶段</b><small>{{ doneStepCount }} / {{ job.steps.length }} 已完成</small></div>
              <button v-if="isActive && selectedStageKey !== autoStageKey" type="button" @click="followCurrentStage">回到当前</button>
            </div>
            <div v-for="group in stageGroups" :key="group.key" class="ptd-stage-group">
              <div class="ptd-stage-group-label">{{ group.label }}</div>
              <button
                v-for="stage in group.stages"
                :key="stage.key"
                type="button"
                class="ptd-stage"
                :class="[`is-${stage.status}`, { 'is-selected': selectedStageKey === stage.key }]"
                @click="selectStage(stage.key)"
              >
                <span class="ptd-stage-mark">
                  <LoaderCircle v-if="stage.status === 'running'" :size="11" class="prod-spin" />
                  <Check v-else-if="stage.status === 'done'" :size="11" />
                  <CircleAlert v-else-if="stage.status === 'error' || stage.status === 'interrupted'" :size="11" />
                  <span v-else>{{ stageIndexLabel(stage) }}</span>
                </span>
                <span class="ptd-stage-copy">
                  <span class="ptd-stage-line"><b>{{ stage.label }}</b><em>{{ stepStatusLabel(stage.status) }}</em></span>
                  <small v-if="stage.error">{{ stage.error }}</small>
                  <small v-else-if="stage.summary && stage.status !== 'running'">{{ stageRowSummary(stage) }}</small>
                  <small v-else-if="stage.artifacts.length">{{ stage.artifacts.length }} 个阶段产物</small>
                  <small v-else-if="stage.status === 'running'">正在写入实时日志…</small>
                  <small v-else>{{ stageMeta(stage) || '等待执行' }}</small>
                </span>
                <span v-if="stage.artifacts.length" class="ptd-stage-badge">{{ stage.artifacts.length }}</span>
              </button>
            </div>
          </aside>

          <section v-if="selectedStage" class="ptd-run-detail">
            <div v-if="['error', 'cancelled', 'interrupted'].includes(job.status)" class="ptd-run-alert" :class="`is-${job.status}`">
              <CircleAlert :size="15" />
              <div>
                <b>{{ job.status === 'error' ? '运行中断' : job.status === 'cancelled' ? '任务已取消' : '应用在运行中退出' }}</b>
                <span v-if="job.auto && job.nextRetryAt">已自动安排重试：第 {{ job.retryCount }} 次失败，预计 {{ formatDate(job.nextRetryAt) }}。</span>
                <span v-else-if="job.auto && job.retryCount">已自动重试 {{ job.retryCount }} 次；依赖恢复后会自动继续。</span>
                <span v-if="resumeInfo">{{ resumeInfo.canResume ? `已保存 ${resumeInfo.checkpointCount} 个中间结果，继续会复用已完成的调用。` : resumeInfo.reason }}</span>
                <span v-if="resumeInfo?.configChanged">任务创建后配置变过；继续使用创建时配置，重跑全部使用当前配置。</span>
                <span v-if="resumeInfo?.published">笔记已经入库；继续只会补完成状态，不会重复发布。</span>
                <span v-if="!job.auto && !resumeInfo">已完成阶段仍可查看，可重试或打开已有产物。</span>
              </div>
            </div>

            <header class="ptd-run-head">
              <div>
                <span class="ptd-run-kicker"><i :class="{ 'is-live': selectedStage.status === 'running' }" />阶段 {{ selectedStage.stepIndex >= 0 ? selectedStage.stepIndex + 1 : '·' }} / {{ job.steps.length }} · {{ stepStatusLabel(selectedStage.status) }}</span>
                <h3>{{ selectedStage.label }}</h3>
                <p :class="{ 'is-error': selectedStage.error }">{{ selectedStage.status === 'running' ? (selectedStage.stepDetail || '正在执行…') : stageSummary(selectedStage) }}</p>
              </div>
              <span class="ptd-run-stats">{{ stageMeta(selectedStage) }}</span>
            </header>

            <div class="ptd-run-workspace">
              <section class="ptd-activity">
                <header class="ptd-panel-head">
                  <div><b>阶段活动</b><small>{{ activitySubtitle }}</small></div>
                  <span class="ptd-segmented">
                    <button type="button" :class="{ 'is-active': logScope === 'stage' }" @click="logScope = 'stage'">当前阶段</button>
                    <button type="button" :class="{ 'is-active': logScope === 'all' }" @click="logScope = 'all'">全部阶段</button>
                  </span>
                </header>
                <div v-if="activityStats.length" class="ptd-activity-insights">
                  <span v-for="stat in activityStats" :key="stat.label"><small>{{ stat.label }}</small><b>{{ stat.value }}</b></span>
                </div>
                <div ref="logRef" class="ptd-log" @scroll="onLogScroll">
                  <div v-if="isActive && selectedStage.status === 'running'" class="ptd-live-card">
                    <span class="ptd-live-dot"><i /></span>
                    <div class="ptd-live-copy">
                      <b>{{ selectedStage.stepDetail || '正在执行…' }}</b>
                      <small>当前阶段正在实时更新</small>
                    </div>
                    <div class="ptd-live-progress">
                      <div class="ptd-live-bar"><i :style="{ width: `${Math.max(4, job.progress)}%` }" /></div>
                      <small>总进度 <b>{{ job.progress }}%</b></small>
                    </div>
                  </div>
                  <div v-if="activityEntries.length" class="ptd-activity-stream">
                    <template v-for="entry in activityEntries" :key="entry.id">
                      <div v-if="entry.kind === 'section'" class="ptd-activity-section">
                        <span class="ptd-activity-section-mark" :class="`is-${entry.status ?? 'queued'}`">
                          <LoaderCircle v-if="entry.status === 'running'" :size="12" class="prod-spin" />
                          <CircleAlert v-else-if="['error', 'interrupted', 'cancelled'].includes(entry.status ?? '')" :size="12" />
                          <Check v-else :size="12" />
                        </span>
                        <div><b>{{ entry.title }}</b><small>{{ entry.detail }}</small></div>
                      </div>
                      <article v-else class="ptd-event" :class="`is-${entry.kind}`">
                      <span class="ptd-event-mark">
                        <Check v-if="entry.kind === 'result' || entry.kind === 'review' || entry.kind === 'system'" :size="12" />
                        <CircleAlert v-else-if="entry.kind === 'warning' || entry.kind === 'error'" :size="12" />
                        <Wrench v-else-if="entry.kind === 'round'" :size="12" />
                        <LoaderCircle v-else-if="entry.kind === 'progress'" :size="12" />
                        <Play v-else-if="entry.kind === 'start'" :size="12" />
                        <FileText v-else-if="entry.kind === 'artifact'" :size="12" />
                        <span v-else />
                      </span>
                      <div class="ptd-event-main">
                        <header>
                          <b>{{ entry.title }}</b>
                          <span v-if="entry.score" class="ptd-event-score" :class="{ 'is-revise': entry.verdict === '重排' }">{{ entry.score }} · {{ entry.verdict }}</span>
                          <time>{{ entry.time }}</time>
                        </header>
                        <p v-if="entry.detail">{{ entry.detail }}</p>
                        <div v-if="entry.tokens" class="ptd-event-tokens">
                          <span>输入 {{ formatTokens(entry.tokens.input) }}</span>
                          <span>输出 {{ formatTokens(entry.tokens.output) }}</span>
                        </div>
                        <div v-if="entry.progress" class="ptd-event-progress">
                          <div><i :style="{ width: `${Math.round((entry.progress.current / Math.max(1, entry.progress.total)) * 100)}%` }" /></div>
                          <span>{{ entry.progress.current }} / {{ entry.progress.total }}</span>
                        </div>
                        <div v-if="entry.tools?.length" class="ptd-tool-list">
                          <details v-for="tool in entry.tools" :key="tool.id" class="ptd-tool-row">
                            <summary>
                              <span class="ptd-tool-mark"><Wrench :size="11" /></span>
                              <span><b>{{ tool.label }}</b><small>{{ tool.target }}</small></span>
                              <span class="ptd-tool-open">展开细节</span>
                            </summary>
                            <pre v-if="tool.excerpt">{{ tool.excerpt }}</pre>
                            <p v-else>这个工具没有返回可展示的文本片段。</p>
                          </details>
                        </div>
                        <button v-if="entry.artifact" type="button" class="ptd-event-action" @click="openArtifact(entry.artifact)">
                          预览 {{ entry.artifact.name }}
                        </button>
                        <button v-else-if="entry.kind === 'artifact' && transcriptArtifact && selectedStage?.key === 'transcribe'" type="button" class="ptd-event-action" @click="openArtifact(transcriptArtifact)">
                          查看转写稿
                        </button>
                        <details v-if="entry.raw && entry.raw !== entry.title && ['warning', 'error'].includes(entry.kind)" class="ptd-event-raw">
                          <summary>查看原始记录</summary>
                          <pre>{{ entry.raw }}</pre>
                        </details>
                      </div>
                      </article>
                    </template>
                  </div>
                  <div v-if="!activityEntries.length" class="ptd-log-empty">
                    <span class="ptd-empty-mark"><Check v-if="selectedStage.status === 'done'" :size="16" /><LoaderCircle v-else-if="selectedStage.status === 'running'" :size="16" class="prod-spin" /><CircleAlert v-else :size="16" /></span>
                    <b>{{ selectedStage.status === 'running' ? '活动会在阶段产生结果后出现' : selectedStage.status === 'done' ? '阶段已完成' : '当前阶段没有活动记录' }}</b>
                    <p>{{ selectedStage.stepDetail || stageSummary(selectedStage) || (logScope === 'stage' ? '这个阶段还没有日志；完成后会保留可校对的结果。' : '运行开始后，日志会逐步出现在这里。') }}</p>
                  </div>
                </div>
                <footer class="ptd-activity-foot">
                  <span>{{ isActive ? '活动自动跟随最新进度' : '活动记录与阶段产物一起保留' }}</span>
                  <button v-if="!logStick && stageIsLive()" type="button" @click="scrollLogsToEnd">跳到最新 ↓</button>
                  <span v-else-if="isActive" class="ptd-live-label"><i />实时更新</span>
                </footer>
              </section>

              <aside class="ptd-artifacts">
                <header class="ptd-panel-head">
                  <div><b>阶段产物</b><small v-if="artifactLoading">正在读取…</small><small v-else>{{ stageArtifacts.length }} 个 · 点击打开阅读器</small></div>
                </header>
                <div class="ptd-artifact-body">
                  <div v-if="stageArtifacts.length" class="ptd-artifact-list">
                    <button v-for="artifact in stageArtifacts" :key="artifact.id" type="button" class="ptd-artifact-row" :class="{ 'is-selected': artifactPreview?.artifact.id === artifact.id }" @click="openArtifact(artifact)">
                      <span><FileText :size="13" /></span>
                      <div><b>{{ artifact.name }}</b><small>{{ artifactTypeOf(artifact.name) }} · {{ formatBytes(artifact.bytes) }}</small></div>
                      <span class="ptd-artifact-open"><ExternalLink :size="11" /></span>
                    </button>
                  </div>
                  <div v-else-if="graphLoading" class="ptd-side-empty"><LoaderCircle :size="16" class="prod-spin" /><b>正在读取阶段产物</b></div>
                  <div v-else class="ptd-side-empty"><FileText :size="16" /><b>还没有阶段产物</b><p>阶段完成后会保留可校对的输入、输出和检查点。</p></div>

                  <div class="ptd-stage-info">
                    <span>阶段信息</span>
                    <div><span>所属阶段</span><b>{{ selectedStage.label }}</b></div>
                    <div><span>状态</span><b>{{ stepStatusLabel(selectedStage.status) }}</b></div>
                    <div><span>Tokens</span><b>{{ selectedStage.tokens ? formatTokens(selectedStage.tokens) : '—' }}</b></div>
                  </div>
                </div>
              </aside>
            </div>

            <footer class="ptd-run-foot">
              <span>{{ isActive ? '取消后，已完成阶段不会写入笔记；产物和日志会保留到任务结束。' : '阶段产物与日志会随任务记录保留，可逐段回看。' }}</span>
              <span>{{ isActive ? '实时更新 · 1.5s' : '本地记录' }}</span>
            </footer>
          </section>
        </section>

        <section v-else-if="currentTab !== 'usage'" class="ptd-result">
          <nav class="ptd-result-tabs" aria-label="结果子页">
            <button v-for="tab in resultTabs" :key="tab.id" type="button" :class="{ 'is-active': currentTab === tab.id }" @click="selectTab(tab.id)">{{ tab.label }}</button>
            <span class="ptd-result-tab-spacer" />
            <span v-if="result" class="ptd-result-state"><Check :size="11" />生成稿已入库</span>
          </nav>

          <div class="ptd-result-body">
            <div v-if="currentTab === 'note'" class="ptd-note">
              <aside class="ptd-note-outline">
                <span>本文目录</span>
                <button v-for="heading in noteOutline" :key="`${heading.level}-${heading.label}`" type="button" :class="{ 'is-level-2': heading.level === 2, 'is-level-3': heading.level === 3 }" @click="scrollToNoteHeading(heading.label)">{{ heading.label }}</button>
                <p v-if="!noteOutline.length">正文没有可列出的章节标题。</p>
                <div class="ptd-outline-kv"><div><span>正文</span><b>{{ result?.body.length ?? 0 }} 字符</b></div><div><span>文件</span><b>{{ noteFile || '—' }}</b></div></div>
              </aside>
              <div ref="noteDocumentRef" class="ptd-note-scroll">
                <article class="ptd-note-doc">
                  <div class="ptd-note-kicker"><Check :size="11" />{{ job.templateId === 'note-trace' ? '事实已更新' : '已保存到笔记库' }}</div>
                  <h3 v-if="noteTitleDiffers">{{ noteTitle }}</h3>
                  <div class="prod-markdown" v-html="renderMarkdown(bodyWithoutTitle)" />
                </article>
              </div>
              <aside class="ptd-note-side">
                <span>本篇笔记</span>
                <p>生成稿已经入库。重新制作会先把当前正文保存为历史版本。</p>
                <button v-if="job.noteId" type="button" class="ptd-btn is-primary" @click="openNote"><ExternalLink :size="12" />打开笔记</button>
                <div class="ptd-side-actions">
                  <button type="button" class="ptd-btn" @click="exportMarkdown"><Download :size="12" />导出 Markdown</button>
                  <button type="button" class="ptd-btn" @click="requestRerun"><RotateCcw :size="12" />重新制作</button>
                </div>
                <div class="ptd-info-card"><b>入库位置</b><code :title="job.noteRelPath">{{ noteDir || '笔记库' }} / {{ noteFile || '笔记已入库' }}</code></div>
                <div class="ptd-info-card"><b>运行身份</b><code>{{ job.id }} · {{ job.templateId }}</code></div>
                <div class="ptd-info-card"><b>任务信息</b><span>{{ formatDate(job.createdAt) }} · {{ formatDuration(elapsedSeconds) }} · {{ formatTokens(tokens) }} tok</span></div>
              </aside>
            </div>

            <div v-else-if="currentTab === 'compare'" class="ptd-compare">
              <article v-for="variant in result?.variants" :key="variant.name" class="ptd-compare-col">
                <header><div><b>{{ variant.name }}</b><span>{{ variant.summary }}</span></div><small>{{ variant === result?.variants[0] ? '已入库' : '附加版本' }}</small></header>
                <div class="prod-markdown" v-html="renderMarkdown(variant.body)" />
              </article>
              <p class="ptd-result-hint">两版都来自同一份素材；入库的是第一版，其他版本附在正文末尾。</p>
            </div>

            <div v-else-if="currentTab === 'mindmap'" class="ptd-mindmap">
              <div class="ptd-map-toolbar"><span>思维导图</span><small>{{ mindmapOutline.length }} 个节点</small></div>
              <div class="ptd-map-canvas"><pre>{{ result?.mindmap }}</pre></div>
              <aside class="ptd-map-outline">
                <b>导图大纲</b>
                <button v-for="(line, index) in mindmapOutline" :key="`${index}-${line}`" type="button"><i />{{ line.replace(/^[-*#\s]+/, '') }}</button>
              </aside>
            </div>

            <div v-else-if="currentTab === 'drill'" class="ptd-drill">
              <div class="ptd-drill-main">
                <article v-for="(item, itemIndex) in result?.drill" :key="item.id" class="ptd-question">
                  <span class="ptd-question-kicker">问题 {{ itemIndex + 1 }} / {{ result?.drill.length }}</span>
                  <h3>{{ item.question }}</h3>
                  <button v-for="(option, index) in item.options" :key="option" type="button" class="ptd-option" :class="optionClass(item, index)" @click="chooseQuiz(item, index)">
                    <span>{{ String.fromCharCode(65 + index) }}</span>{{ option }}
                  </button>
                  <p v-if="quizChoices[item.id] !== undefined" class="ptd-answer"><b>参考答案：</b>{{ item.answer }}<span v-if="item.note"> · 依据：{{ item.note }}</span></p>
                </article>
              </div>
              <aside class="ptd-drill-index">
                <b>答题记录</b>
                <button v-for="(item, index) in result?.drill" :key="`index-${item.id}`" type="button" :class="{ 'is-answered': quizChoices[item.id] !== undefined }"><span>{{ String(index + 1).padStart(2, '0') }}</span><em>{{ item.question }}</em></button>
              </aside>
            </div>

            <div v-else-if="currentTab === 'trace'" class="ptd-trace">
              <div class="ptd-trace-main">
                <div class="ptd-trace-summary">
                  <div><span>事实断言</span><b>{{ traceFacts.length }}</b></div>
                  <div><span>有证据支持</span><b>{{ traceVerifiedCount }}</b></div>
                  <div><span>需要复核</span><b>{{ traceReviewCount }}</b></div>
                </div>
                <div v-if="traceFactsLoading" class="ptd-side-empty"><LoaderCircle :size="16" class="prod-spin" /><b>正在读取事实库</b></div>
                <div v-else-if="traceFactsError" class="ptd-error"><CircleAlert :size="14" /><div><b>读取失败</b><span>{{ traceFactsError }}</span></div></div>
                <template v-else>
                  <div v-for="fact in traceFacts" :key="fact.id" class="ptd-trace-row">
                    <span class="ptd-trace-mark" :class="factStatusClass(fact.status)"><Check v-if="fact.status === 'verified'" :size="11" /><CircleAlert v-else :size="11" /></span>
                    <div class="ptd-trace-copy">
                      <b>{{ fact.text }}</b>
                      <div v-for="evidence in fact.evidence.slice(0, 2)" :key="evidence.url + evidence.quote" class="ptd-evidence">
                        <span>{{ evidence.domain || '来源' }}</span>
                        <p>{{ evidence.quote }}</p>
                        <button type="button" @click="api.openExternalUrl(evidence.url)">查看来源 ↗</button>
                      </div>
                    </div>
                    <span class="ptd-trace-status" :class="factStatusClass(fact.status)">{{ factStatusLabel(fact.status) }}</span>
                  </div>
                  <div v-if="!traceFacts.length" class="ptd-side-empty"><History :size="16" /><b>这次运行没有写入事实库</b><p>旧任务的溯源快照可能只存在于任务结果里。</p></div>
                </template>
              </div>
              <aside class="ptd-trace-side">
                <b>本轮来源</b>
                <div><span>原始素材</span><strong>{{ sourceSummary(job.source) }}</strong></div>
                <div><span>事实状态</span><strong>{{ traceFacts.length }} 条 · {{ traceEvidenceCount }} 条证据</strong></div>
                <div><span>入库笔记</span><strong>{{ noteFile || '尚未入库' }}</strong></div>
                <button v-if="job.noteId" type="button" class="ptd-btn" @click="router.push(`/note/${job.noteId}`)">在笔记里查看溯源<ExternalLink :size="11" /></button>
              </aside>
            </div>

            <div v-else-if="currentTab === 'versions'" class="ptd-versions">
              <aside class="ptd-version-list">
                <header><b>历史版本</b><span>{{ versions.length }}</span></header>
                <div v-if="versionLoading" class="ptd-side-empty"><LoaderCircle :size="16" class="prod-spin" /><b>正在读取版本</b></div>
                <div v-else-if="!versions.length" class="ptd-side-empty"><History :size="16" /><b>还没有历史版本</b><p>重跑或覆盖后会自动保留。</p></div>
                <template v-else>
                  <button v-for="version in versions" :key="version.id" type="button" class="ptd-version-row" :class="{ 'is-selected': version.id === selectedVersionId }" @click="viewVersion(version)">
                    <b>{{ version.label }}</b>
                    <span>{{ version.kind === 'manual' ? '手改备份' : '生成稿' }} · {{ formatDate(version.createdAt) }}</span>
                    <small>{{ version.chars }} 字 · {{ formatBytes(version.bytes) }}</small>
                  </button>
                </template>
              </aside>
              <section class="ptd-version-main">
                <div v-if="selectedVersion" class="ptd-version-head">
                  <div><b>{{ selectedVersion.label }}</b><span>{{ selectedVersion.kind === 'manual' ? '覆盖前的手改稿' : '历史生成稿' }} · {{ formatDate(selectedVersion.createdAt) }}</span></div>
                  <div><span class="ptd-segmented"><button type="button" :class="{ 'is-active': versionView === 'preview' }" @click="versionView = 'preview'">预览</button><button type="button" :class="{ 'is-active': versionView === 'source' }" @click="versionView = 'source'">源码</button></span><button type="button" class="ptd-btn" @click="requestRestore(selectedVersion)"><History :size="12" />恢复此版本</button></div>
                </div>
                <div v-if="versionError" class="ptd-error"><CircleAlert :size="14" /><div><b>版本读取失败</b><span>{{ versionError }}</span></div></div>
                <div v-if="versionBody && versionView === 'preview'" class="ptd-version-content prod-markdown" v-html="renderMarkdown(versionPreviewBody(versionBody))" />
                <pre v-else-if="versionBody" class="ptd-version-source">{{ versionBody }}</pre>
                <div v-else-if="versionBodyLoading" class="ptd-side-empty"><LoaderCircle :size="16" class="prod-spin" /><b>正在读取内容</b></div>
                <div v-else class="ptd-side-empty"><FileText :size="16" /><b>选择一个版本查看内容</b></div>
                <div v-if="confirmRestoreId" class="ptd-inline-confirm"><div><b>恢复这个版本？</b><span>当前笔记会被替换；替换前会自动保存为手改备份。标注可能失效。</span></div><button type="button" class="ptd-btn is-danger" @click="restoreVersion">确认恢复</button><button type="button" class="ptd-btn" @click="confirmRestoreId = ''">取消</button></div>
                <p v-if="restoreNotice" class="ptd-result-hint">{{ restoreNotice }}</p>
              </section>
            </div>
          </div>
        </section>

        <section v-else class="ptd-usage">
          <header class="ptd-usage-head">
            <div><h3>本次运行的用量</h3><p>Token 来自接口返回值；金额按任务快照中的参考价估算，服务商实报金额单独显示。</p></div>
            <span><i />账本已保存</span>
          </header>
          <div class="ptd-usage-summary">
            <div><span>总 tokens</span><b>{{ formatTokens(tokens) }}</b><small>输入 {{ formatTokens(job.usage.promptTokens) }} · 输出 {{ formatTokens(job.usage.completionTokens) }}</small></div>
            <div><span>估算金额</span><b>{{ costText }}</b><small>{{ costNote || '尚未产生计费用量' }}</small></div>
            <div><span>音频时长</span><b>{{ formatDuration(job.usage.audioSeconds) }}</b><small>{{ job.usage.audioSeconds ? 'ASR 转写' : '未使用转写' }}</small></div>
          </div>
          <div v-if="costBreakdown" class="ptd-cost-ledger">
            <div><span>AI 费用</span><b>{{ costBreakdown.aiPriced ? formatCost(costBreakdown.aiCost) : '未计价' }}</b><small>{{ formatTokens(tokens) }} tok · {{ costBreakdown.aiCostSource === 'provider' ? '服务商实报' : costBreakdown.aiCostSource === 'catalog' ? '目录价估算' : '未计价' }}</small></div>
            <div><span>ASR 费用</span><b>{{ costBreakdown.asrPriced ? formatCost(costBreakdown.asrCost) : '未计价' }}</b><small>{{ formatDuration(costBreakdown.audioSeconds) }} · {{ formatCost(costBreakdown.asrPricePerMinute) }}/分钟</small></div>
            <div class="is-total"><span>已计价合计</span><b>{{ costText }}</b><small>{{ costBreakdown.fullyPriced ? 'AI + ASR' : costNote }}</small></div>
          </div>
          <div class="ptd-usage-grid">
            <div class="ptd-usage-table">
              <header><b>用量明细</b><span>任务创建时价格快照</span></header>
              <div><span>输入 tokens</span><b>{{ formatTokens(job.usage.promptTokens) }}</b><small>未缓存 {{ formatTokens(job.usage.uncachedInputTokens) }}</small></div>
              <div v-if="job.usage.cachedTokens"><span>缓存读 tokens</span><b>{{ formatTokens(job.usage.cachedTokens) }}</b><small>接口返回</small></div>
              <div v-if="job.usage.cacheWriteTokens"><span>缓存写 tokens</span><b>{{ formatTokens(job.usage.cacheWriteTokens) }}</b><small>接口返回</small></div>
              <div><span>输出 tokens</span><b>{{ formatTokens(job.usage.completionTokens) }}</b><small>接口返回</small></div>
              <div v-if="job.usage.reasoningTokens"><span>推理 tokens</span><b>{{ formatTokens(job.usage.reasoningTokens) }}</b><small>仅记录，不重复计费</small></div>
              <div><span>音频</span><b>{{ formatDuration(job.usage.audioSeconds) }}</b><small>ASR</small></div>
              <div><span>估算金额</span><b>{{ costText }}</b><small>{{ costNote }}</small></div>
              <div v-if="job.usage.providerCost > 0"><span>服务商账单</span><b>{{ job.usage.providerCurrency }} {{ job.usage.providerCost.toFixed(4) }}</b><small>接口实报</small></div>
            </div>
            <aside class="ptd-usage-context">
              <b>运行上下文</b>
              <p>用量绑定到任务快照。之后修改模型价格或 ASR 设置，不会改写这次任务的历史成本。</p>
              <div><span>任务</span><code>{{ job.id }}</code></div>
              <div><span>模式</span><code>{{ template?.name ?? job.templateId }}</code></div>
              <div><span>开始时间</span><code>{{ formatDate(job.createdAt) }}</code></div>
              <div><span>总用时</span><code>{{ formatDuration(elapsedSeconds) }}</code></div>
            </aside>
          </div>
        </section>
      </main>

      <div v-if="artifactPreview" class="ptd-reader-layer" @click.self="closeArtifact">
        <section
          ref="artifactDialogRef"
          class="ptd-reader"
          role="dialog"
          aria-modal="true"
          aria-labelledby="prodArtifactTitle"
          tabindex="-1"
          @keydown="onArtifactDialogKeydown"
        >
          <header class="ptd-reader-head">
            <div class="ptd-reader-heading">
              <span>阶段产物 · {{ selectedStage?.label }}</span>
              <h3 id="prodArtifactTitle">{{ artifactPreview.artifact.name }}</h3>
              <p>
                <span>{{ artifactTypeLabel }}</span>
                <span>{{ formatBytes(artifactPreview.artifact.bytes) }}</span>
                <span>{{ artifactLineCount.toLocaleString() }} 行</span>
                <span v-for="item in artifactMetaSummary" :key="item">{{ item }}</span>
              </p>
            </div>
            <div class="ptd-reader-actions">
              <span v-if="artifactIsMarkdown" class="ptd-reader-view">
                <button type="button" :class="{ 'is-active': artifactView === 'preview' }" @click="artifactView = 'preview'">阅读</button>
                <button type="button" :class="{ 'is-active': artifactView === 'source' }" @click="artifactView = 'source'">源码</button>
              </span>
              <button type="button" class="ptd-reader-action" :class="{ 'is-copied': artifactCopied }" @click="copyArtifact">
                <Check v-if="artifactCopied" :size="13" />
                <Copy v-else :size="13" />
                {{ artifactCopied ? '已复制' : '复制' }}
              </button>
              <button type="button" class="ptd-reader-action" @click="downloadArtifact">
                <Download :size="13" />
                下载
              </button>
              <button type="button" class="ptd-reader-close" aria-label="关闭产物阅读器" @click="closeArtifact">
                <X :size="16" />
              </button>
            </div>
          </header>

          <div class="ptd-reader-body">
            <aside class="ptd-reader-files">
              <header>
                <div><b>本阶段文件</b><small>{{ stageArtifacts.length }} 个只读快照</small></div>
                <span>{{ selectedStage?.label }}</span>
              </header>
              <div class="ptd-reader-file-list">
                <button
                  v-for="artifact in stageArtifacts"
                  :key="artifact.id"
                  type="button"
                  :class="{ 'is-selected': artifact.id === artifactPreview.artifact.id }"
                  @click="openArtifact(artifact)"
                >
                  <span><FileText :size="14" /></span>
                  <div>
                    <b>{{ artifact.name }}</b>
                    <small>{{ artifactTypeOf(artifact.name) }} · {{ formatBytes(artifact.bytes) }}</small>
                  </div>
                  <LoaderCircle v-if="artifactLoading && artifact.id === artifactPreview.artifact.id" :size="13" class="prod-spin" />
                  <ExternalLink v-else :size="12" />
                </button>
              </div>
              <footer>
                <span>任务本地快照</span>
                <small>{{ stageArtifacts.length ? `${formatDate(stageArtifacts[0].createdAt)} 起` : '暂无文件' }}</small>
              </footer>
            </aside>

            <section class="ptd-reader-canvas">
              <header>
                <div>
                  <b>{{ artifactView === 'preview' && artifactIsMarkdown ? '阅读视图' : '原始内容' }}</b>
                  <span>{{ artifactTypeLabel }} · 只读</span>
                </div>
                <code>{{ artifactPreview.artifact.path }}</code>
              </header>
              <div class="ptd-reader-content" :class="{ 'is-document': artifactIsMarkdown && artifactView === 'preview' }">
                <div v-if="artifactLoading && !artifactPreview.text" class="ptd-side-empty">
                  <LoaderCircle :size="18" class="prod-spin" />
                  <b>正在打开 {{ artifactPreview.artifact.name }}</b>
                  <p>从任务本机目录读取只读快照。</p>
                </div>
                <div v-else-if="artifactReadError" class="ptd-reader-error">
                  <CircleAlert :size="17" />
                  <div><b>无法读取这个产物</b><p>{{ artifactReadError }}</p></div>
                </div>
                <article v-else-if="artifactIsMarkdown && artifactView === 'preview'" class="ptd-artifact-document prod-markdown" v-html="renderMarkdown(versionPreviewBody(artifactPreview.text))" />
                <pre v-else class="ptd-reader-source"><code>{{ artifactDisplayText }}</code></pre>
              </div>
              <footer>
                <span>{{ artifactCopyError || '内容来自当前任务保存的产物，不会触发模型调用。' }}</span>
                <span v-if="artifactPreview.artifact.sha256">SHA {{ artifactPreview.artifact.sha256.slice(0, 12) }}</span>
              </footer>
            </section>
          </div>
        </section>
      </div>

      <div v-if="confirmDelete" class="ptd-confirm-layer" @click.self="confirmDelete = false">
        <section
          ref="deleteConfirmRef"
          class="ptd-confirm"
          role="alertdialog"
          aria-modal="true"
          tabindex="-1"
          @keydown="onDeleteConfirmKeydown"
        >
          <span class="ptd-confirm-icon"><Trash2 :size="16" /></span>
          <h3>删除这条任务记录？</h3>
          <p>会删除任务、日志和续跑检查点；已经入库的笔记文件不会被删除。</p>
          <div class="ptd-confirm-list"><div><b>任务记录</b><span>删除，无法从应用内恢复。</span></div><div><b>笔记正文</b><span>保留在笔记库中。</span></div><div><b>历史版本</b><span>与笔记文件一起保留。</span></div></div>
          <footer><button type="button" class="ptd-btn" @click="confirmDelete = false">取消</button><button type="button" class="ptd-btn is-danger" @click="remove">确认删除</button></footer>
        </section>
      </div>

      <div v-if="confirmRerun" class="ptd-confirm-layer" @click.self="confirmRerun = false">
        <section
          ref="rerunConfirmRef"
          class="ptd-confirm"
          role="alertdialog"
          aria-modal="true"
          tabindex="-1"
          @keydown="onRerunConfirmKeydown"
        >
          <span class="ptd-confirm-icon is-gold"><RotateCcw :size="16" /></span>
          <h3>{{ job.status === 'success' ? '重新制作这篇笔记？' : '重跑全部？' }}</h3>
          <p v-if="job.status === 'success'">会清空中间结果并重新调用模型。当前正文会先保存为历史版本，再写入新稿。</p>
          <p v-else>会清空这次任务已保存的 {{ resumeInfo?.checkpointCount ?? 0 }} 个中间结果并重新调用模型。</p>
          <div class="ptd-confirm-list">
            <div><b>当前笔记</b><span>{{ job.status === 'success' ? '生成新稿并保留旧正文为历史版本。' : '不会删除已入库笔记，但可能生成新版本。' }}</span></div>
            <div><b>中间结果</b><span>清空后不会复用已有检查点。</span></div>
            <div><b>现有标注</b><span>可能因正文变化而失去锚点。</span></div>
            <div><b>运行配置</b><span>{{ job.status === 'success' ? '使用当前模型与写作配方。' : '使用当前配置重新开始。' }}</span></div>
          </div>
          <footer><button type="button" class="ptd-btn" @click="confirmRerun = false">取消</button><button type="button" class="ptd-btn is-danger" @click="rerunAll">{{ job.status === 'success' ? '确认重新制作' : '确认重跑' }}</button></footer>
        </section>
      </div>
    </div>
    <div v-else class="ptd-loading"><LoaderCircle :size="18" class="prod-spin" />正在读取任务…</div>
  </div>
</template>

<style src="../../styles/production-task.css"></style>
