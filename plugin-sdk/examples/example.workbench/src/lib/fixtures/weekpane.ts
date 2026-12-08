// Stable WeekPane fixtures for offline panel development.
// Shapes mirror the host week.read / week.ai capability results.

export interface WeekRecentRepo {
  path: string
  name: string
  lastUsed: number
}

export interface WeekBranch {
  name: string
  full: string
  kind: 'local' | 'remote' | string
  current: boolean
  updated: number
}

export interface WeekRepo {
  path: string
  name: string
  branch: string
  head: string
  author: string
  email: string
  branches: WeekBranch[]
  recent: WeekRecentRepo[]
}

export interface WeekAuthor {
  name: string
  email: string
  commits: number
}

export interface WeekCommit {
  hash: string
  shortHash: string
  author: string
  email: string
  time: number
  iso: string
  source: string
  subject: string
  body: string
  files: string[]
  additions: number
  deletions: number
  merge: boolean
  binary: boolean
}

export interface WeekScan {
  path: string
  name: string
  branch: string
  head: string
  author: string
  email: string
  branches: WeekBranch[]
  since: string
  until: string
  commits: WeekCommit[]
  authors: WeekAuthor[]
  additions: number
  deletions: number
  activeDays: string[]
  total: number
  truncated: boolean
  scannedBranches: number
}

export interface WeekReportItem {
  summary: string
  evidenceIds: string[]
}

export interface WeekReportSection {
  heading: string
  items: WeekReportItem[]
}

export interface WeekReport {
  title: string
  summary: string
  sections: WeekReportSection[]
  risks: WeekReportItem[]
  nextSteps: WeekReportItem[]
}

export interface WeekEvidenceRef {
  id: string
  hash: string
  shortHash: string
  subject: string
  source: string
  iso: string
}

export interface WeekGenerateResult {
  report: WeekReport
  evidence: WeekEvidenceRef[]
  engine: 'ai' | 'local' | string
  warning: string
  provider: string
  model: string
  usage: {
    promptTokens: number
    completionTokens: number
    estimatedCost: number
    currency: string
    priced: boolean
  }
  historyId: string
  savedAt: number
}

export interface WeekReportSummary {
  id: string
  createdAt: number
  updatedAt: number
  title: string
  repoName: string
  repoPath: string
  since: string
  until: string
  commits: number
  totalCommits: number
  engine: 'ai' | 'local' | string
  provider: string
  model: string
  estimatedCost: number
  currency: string
  hasMarkdown: boolean
}

export interface WeekReportRecord extends WeekReportSummary {
  author: string
  excludeMerges: boolean
  excludeBots: boolean
  tone: 'standard' | 'concise' | 'detailed' | string
  extraContext: string
  excluded: string[]
  scan: WeekScan
  result: WeekGenerateResult
  markdown: string
}

const iso = (day: number, hour: number, minute: number) =>
  `2026-12-${String(day).padStart(2, '0')}T${String(hour).padStart(2, '0')}:${String(minute).padStart(2, '0')}:00+08:00`

const now = 1_796_600_000

export const weekRepo: WeekRepo = {
  path: 'D:\\Develop\\margin',
  name: 'margin',
  branch: 'feat/plugin-mock',
  head: 'c41d9a7d0b4c6c2f6d0e3b9a1f5c7e2d8a4b6c10',
  author: 'Fixture Author',
  email: 'fixture@example.com',
  branches: [
    { name: 'main', full: 'refs/heads/main', kind: 'local', current: false, updated: now - 9_000 },
    { name: 'feat/plugin-mock', full: 'refs/heads/feat/plugin-mock', kind: 'local', current: true, updated: now - 420 },
    { name: 'origin/main', full: 'refs/remotes/origin/main', kind: 'remote', current: false, updated: now - 8_200 },
  ],
  recent: [
    { path: 'D:\\Develop\\margin', name: 'margin', lastUsed: now - 60 },
    { path: 'D:\\Develop\\weekpane', name: 'weekpane', lastUsed: now - 7_200 },
  ],
}

