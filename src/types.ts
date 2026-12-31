import type { AnnotationStyle } from './lib/annotationStyle'

export interface NoteMeta {
  id: string
  path: string
  relPath: string
  title: string
  up: string
  date: string
  published: string
  domain: string
  tags: string[]
  people: string[]
  events: string[]
  periods: string[]
  runId: string
  mtime: number
  chars: number
  annotationCount: number
  isNew: boolean
}

export interface ArtifactSource {
  kind: string
  label: string
  url: string
  author: string
  publishedAt: string
}

export interface ArtifactRun {
  projectId: string
  projectName: string
  runId: string
  nodeId: string
  prompt: string
  model: string
}

export interface ArtifactUsage {
  promptTokens: number
  completionTokens: number
  estimatedCost: number
  currency: string
}

export interface ArtifactAsset {
  name: string
  path: string
  kind: string
  bytes: number
}

export interface NoteLayoutMeta {
  renderer: string
  template: string
  revision: number
  bodyHash: string
  visualCount: number
  generatedAt: string
  jsonPath: string
  htmlPath: string
}

export interface NoteLayoutPayload {
  meta: NoteLayoutMeta
  html: string
}

export interface StudioArtifact {
  artifactId: string
  noteId: string
  noteRelPath: string
  title: string
  status: string
  revision: number
  generatedAt: string
  source: ArtifactSource | null
  run: ArtifactRun | null
  usage: ArtifactUsage | null
  assets: ArtifactAsset[]
  noteExists: boolean
  annotationCount: number
  derived: boolean
  error: string | null
  layout?: NoteLayoutMeta | null
}

export interface StudioInfo {
  folder: string
  url: string
  running: boolean
}

export interface OutboxReport {
  published: number
  skipped: number
  errors: string[]
  notes: string[]
}

export interface NoteDetail {
  meta: NoteMeta
  body: string
  artifact?: StudioArtifact | null
}

export interface AnnotationSegment {
  blockId: string
  start: number
  end: number
}

export interface Annotation {
  id: string
  noteId: string
  blockId: string
  segments: AnnotationSegment[]
  quote: string
  body: string
  kind: string
  color: string
  style: AnnotationStyle
  createdAt: number
}

export interface AnnotationRelocation {
  id: string
  blockId: string
}

export interface CommonPage {
  id: string
  url: string
  title: string
  groupName: string
  sortOrder: number
  createdAt: number
  updatedAt: number
  lastOpenedAt: number
  favicon: string
}

export interface CommonPageInput {
  id?: string
  url: string
  title: string
  groupName: string
  sortOrder?: number
}

export interface IndexStats {
  notes: number
  added: number
  updated: number
  removed: number
  skipped: number
  unchanged?: number
  elapsedMs: number
}

export interface IndexStatus {
  state: 'idle' | 'scanning' | 'indexing' | 'writing' | 'committing' | 'error'
  done: number
  total: number
  current: string
  generation: number
  error: string | null
  root: string | null
}

export interface AppStats {
  notes: number
  annotations: number
  vault: string | null
}

export interface CreatedNote {
  relPath: string
  id: string
}

export interface MoveReport {
  relPath: string
  linksRewritten: number
  filesScanned: number
}

export interface DeletedEntry {
  relPath: string
  trashPath: string
}

export interface CopyReport {
  relPath: string
  files: string[]
}

export interface ProductionTemplateStep {
  key: string
  label: string
}

export interface ProductionTemplate {
  id: string
  name: string
  group: string
  badge: string
  description: string
  pipeline: string[]
  sources: string[]
  steps: ProductionTemplateStep[]
}

export interface BiliVideoRef {
  bvid: string
  title: string
  author: string
  duration: number
  pubdate: number
  cover: string
  cid: number
  isChargeExclusive?: boolean
}

export interface ProductionSource {
  kind: 'text' | 'file' | 'bili' | 'favorites' | string
  text: string
  path: string
  url: string
  videos: BiliVideoRef[]
  pages: number[]
  description?: string
}

export interface ProductionOptions {
  prompt: string
  tags: string[]
  fields: string[]
  split: boolean
  exportMarkdown: boolean
  conflictAction?: string
  chapter: string
  maxChapters: number
  traceProvider: string
  traceMax: number
  traceClaims?: number
  drillCount: number
  mindDepth: number
  styles: string[]
  destination?: 'auto' | 'folder'
  folder?: string
  auto?: boolean
  subscriptionId?: string
  traceNoteId?: string
  traceNotePath?: string
  noteTask?: string
  noteMode?: 'analysis' | 'operation' | string
  extraTerms?: string[]
  sourceNotes?: string
  screenReader?: 'off' | 'vision' | string
  visualSkill?: string
  expandParentId?: string
  expandParentTitle?: string
  expandRootId?: string
  expandRootTitle?: string
  expandQuestion?: string
  expandQuote?: string
  expandBlockId?: string
  expandWhy?: string
  expandDepth?: number
  expandOrder?: number
}

