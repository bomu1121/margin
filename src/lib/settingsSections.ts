export interface SettingsTab {
  id: string
  label: string
  description: string
  keywords: string[]
}

export type SettingsSectionKind = 'app' | 'production' | 'tabs' | 'about'

export interface SettingsSection {
  id: string
  label: string
  description: string
  keywords: string[]
  kind: SettingsSectionKind
  productionSection?: string
  tabs?: SettingsTab[]
}

export interface SettingsGroup {
  id: string
  label: string
  sections: SettingsSection[]
}

export const SECTIONS: SettingsSection[] = [
  {
    id: 'appearance',
    label: '外观',
    description: '明暗模式、主题与界面观感。',
    keywords: ['外观', '主题', '颜色', '明暗', '深色', '浅色', '模式'],
    kind: 'app',
  },
  {
    id: 'reading',
    label: '阅读',
    description: '正文字号、行距、版心与字体。',
    keywords: ['阅读', '字号', '行距', '版心', '字体', '排版'],
    kind: 'app',
  },
  {
    id: 'shortcuts',
    label: '快捷键',
    description: '当前版本的真实键位与文件操作。',
    keywords: ['快捷键', '键盘', '按键', '命令', 'Ctrl'],
    kind: 'app',
  },
  {
    id: 'storage',
    label: '存储',
    description: '笔记库、索引、本地任务数据与清理。',
    keywords: ['存储', '数据', '备份', '笔记库', '索引', '路径', '重建', '临时音频', '检查点'],
    kind: 'app',
  },
  {
    id: 'studio',
    label: '默认任务',
    description: '新任务默认使用的模式、写作配方与失败重试。',
    keywords: ['制作', '默认', '模式', '配方', '模板', '模版', '重试', '任务'],
    kind: 'production',
    productionSection: 'make',
  },
  {
    id: 'models',
    label: '模型与检索',
    description: '模型服务、转写、联网检索与问笔记的召回能力。',
    keywords: ['模型', 'AI', '服务商', 'key', '预算', '语音', '转写', 'ASR', '检索', '搜索', 'RAG', '向量', '视觉', '术语'],
    kind: 'tabs',
    tabs: [
      {
        id: 'ai',
        label: 'AI 模型',
        description: '服务商、API Key、模型与每月预算。价格自动带入，不需要手填。',
        keywords: ['AI', '模型', '服务商', 'key', '预算', 'deepseek', 'token', '价格', '余额'],
      },
      {
        id: 'asr',
        label: '语音识别',
        description: '视频与音频转写、本地兜底和官方用量。',
        keywords: ['语音', '转写', 'ASR', 'MiMo', 'ffmpeg', '音频', '用量'],
      },
      {
        id: 'search',
        label: '联网检索',
        description: 'DeepSeek、智谱、Tavily 与 ctext 的检索配置。',
        keywords: ['检索', '搜索', '联网', 'Tavily', '智谱', 'ctext', '出处'],
      },
      {
        id: 'rag',
        label: 'RAG 检索',
        description: '问笔记的向量召回与重排。',
        keywords: ['RAG', '向量', 'embedding', 'rerank', '检索', '问笔记'],
      },
      {
        id: 'visual',
        label: '视觉评审',
        description: '真实截图交给视觉模型做六维检查。',
        keywords: ['视觉', '评审', '截图', '审美', '图片', '模型'],
      },
      {
        id: 'glossary',
        label: '术语校正',
        description: '规范名、别名与歧义上下文词表。',
        keywords: ['术语', '校正', '别名', '词表', 'glossary'],
      },
    ],
  },
  {
    id: 'automation',
    label: '自动化',
    description: '订阅更新后的自动任务、预算闸门与通知。',
    keywords: ['自动', '检查', '订阅', 'UP', '预算', '托盘', '自启', '通知', '声音'],
    kind: 'tabs',
    tabs: [
      {
        id: 'auto',
        label: '自动检查',
        description: 'UP 订阅更新后自动建任务；预算、频次与托盘行为都在这里。',
        keywords: ['自动', '检查', '订阅', 'UP', '预算', '频次', '托盘', '自启'],
      },
      {
        id: 'notify',
        label: '通知',
        description: '长任务完成后的系统通知与提示音。',
        keywords: ['通知', '声音', '提示音', '完成'],
      },
    ],
  },
  {
    id: 'connections',
    label: '账号与连接',
    description: 'B站账号、云同步与 MCP 外部工具。',
    keywords: ['账号', '连接', 'B站', 'bilibili', '同步', '服务器', 'MCP', '工具', 'Token'],
    kind: 'tabs',
    tabs: [
      {
        id: 'bili',
        label: 'B站账号',
        description: '扫码登录，用于收藏夹、稍后再看与订阅。',
        keywords: ['B站', 'bilibili', '账号', '登录', '收藏', '订阅', '扫码'],
      },
      {
        id: 'sync',
        label: '云同步',
        description: '服务器、笔记库 ID、Token 与自动同步。',
        keywords: ['同步', '云', '服务器', 'token', 'vault', '设备', '游标'],
      },
      {
        id: 'mcp',
        label: 'MCP 连接',
        description: '让 Agent 调用外部工具，默认关闭。',
        keywords: ['MCP', '模型上下文协议', 'Agent', '工具', 'server', '浏览器', 'OCR', 'PDF'],
      },
    ],
  },
  {
    id: 'about',
    label: '关于',
    description: '版本、当前环境与产品边界。',
    keywords: ['关于', '版本', '说明', '本地', '存储', '构建'],
    kind: 'about',
  },
]