export const weekCommits: WeekCommit[] = [
  {
    hash: 'a1b2c3d4e5f60718293a4b5c6d7e8f9012345678',
    shortHash: 'a1b2c3d',
    author: 'Fixture Author',
    email: 'fixture@example.com',
    time: now - 600,
    iso: iso(1, 9, 42),
    source: 'feat/plugin-mock',
    subject: 'feat(plugin): add offline capability fixtures',
    body: 'Keep the panel useful without a host or network.',
    files: ['plugin-sdk/wensu-pane-mock.ts', 'plugin-sdk/fixtures/gitpane.ts'],
    additions: 186,
    deletions: 4,
    merge: false,
    binary: false,
  },
  {
    hash: 'b2c3d4e5f60718293a4b5c6d7e8f90123456789',
    shortHash: 'b2c3d4e',
    author: 'Second Author',
    email: 'second@example.com',
    time: now - 3_600,
    iso: iso(2, 10, 6),
    source: 'feat/plugin-mock',
    subject: 'fix(plugin): keep panel skeleton until painted',
    body: '',
    files: ['src/components/PluginPanelHost.vue'],
    additions: 24,
    deletions: 9,
    merge: false,
    binary: false,
  },
  {
    hash: 'c3d4e5f60718293a4b5c6d7e8f901234567890',
    shortHash: 'c3d4e5f',
    author: 'Fixture Author',
    email: 'fixture@example.com',
    time: now - 9_600,
    iso: iso(3, 8, 20),
    source: 'main',
    subject: 'docs: describe the panel capability contract',
    body: '',
    files: ['docs/PLUGIN_SDK.md'],
    additions: 48,
    deletions: 3,
    merge: false,
    binary: false,
  },
]

export const weekScan: WeekScan = {
  path: weekRepo.path,
  name: weekRepo.name,
  branch: weekRepo.branch,
  head: weekRepo.head,
  author: weekRepo.author,
  email: weekRepo.email,
  branches: weekRepo.branches,
  since: '2026-12-01T00:00:00+08:00',
  until: '2026-12-07T23:59:59+08:00',
  commits: weekCommits,
  authors: [
    { name: 'Fixture Author', email: 'fixture@example.com', commits: 2 },
    { name: 'Second Author', email: 'second@example.com', commits: 1 },
  ],
  additions: 258,
  deletions: 16,
  activeDays: ['2026-12-01', '2026-12-02', '2026-12-03'],
  total: weekCommits.length,
  truncated: false,
  scannedBranches: 2,
}

export const weekGenerated: WeekGenerateResult = {
  report: {
    title: 'margin 工作周报',
    summary: '本周收口插件能力协议、面板宿主与离线开发工具，重点在证据核对和可重复验证。',
    sections: [
      {
        heading: '本周重点',
        items: [
          { summary: '补齐面板长任务进度、取消和 SDK 漂移检查。', evidenceIds: ['E1', 'E2'] },
          { summary: '提供 Git、周报和资源三组离线 fixture，面板不依赖宿主也能开发。', evidenceIds: ['E1'] },
        ],
      },
      {
        heading: '实际完成',
        items: [
          { summary: '插件页与宿主主题对齐，并修正预览面板的默认激活状态。', evidenceIds: ['E2'] },
        ],
      },
    ],
    risks: [
      { summary: 'fixture 只覆盖接口形状，不代表真实仓库规模或模型质量。', evidenceIds: ['E1', 'E3'] },
    ],
    nextSteps: [
      { summary: '用真实仓库跑一轮替换 fixture 的回归。', evidenceIds: [] },
    ],
  },
  evidence: weekCommits.map((commit, index) => ({
    id: `E${index + 1}`,
    hash: commit.hash,
    shortHash: commit.shortHash,
    subject: commit.subject,
    source: commit.source,
    iso: commit.iso,
  })),
  engine: 'ai',
  warning: '',
  provider: 'fixture',
  model: 'fixture-model',
  usage: { promptTokens: 1_200, completionTokens: 240, estimatedCost: 0, currency: 'CNY', priced: false },
  historyId: 'wr-fixture',
  savedAt: now,
}

export const weekReportSummary: WeekReportSummary = {
  id: 'wr-fixture',
  createdAt: now,
  updatedAt: now,
  title: weekGenerated.report.title,
  repoName: weekRepo.name,
  repoPath: weekRepo.path,
  since: weekScan.since,
  until: weekScan.until,
  commits: weekCommits.length,
  totalCommits: weekCommits.length,
  engine: weekGenerated.engine,
  provider: weekGenerated.provider,
  model: weekGenerated.model,
  estimatedCost: 0,
  currency: 'CNY',
  hasMarkdown: true,
}

export const weekReportRecord: WeekReportRecord = {
  ...weekReportSummary,
  author: weekRepo.author,
  excludeMerges: false,
  excludeBots: true,
  tone: 'standard',
  extraContext: '',
  excluded: [],
  scan: weekScan,
  result: weekGenerated,
  markdown: '',
}

export const weekFixtures = {
  repo: weekRepo,
  commits: weekCommits,
  scan: weekScan,
  generated: weekGenerated,
  reportSummary: weekReportSummary,
  reportRecord: weekReportRecord,
}