export interface ProductionUsage {
  promptTokens: number
  uncachedInputTokens: number
  completionTokens: number
  cachedTokens: number
  cacheWriteTokens: number
  reasoningTokens: number
  audioSeconds: number
  estimatedCost: number
  currency: string
  priced: boolean
  providerCost: number
  providerCurrency: string
}

export interface ProductionStep {
  index: number
  key: string
  label: string
  status: string
  detail: string
}

export interface ProductionVariant {
  name: string
  body: string
  summary: string
}

export interface ProductionDrillItem {
  id: string
  question: string
  kind: string
  options: string[]
  answer: string
  note: string
}

export interface ProductionTraceItem {
  claim: string
  verdict: string
  source: string
  quote: string
}

export interface ProductionResult {
  body: string
  summary: string
  variants: ProductionVariant[]
  mindmap: string | null
  drill: ProductionDrillItem[]
  trace: ProductionTraceItem[]
  related: string[]
  notePath: string
}

export interface ProductionJob {
  id: string
  title: string
  templateId: string
  sourceKind: string
  source: ProductionSource
  options: ProductionOptions
  status: string
  progress: number
  currentStep: string
  error: string
  noteId: string
  noteRelPath: string
  auto: boolean
  retryCount: number
  nextRetryAt: number
  lastErrorKind: string
  result: ProductionResult | null
  usage: ProductionUsage
  createdAt: number
  updatedAt: number
  startedAt: number
  finishedAt: number
  steps: ProductionStep[]
}

export interface FactMention {
  noteId: string
  runId: string
  quote: string
  section: string
  blockId: string
  stance: string
}

export interface FactEvidence {
  url: string
  title: string
  domain: string
  relation: string
  quote: string
  checkedAt: number
}

export interface FactRelation {
  otherId: string
  text: string
  status: string
  relation: string
  confidence: number
}

export interface Fact {
  id: string
  text: string
  status: string
  createdAt: number
  updatedAt: number
  lastCheckedAt: number
  queries: string[]
  noteCount: number
  domain: string
  eventId: string
  historicalStatus: string
  claimKind: string
  citationCount: number
  mentions: FactMention[]
  evidence: FactEvidence[]
  related: FactRelation[]
}

export interface TraceNoteInput {
  noteId: string
  notePath: string
  title: string
  body: string
  traceClaims?: number
  traceMax?: number
}

/// Minimal provenance record: one note sentence and where it comes from.
/// `status` is only "found" (has original text) or "candidate" (needs it).
export interface NoteCitation {
  id: string
  noteId: string
  noteQuote: string
  workTitle: string
  sectionTitle: string
  author: string
  volume: string
  page: string
  originalText: string
  locator: string
  status: 'found' | 'candidate' | string
  passageId: string
  sourceId: string
  url: string
  snippet: string
  provider: string
  createdAt: number
  updatedAt: number
}

export interface CiteNoteReport {
  status: string
  summary: string
  citations: NoteCitation[]
  durationMs: number
}

export interface FillOriginalReport {
  citation: NoteCitation | null
  error: string
  usage: ProductionUsage
  searchUsage: SearchUsage
  durationMs: number
  sourceQuality: string
}

export interface SearchUsage {
  calls: number
  successfulCalls: number
  pricedCalls: number
  estimatedCost: number
  currency: string
}

export interface LocalCorpusReport {
  sourceId: string
  workTitle: string
  chars: number
  passages: number
}

export interface FactSplitChild {
  id: string
  text: string
  status: string
  existed: boolean
  evidenceCount: number
  citationCount: number
}

export interface FactSplit {
  id: string
  parentFactId: string
  parentText: string
  parentStatus: string
  children: FactSplitChild[]
  splitAt: number
  undoneAt: number
  canUndo: boolean
}

export interface HistoryIngestReport {
  searched: number
  fetched: number
  candidates: number
  autoEligible: number
  blocked: number
  sourcesWritten: number
  passagesWritten: number
  citationsCreated: number
  skippedExisting: boolean
  planSource: string
  work: string
  section: string
  notes: string[]
}