export const SETTINGS_GROUPS: SettingsGroup[] = [
  { id: 'general', label: '通用', sections: SECTIONS.filter((section) => ['appearance', 'reading', 'shortcuts', 'storage'].includes(section.id)) },
  { id: 'studio', label: '制作', sections: SECTIONS.filter((section) => ['studio', 'models', 'automation'].includes(section.id)) },
  { id: 'connection', label: '连接', sections: SECTIONS.filter((section) => section.id === 'connections') },
  { id: 'about', label: '应用信息', sections: SECTIONS.filter((section) => section.kind === 'about') },
]

export const SETTINGS_SECTIONS = SECTIONS

export interface SettingsLocation {
  section: string
  tab?: string
}

const LEGACY_LOCATIONS: Record<string, SettingsLocation> = {
  production: { section: 'models', tab: 'ai' },
  ai: { section: 'models', tab: 'ai' },
  asr: { section: 'models', tab: 'asr' },
  search: { section: 'models', tab: 'search' },
  rag: { section: 'models', tab: 'rag' },
  visual: { section: 'models', tab: 'visual' },
  glossary: { section: 'models', tab: 'glossary' },
  make: { section: 'studio' },
  auto: { section: 'automation', tab: 'auto' },
  automation: { section: 'automation', tab: 'auto' },
  notify: { section: 'automation', tab: 'notify' },
  bili: { section: 'connections', tab: 'bili' },
  accounts: { section: 'connections', tab: 'bili' },
  sync: { section: 'connections', tab: 'sync' },
  mcp: { section: 'connections', tab: 'mcp' },
  data: { section: 'storage' },
  editor: { section: 'reading' },
  advanced: { section: 'about' },
}

export function resolveSettingsLocation(sectionId: string | undefined, tabId?: string): SettingsLocation {
  const requested = sectionId || 'appearance'
  const legacy = LEGACY_LOCATIONS[requested]
  const base: SettingsLocation = legacy ?? { section: requested }
  const section = SECTIONS.find((item) => item.id === base.section)
  if (!section) return { section: 'appearance' }
  if (!section.tabs?.length) return { section: section.id }
  const requestedTab = tabId || base.tab
  const tab = section.tabs.find((item) => item.id === requestedTab) ?? section.tabs[0]
  return { section: section.id, tab: tab.id }
}

export function canonicalSectionId(id: string | undefined): string {
  return resolveSettingsLocation(id).section
}

export function sectionById(id: string | undefined): SettingsSection | undefined {
  return SECTIONS.find((section) => section.id === canonicalSectionId(id))
}

export function tabById(section: SettingsSection | undefined, id: string | undefined): SettingsTab | undefined {
  if (!section?.tabs?.length) return undefined
  return section.tabs.find((tab) => tab.id === id) ?? section.tabs[0]
}

export function groupById(id: string | undefined): SettingsGroup | undefined {
  const section = sectionById(id)
  return SETTINGS_GROUPS.find((group) => group.sections.some((item) => item.id === section?.id))
}

export interface SettingsSearchEntry {
  key: string
  sectionId: string
  tabId?: string
  sectionLabel: string
  tabLabel?: string
  title: string
  description: string
  keywords: string[]
}

export const SETTINGS_SEARCH_ENTRIES: SettingsSearchEntry[] = SECTIONS.flatMap((section) => {
  if (!section.tabs?.length) {
    return [{
      key: section.id,
      sectionId: section.id,
      sectionLabel: section.label,
      title: section.label,
      description: section.description,
      keywords: section.keywords,
    }]
  }
  return section.tabs.map((tab) => ({
    key: `${section.id}:${tab.id}`,
    sectionId: section.id,
    tabId: tab.id,
    sectionLabel: section.label,
    tabLabel: tab.label,
    title: tab.label,
    description: tab.description,
    keywords: tab.keywords,
  }))
})