export interface HistoryCandidate {
  id: string
  factId: string
  provider: string
  title: string
  url: string
  snippet: string
  authority: string
  status: string
  reason: string
  workTitle: string
  sectionTitle: string
  sourceId: string
  citationId: string
  createdAt: number
}

export interface FactConflictResolution {
  id: string
  factA: string
  factB: string
  resolution: string
  note: string
  updatedAt: number
}

export interface FactReview {
  factId: string
  status: string
  note: string
  updatedAt: number
}

export interface ConflictResolutionInput {
  factA: string
  factB: string
  resolution: string
  note?: string
}

export interface SourceSearchHit {
  provider: string
  title: string
  url: string
  snippet: string
  sourceType: string
}

export interface SourceSearchLink {
  provider: string
  label: string
  url: string
  note: string
}

export interface SourceSearchResult {
  hits: SourceSearchHit[]
  links: SourceSearchLink[]
  notes: string[]
}

export interface Source {
  id: string
  workTitle: string
  sectionTitle: string
  author: string
  compiler: string
  era: string
  sourceType: string
  edition: string
  publisher: string
  publishYear: string
  volume: string
  repository: string
  url: string
  scanUrl: string
  callNumber: string
  language: string
  authenticityNote: string
  passageCount: number
  citationCount: number
  factCount: number
  createdAt: number
  updatedAt: number
}

export interface SourcePassage {
  id: string
  sourceId: string
  volume: string
  chapter: string
  page: string
  originalText: string
  translation: string
  variantOf: string
  scanUrl: string
  locator: string
  createdAt: number
}

export interface SourceInput {
  id?: string
  workTitle: string
  sectionTitle?: string
  author?: string
  compiler?: string
  era?: string
  sourceType?: string
  edition?: string
  publisher?: string
  publishYear?: string
  volume?: string
  repository?: string
  url?: string
  scanUrl?: string
  callNumber?: string
  language?: string
  authenticityNote?: string
}

export interface PassageInput {
  id?: string
  sourceId: string
  volume?: string
  chapter?: string
  page?: string
  originalText: string
  translation?: string
  variantOf?: string
  scanUrl?: string
  locator?: string
}

export interface FactCitation {
  id: string
  factId: string
  passageId: string
  relation: string
  quote: string
  locator: string
  confidence: number
  checkedAt: number
  sourceId: string
  workTitle: string
  sectionTitle: string
  author: string
  edition: string
  volume: string
  page: string
  originalText: string
  translation: string
  sourceType: string
  sourceUrl: string
  scanUrl: string
}

export interface SourceCitedFact {
  citationId: string
  factId: string
  text: string
  status: string
  historicalStatus: string
  relation: string
  quote: string
  locator: string
  noteIds: string[]
}

export interface SourceDetail {
  source: Source
  passages: SourcePassage[]
  facts: SourceCitedFact[]
}

export interface SourcePage {
  source: Source
  passages: SourcePassage[]
  total: number
  limit: number
  offset: number
}

export interface SourceReaderPage {
  source: Source
  paragraphs: string[]
  totalPassages: number
  totalPages: number
  page: number
  pageSize: number
  matchCount: number
  currentChapter: string
}

export interface SourceChapter {
  title: string
  offset: number
  passages: number
}

export interface HistoryEvent {
  id: string
  canonicalName: string
  aliases: string[]
  startDate: string
  endDate: string
  dateNote: string
  places: string[]
  actors: string[]
  summary: string
  factCount: number
  sourceCount: number
  noteCount: number
  createdAt: number
  updatedAt: number
}

export interface EventFact {
  id: string
  text: string
  status: string
  historicalStatus: string
  claimKind: string
  noteIds: string[]
}

export interface EventDetail {
  event: HistoryEvent
  facts: EventFact[]
  sources: Source[]
  noteIds: string[]
}

export interface EventInput {
  id?: string
  canonicalName: string
  aliases?: string[]
  startDate?: string
  endDate?: string
  dateNote?: string
  places?: string[]
  actors?: string[]
  summary?: string
}

export interface CitationInput {
  id?: string
  factId: string
  passageId: string
  relation: string
  quote?: string
  locator?: string
  confidence?: number
}

export interface FactCheck {
  id: string
  verdict: string
  provider: string
  model: string
  queries: string[]
  evidenceCount: number
  checkedAt: number
}

export interface FactMerge {
  id: string
  targetFactId: string
  sourceFactId: string
  targetText: string
  sourceText: string
  sourceStatus: string
  mergedAt: number
  undoneAt: number
  canUndo: boolean
}

export interface ProductionLog {
  id: number
  stepIndex: number | null
  level: string
  message: string
  createdAt: number
}

export interface ProductionJobCost {
  audioSeconds: number
  asrPricePerMinute: number
  asrCost: number
  aiCost: number
  aiCostSource: 'provider' | 'catalog' | 'none'
  totalCost: number
  currency: string
  asrPriceSource: 'job' | 'current' | 'none'
  asrPriced: boolean
  aiPriced: boolean
  fullyPriced: boolean
}

export interface ProductionJobDetail {
  job: ProductionJob
  logs: ProductionLog[]
  cost: ProductionJobCost
}

export interface ProductionRunNode {
  key: string
  label: string
  status: string
  attempt: number
  startedAt: number
  endedAt: number
  tokens: number
  cost: number
  summary: string
  error: string
}

export interface ProductionRunArtifact {
  id: number
  jobId: string
  nodeKey: string
  kind: string
  name: string
  path: string
  bytes: number
  sha256: string
  meta: string
  createdAt: number
}

export interface ProductionRunGraph {
  nodes: ProductionRunNode[]
  artifacts: ProductionRunArtifact[]
}

export interface ProductionRunSnapshot {
  job: ProductionJob
  graph: ProductionRunGraph
  logs: ProductionLog[]
  lastLogId: number
}

export interface ProductionResumeStep {
  key: string
  label: string
  units: number
  tokens: number
}

export interface ProductionResumeInfo {
  canResume: boolean
  reason: string
  checkpointCount: number
  checkpointBytes: number
  savedTokens: number
  steps: ProductionResumeStep[]
  checkpointAt: number
  published: boolean
  vaultMatches: boolean
  configReady: boolean
  configChanged: boolean
}

export interface ProductionConflict {
  noteId: string
  title: string
  notePath: string
  currentChars: number
  generatedChars: number
  generatedRevision: number
  edited: boolean
}

export interface TestModelResult {
  provider: string
  model: string
  latencyMs: number
  reply: string
  promptTokens: number
  completionTokens: number
  providerCost: number
  providerCurrency: string
}

export interface ProductionVersion {
  id: string
  kind: 'generated' | 'manual' | string
  label: string
  isCurrent: boolean
  isActive: boolean
  reason: string
  note: string
  revision: number | null
  chars: number
  bytes: number
  createdAt: number
}

export interface ProductionDuplicateNote {
  noteId: string
  relPath: string
  title: string
  chars: number
  modifiedAt: number
  annotationCount: number
  reason: string
}

export interface VersionConsolidationReport {
  merged: number
  snapshots: string[]
  trashed: string[]
  skipped: string[]
}

export interface ProductionStartRequest {
  templateId: string
  title: string
  source: ProductionSource
  options: ProductionOptions
}

export interface ExpandStartInput {
  parentId: string
  parentPath?: string
  title?: string
  question?: string
  quote?: string
  blockId?: string
  why?: string
  extra?: string
}

export interface ExpandSeed {
  quote: string
  blockId: string
  key: number
}

export interface ExpandNode {
  id: string
  relPath: string
  title: string
  parentId: string
  question: string
  quote: string
  blockId: string
  why: string
  depth: number
  createdAt: number
  jobId: string
  state: 'open' | 'progress' | 'resolved' | string
  order: number
  isCurrent: boolean
}

export interface ExpandTree {
  rootId: string
  rootTitle: string
  currentId: string
  nodes: ExpandNode[]
}

export interface ExpandPromotedChild {
  id: string
  relPath: string
  previousParentId: string
}

export interface ExpandDeleteResult {
  deleted: DeletedEntry[]
  promoted: ExpandPromotedChild[]
}

export interface ExpandCreated {
  id: string
  relPath: string
  title: string
  parentId: string
  depth: number
  order: number
}

export interface ExpandSearchHit {
  id: string
  relPath: string
  title: string
  question: string
  state: 'open' | 'progress' | 'resolved' | string
  snippet: string
  matchedIn: 'title' | 'body' | 'question' | string
  isCurrent: boolean
  depth: number
}

export interface ProductionSettings {
  aiProvider: string
  aiProtocol: string
  aiBaseUrl: string
  aiModel: string
  hasAiKey: boolean
  aiExchangeRate: number
  monthlyBudgetCny: number
  asrEngine: string
  asrBaseUrl: string
  asrModel: string
  hasAsrKey: boolean
  asrFallbackBaseUrl: string
  asrFallbackModel: string
  hasAsrFallbackKey: boolean
  asrPricePerMinute: number
  searchProvider: string
  hasSearchKey: boolean
  hasCtextKey: boolean
  searchMaxResults: number
  ragEnabled: boolean
  ragBaseUrl: string
  ragEmbeddingModel: string
  ragRerankModel: string
  hasRagKey: boolean
  visualEnabled: boolean
  visualBaseUrl: string
  visualModel: string
  hasVisualKey: boolean
  visualSkill: string
  visualLayout: boolean
  biliLoggedIn: boolean
  biliName: string
  biliMid: number
  defaultTemplate: string
  retries: number
  notify: boolean
  sound: boolean
  ffmpegPath: string
  defaultPrompt: string
  defaultFields: string[]
  glossary: GlossaryTerm[]
}

export interface GlossaryTerm {
  canonical: string
  aliases: string[]
  context: string[]
  ambiguous: boolean
}

export interface VisualSkillInfo {
  id: string
  name: string
  description: string
  version: string
  runtime: 'prompt' | 'agent' | 'command' | string
  output: string
  source: string
  builtin: boolean
  installed: boolean
  ready: boolean
  issue: string
  path: string
  maxVisuals: number
}

export interface VisualRerunInput {
  noteId?: string
  notePath: string
  visualSkill?: string
  visualMode?: 'layout' | 'legacy' | ''
}

export interface VisualRerunResult {
  noteRelPath: string
  noteId: string
  revision: number
  visualCount: number
  visualSkill: string
  visualSkillName: string
  changed: boolean
  detail: string
  warning: string
}

export interface ProductionSaveSettings {
  aiProvider?: string
  aiProtocol?: string
  aiBaseUrl?: string
  aiModel?: string
  aiKey?: string
  aiExchangeRate?: number
  monthlyBudgetCny?: number
  asrEngine?: string
  asrBaseUrl?: string
  asrModel?: string
  asrKey?: string
  asrFallbackBaseUrl?: string
  asrFallbackModel?: string
  asrFallbackKey?: string
  asrPricePerMinute?: number
  searchProvider?: string
  searchKey?: string
  ctextKey?: string
  searchMaxResults?: number
  ragEnabled?: boolean
  ragBaseUrl?: string
  ragEmbeddingModel?: string
  ragRerankModel?: string
  ragKey?: string
  visualEnabled?: boolean
  visualBaseUrl?: string
  visualModel?: string
  visualKey?: string
  visualSkill?: string
  visualLayout?: boolean
  defaultTemplate?: string
  retries?: number
  notify?: boolean
  sound?: boolean
  ffmpegPath?: string
  defaultPrompt?: string
  defaultFields?: string[]
  glossary?: GlossaryTerm[]
}

export interface SubscriptionFilters {
  minDurationSec: number
  maxDurationSec: number
  includeKeywords: string
  excludeKeywords: string
}

export interface ProductionSubscription {
  id: string
  kind: 'up' | 'favorites'
  mediaId: number
  mid: number
  name: string
  avatar: string
  enabled: boolean
  intervalMinutes: number
  templateId: string
  prompt: string
  filters: SubscriptionFilters
  baselineAt: number
  lastCheckedAt: number
  nextCheckAt: number
  lastError: string
  lastMessage: string
  consecutiveFailures: number
  createdAt: number
  updatedAt: number
  latestTitle: string
  latestBvid: string
  latestPubdate: number
  latestCover: string
  queuedCount: number
  seenCount: number
  autoClassify: boolean
  targetFolder: string
}

export interface SubscriptionInput {
  id?: string
  kind?: 'up' | 'favorites'
  mediaId?: number
  mid: number
  name?: string
  avatar?: string
  enabled?: boolean
  intervalMinutes?: number
  templateId?: string
  prompt?: string
  filters?: SubscriptionFilters
  backfill?: number
  autoClassify?: boolean
  targetFolder?: string
}

export interface SeenVideo {
  mid: number
  bvid: string
  author?: string
  title: string
  pubdate: number
  duration: number
  cover: string
  status: string
  jobId: string
  noteId: string
  attempts: number
  lastError: string
  nextAttemptAt: number
  finishedAt: number
  firstSeenAt: number
  updatedAt: number
  favTime?: number
  classifiedTemplate?: string
}

export interface AutoBlocker {
  kind: string
  message: string
  action: string
}

export interface AutoHealth {
  enabled: boolean
  ready: boolean
  discoveryReady: boolean
  blockers: AutoBlocker[]
  ffmpegPath: string
  pending: number
  queued: number
  retrying: number
  blocked: number
  todayDone: number
  todayFailed: number
  lastSuccessAt: number
  nextRetryAt: number
  checkedAt: number
  todayStart: number
}

export interface AutoSettings {
  enabled: boolean
  pauseOnBudget: boolean
  maxPerCheck: number
  maxPerDay: number
  defaultIntervalMinutes: number
  closeToTray: boolean
  autostart: boolean
  monthlySpendCny: number
  monthlyBudgetCny: number
  biliLoggedIn: boolean
}

export interface SaveAutoSettings {
  enabled?: boolean
  pauseOnBudget?: boolean
  maxPerCheck?: number
  maxPerDay?: number
  defaultIntervalMinutes?: number
  closeToTray?: boolean
  autostart?: boolean
}

export interface SubscriptionCheckResult {
  checkedAt: number
  baseline: boolean
  newTasks: number
  skippedExisting: number
  skippedFilter: number
  skippedCharge: number
  remaining: number
  message: string
}

export interface BiliUpProfile {
  mid: number
  name: string
  face: string
  fans: number
}

export interface PromptVersion {
  version: number
  name: string
  description: string
  system: string
  chars: number
  createdAt: number
}

export interface ProductionPrompt {
  id: string
  name: string
  description: string
  system: string
  builtin: boolean
  createdAt: number
  updatedAt: number
}

export interface BiliAccount {
  mid: number
  name: string
  face: string
}

export interface BiliVideoPage {
  items: BiliVideoRef[]
  page: number
  hasMore: boolean
  total: number
}

export interface BiliFolder {
  id: number
  title: string
  count: number
}

export interface BiliPage {
  cid: number
  page: number
  part: string
  duration: number
}

export interface BiliVideoPreview {
  bvid: string
  title: string
  author: string
  ownerMid: number
  duration: number
  pubdate: number
  cover: string
  description: string
  pages: BiliPage[]
  isChargeExclusive: boolean
}

export interface BiliFollowing {
  mid: number
  name: string
  face: string
  sign: string
}

export interface BiliFollowingPage {
  items: BiliFollowing[]
  page: number
  hasMore: boolean
  total: number
}

export interface BiliLoginStart {
  qrcodeKey: string
  url: string
  modules: boolean[][]
  expiresIn: number
}

export interface BiliLoginPoll {
  status: string
  message: string
  account: BiliAccount | null
}

export interface ProductionDataUsage {
  jobs: number
  finished: number
  tempBytes: number
  outboxBytes: number
  checkpointBytes: number
}

export interface ProductionClearTempResult {
  clearedBytes: number
  keptJobs: number
  keptBytes: number
}

export interface ProviderPreset {
  id: string
  name: string
  protocol: string
  baseUrl: string
  defaultModel: string
  keyRequired: boolean
  local: boolean
  supportsModels: boolean
  supportsBalance: boolean
  docsUrl: string
  catalogId: string
  note: string
}

export interface PriceQuote {
  inputUsd: number
  outputUsd: number
  cacheReadUsd: number
  cacheWriteUsd: number
  inputCny: number
  outputCny: number
  cacheReadCny: number
  cacheWriteCny: number
  cacheReadPriced: boolean
  cacheWritePriced: boolean
  exchangeRate: number
  source: string
  updatedAt: number
  matchedKey: string
  note: string
}

export interface ModelOption {
  id: string
  name: string
  contextLength: number
  maxOutput: number
  price: PriceQuote | null
  source: string
}

export interface ModelPrice {
  provider: string
  model: string
  inputCny: number
  outputCny: number
  updatedAt: number
}

export interface ModelList {
  models: ModelOption[]
  source: string
  warning: string
  fetchedAt: number
}

export interface BalanceEntry {
  label: string
  amount: string
  currency: string
}

export interface BalanceResult {
  provider: string
  providerLabel: string
  entries: BalanceEntry[]
  fetchedAt: number
}

export interface AsrUsageKey {
  maskedApiKey: string
  amount: number
  requests: number
  audioSeconds: number
}

export interface AsrUsageRecord {
  date: string
  name: string
  maskedApiKey: string
  currency: string
  amount: number
  requests: number
  audioSeconds: number
}

export interface AsrUsageSummary {
  startDate: string
  endDate: string
  currency: string
  totalAmount: number
  totalRequests: number
  totalAudioSeconds: number
  keys: AsrUsageKey[]
  records: AsrUsageRecord[]
  note: string
}

export interface UsageSummary {
  month: string
  spendCny: number
  budgetCny: number
  percent: number
  jobs: number
  pricedJobs: number
  actualJobs: number
  usageEvents: number
  recentEvents: Array<{
    id: string
    kind: string
    label: string
    model: string
    promptTokens: number
    completionTokens: number
    estimatedCost: number
    currency: string
    priced: boolean
    createdAt: number
  }>
  tokens: number
  byModel: Array<{ model: string; spendCny: number; tokens: number; jobs: number }>
}

export interface PluginSetting {
  key: string
  label: string
  type: 'boolean' | 'text' | 'select' | 'number'
  default?: unknown
  options?: string[]
  optionLabels?: Record<string, string>
  placeholder?: string
}

export interface PluginCommand {
  id: string
  title: string
  description: string
  context: 'note'
  primary: boolean
  icon: string
  when: 'always' | 'history'
}

export interface PluginPanelField {
  key: string
  label: string
  type: 'text' | 'number'
  placeholder?: string
}

export interface PluginPanel {
  id: string
  title: string
  url: string
  local?: string
  width: number
  height: number
  fields: PluginPanelField[]
  context: string
  capabilities: string[]
  /** Debug-only loopback dev server; always empty in release builds. */
  devPaneUrl?: string
}

export interface PluginInfo {
  id: string
  name: string
  version: string
  apiVersion: number
  description: string
  author: string
  homepage: string
  repository: string
  registry: string
  license: string
  minAppVersion: string
  features: string[]
  icon: string
  screenshots: string[]
  main: string
  permissions: string[]
  grantedPermissions: string[]
  enabled: boolean
  needsPermission: boolean
  settings: PluginSetting[]
  settingsValues: Record<string, unknown>
  commands: PluginCommand[]
  panels: PluginPanel[]
  previousVersion: string
  sizeBytes: number
  storageBytes: number
  installSource: string
  signatureKeyId: string
  signatureVerified: boolean
  error: string
  path: string
}

export interface PluginInstallResult {
  plugin: PluginInfo
  replaced: boolean
  previousVersion: string
  addedPermissions: string[]
  removedPermissions: string[]
}

export interface PluginUpdateStatus {
  id: string
  name: string
  currentVersion: string
  latestVersion: string
  updateAvailable: boolean
  compatible: boolean
  minAppVersion: string
  zip: string
  sha256: string
  source: string
  error: string
}

export interface PluginCatalogSignature {
  keyId: string
  value: string
}

export interface PluginCatalogRelease {
  version: string
  minAppVersion: string
  zip: string
  sha256: string
  size: number
  publishedAt: string
  permissions: string[]
  capabilities: string[]
  changelog: string
  screenshots: string[]
  signature?: PluginCatalogSignature | null
  signatureVerified: boolean
  signatureError: string
}

export interface PluginCatalogEntry {
  id: string
  name: string
  summary: string
  description: string
  author: string
  license: string
  repository: string
  categories: string[]
  keywords: string[]
  latest: PluginCatalogRelease
}

export interface PluginCatalog {
  schemaVersion: number
  generatedAt: string
  hostVersion: string
  verified: boolean
  plugins: PluginCatalogEntry[]
}

export interface PluginAuditEvent {
  timestamp: number
  pluginId: string
  capability: string
  method: string
  durationMs: number
  ok: boolean
  error: string
}

export interface PluginRunResult {
  markdown?: string
  message?: string
  panel?: {
    id: string
    params: Record<string, string | number | boolean>
  }
}

export interface McpConfigView {
  path: string
  exists: boolean
  text: string
  serverCount: number
  enabledCount: number
  allowedToolCount: number
  error: string
}

export interface McpTestResult {
  id: string
  transport: string
  ok: boolean
  tools: string[]
  error: string
  elapsedMs: number
}

export interface MapContext {
  year: number | null
  yearText: string
  place: string
  person: string
  event: string
  confidence: number
  reason: string
  cached: boolean
  stale: boolean
  source: 'note' | 'ai' | 'cache' | string
  origin: 'ai' | 'manual' | string
  promptTokens: number
  uncachedInputTokens: number
  completionTokens: number
  cachedTokens: number
  cacheWriteTokens: number
  reasoningTokens: number
  durationMs: number
  providerCost: number | null
  providerCurrency: string
  estimatedCost: number
  currency: string
  priced: boolean
  model: string
}

export interface MapContextInput {
  year: number | null
  yearText?: string
  place: string
  person?: string
  event?: string
  source?: 'ai' | 'manual'
  confidence?: number
  reason?: string
}

export type ChatScope = 'library' | 'note'

export interface ChatThread {
  id: string
  title: string
  noteId: string
  noteTitle: string
  scope: ChatScope
  createdAt: number
  updatedAt: number
  messageCount: number
}

export interface ChatCitation {
  id: string
  noteId: string
  noteTitle: string
  date: string
  section: string
  quote: string
  kind: string
  tags: string[]
}

export interface ChatStep {
  stage: string
  label: string
  detail: string
}

export interface ChatUsage {
  promptTokens: number
  completionTokens: number
}

export interface ChatMessageRecord {
  id: string
  threadId: string
  role: 'user' | 'assistant' | string
  content: string
  citations: ChatCitation[]
  trace: ChatStep[]
  createdAt: number
}

export interface ChatThreadDetail {
  thread: ChatThread
  messages: ChatMessageRecord[]
}

export interface ChatAskResult {
  thread: ChatThread
  answer: string
  citations: ChatCitation[]
  trace: ChatStep[]
  usage: ChatUsage
  grounded: boolean
  warning: string
}

export interface ResourceProcess {
  pid: number
  name: string
  role: 'app' | 'webview-browser' | 'webview-renderer' | 'webview-gpu' | 'webview-utility' | 'webview' | 'helper' | string
  cpuPercent: number
  cpuTimeMs: number
  privateBytes: number
  workingSetBytes: number
  readBytes: number
  writtenBytes: number
  runTimeSecs: number
}

export interface ResourceHistoryPoint {
  timestamp: number
  machineCpuPercent: number
  privateBytes: number
  workingSetBytes: number
  processes: number
}

export interface ResourceSnapshot {
  sampledAt: number
  appPid: number
  uptimeSecs: number
  cpuCount: number
  processCpuPercent: number
  machineCpuPercent: number
  cpuTimeTotalMs: number
  privateBytes: number
  workingSetBytes: number
  readBytesTotal: number
  writtenBytesTotal: number
  readBytesPerSec: number
  writtenBytesPerSec: number
  systemCpuPercent: number
  systemMemoryTotal: number
  systemMemoryUsed: number
  processes: ResourceProcess[]
  history: ResourceHistoryPoint[]
}

export interface PluginMetricInput {
  pluginId: string
  commandId: string
  noteId?: string
  startedAt: number
  ok: boolean
  wallMs: number
  sourceMs: number
  workerBootMs: number
  runMs: number
  hostMs: number
  cpuMs: number
  rendererCpuMs: number
  readBytes: number
  writeBytes: number
  memoryDeltaBytes: number
  rendererMemoryDeltaBytes: number
  workerHeapBytes: number | null
  resultBytes: number
  error: string
}

export interface PluginMetricRecord extends PluginMetricInput {
  id: number
}

export interface PluginMetricSummary {
  pluginId: string
  runs: number
  okRuns: number
  failedRuns: number
  lastStartedAt: number
  lastError: string
  wallP50Ms: number
  wallP95Ms: number
  wallMaxMs: number
  bootP50Ms: number
  runP50Ms: number
  runP95Ms: number
  cpuP50Ms: number
  cpuP95Ms: number
  rendererCpuP50Ms: number
  rendererCpuP95Ms: number
  memoryDeltaP50Bytes: number
  rendererMemoryDeltaP50Bytes: number
  resultP50Bytes: number
  totalCpuMs: number
  totalReadBytes: number
  totalWriteBytes: number
}

export interface PluginPanelMetricInput {
  pluginId: string
  panelId: string
  noteId?: string
  openedAt: number
  durationMs: number
  loadMs: number
  cpuMs: number
  rendererCpuMs: number
  readBytes: number
  writeBytes: number
  memoryDeltaBytes: number
  rendererMemoryDeltaBytes: number
  error: string
}

export interface PluginPanelMetricRecord extends PluginPanelMetricInput {
  id: number
}

export interface PluginPanelMetricSummary {
  pluginId: string
  panelId: string
  sessions: number
  ratedSessions: number
  totalOpenMs: number
  totalCpuMs: number
  totalRendererCpuMs: number
  cpuPerMinMs: number
  rendererCpuPerMinMs: number
  loadP50Ms: number
  durationP50Ms: number
  memoryDeltaP50Bytes: number
  rendererMemoryDeltaP50Bytes: number
  lastOpenedAt: number
  lastError: string
}
