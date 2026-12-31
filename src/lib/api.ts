import { invoke } from '@tauri-apps/api/core'
import { listen, type UnlistenFn } from '@tauri-apps/api/event'
import { open } from '@tauri-apps/plugin-dialog'

import type {
  FactCheck,
  FactMerge,
  FactCitation,
  Source,
  SourcePage,
  SourceReaderPage,
  SourceChapter,
  SourceSearchResult,
  SourceInput,
  SourcePassage,
  PassageInput,
  CitationInput,
  HistoryEvent,
  EventDetail,
  EventInput,
  Annotation,
  AnnotationSegment,
  AnnotationRelocation,
  AppStats,
  CommonPage,
  CommonPageInput,
  CopyReport,
  CreatedNote,
  DeletedEntry,
  IndexStats,
  IndexStatus,
  MoveReport,
  NoteDetail,
  NoteLayoutPayload,
  NoteMeta,
  OutboxReport,
  StudioArtifact,
  StudioInfo,
  ProductionTemplate,
  ProductionJob,
  ProductionConflict,
  ProductionJobDetail,
  ProductionRunGraph,
  ProductionRunSnapshot,
  ProductionResumeInfo,
  ProductionStartRequest,
  ProductionVersion,
  ProductionDuplicateNote,
  VersionConsolidationReport,
  TestModelResult,
  ProductionSettings,
  ProductionSaveSettings,
  ProductionPrompt,
  PromptVersion,
  BiliAccount,
  BiliFolder,
  BiliFollowingPage,
  BiliVideoRef,
  BiliVideoPage,
  BiliVideoPreview,
  BiliLoginStart,
  BiliLoginPoll,
  ProductionClearTempResult,
  ProductionDataUsage,
  ProviderPreset,
  ModelList,
  ModelPrice,
  PriceQuote,
  BalanceResult,
  AsrUsageSummary,
  UsageSummary,
  AutoSettings,
  AutoHealth,
  Fact,
  FactConflictResolution,
  FactReview,
  FactSplit,
  ConflictResolutionInput,
  HistoryCandidate,
  HistoryIngestReport,
  TraceNoteInput,
  BiliUpProfile,
  ExpandStartInput,
  ExpandTree,
  ExpandDeleteResult,
  ExpandCreated,
  ExpandSearchHit,
  ProductionSubscription,
  SaveAutoSettings,
  SeenVideo,
  SubscriptionCheckResult,
  SubscriptionInput,
  NoteCitation,
  CiteNoteReport,
  FillOriginalReport,
  LocalCorpusReport,
  MapContext,
  MapContextInput,
  PluginInfo,
  PluginInstallResult,
  PluginUpdateStatus,
  PluginCatalog,
  McpConfigView,
  McpTestResult,
  VisualSkillInfo,
  VisualRerunInput,
  VisualRerunResult,
} from '../types'

export function getVault(): Promise<string | null> {
  return invoke<string | null>('get_vault')
}

export function setVault(path: string): Promise<IndexStats> {
  return invoke<IndexStats>('set_vault', { path })
}

export function reindex(): Promise<IndexStats> {
  return invoke<IndexStats>('reindex')
}

export function listNotes(): Promise<NoteMeta[]> {
  return invoke<NoteMeta[]>('list_notes')
}

export function listCommonPages(): Promise<CommonPage[]> {
  return invoke<CommonPage[]>('common_pages_list')
}

export function saveCommonPage(input: CommonPageInput): Promise<CommonPage> {
  return invoke<CommonPage>('common_page_save', { input })
}

export function deleteCommonPage(id: string): Promise<void> {
  return invoke<void>('common_page_delete', { id })
}

export function touchCommonPage(id: string): Promise<CommonPage | null> {
  return invoke<CommonPage | null>('common_page_touch', { id })
}

export function getNote(id: string): Promise<NoteDetail | null> {
  return invoke<NoteDetail | null>('get_note', { id })
}

export function getNoteLayout(noteId: string, revision?: number): Promise<NoteLayoutPayload | null> {
  return invoke<NoteLayoutPayload | null>('get_note_layout', {
    noteId,
    revision: revision ?? null,
  })
}

export function noteAssetData(noteRelPath: string, src: string): Promise<string> {
  return invoke<string>('note_asset_data', { noteRelPath, src })
}

export function searchNotes(query: string): Promise<NoteMeta[]> {
  return invoke<NoteMeta[]>('search_notes', { query })
}

export function listAnnotations(noteId: string): Promise<Annotation[]> {
  return invoke<Annotation[]>('list_annotations', { noteId })
}

export function setAppAudioVolume(volume: number): Promise<void> {
  return invoke<void>('set_app_audio_volume', { volume })
}

export function addAnnotation(input: {
  noteId: string
  blockId: string
  quote: string
  body: string
  kind: string
  segments?: AnnotationSegment[]
  color?: string
  style?: string
}): Promise<Annotation> {
  return invoke<Annotation>('add_annotation', input)
}

export function updateAnnotation(id: string, body: string, color: string, style: string): Promise<Annotation> {
  return invoke<Annotation>('update_annotation', { id, body, color, style })
}

export function deleteAnnotation(id: string): Promise<void> {
  return invoke<void>('delete_annotation', { id })
}

export function relocateAnnotations(noteId: string, mappings: AnnotationRelocation[]): Promise<number> {
  return invoke<number>('relocate_annotations', { noteId, mappings })
}

export function listFolders(): Promise<string[]> {
  return invoke<string[]>('list_folders')
}

export function createNote(parent: string, title: string): Promise<CreatedNote> {
  return invoke<CreatedNote>('create_note', { parent, title })
}

export function createFolder(parent: string, name: string): Promise<string> {
  return invoke<string>('create_folder', { parent, name })
}

export function renameEntry(relPath: string, newName: string): Promise<MoveReport> {
  return invoke<MoveReport>('rename_entry', { relPath, newName })
}

export function moveEntry(relPath: string, newParent: string): Promise<MoveReport> {
  return invoke<MoveReport>('move_entry', { relPath, newParent })
}

export function deleteEntry(relPath: string): Promise<DeletedEntry> {
  return invoke<DeletedEntry>('delete_entry', { relPath })
}

export function restoreEntry(trashPath: string, relPath: string): Promise<string> {
  return invoke<string>('restore_entry', { trashPath, relPath })
}

export function duplicateEntry(relPath: string, newParent: string): Promise<CopyReport> {
  return invoke<CopyReport>('duplicate_entry', { relPath, newParent })
}

export function copyEntry(relPath: string, newParent: string): Promise<CopyReport> {
  return invoke<CopyReport>('copy_entry', { relPath, newParent })
}

export function revealEntry(relPath: string): Promise<void> {
  return invoke<void>('reveal_entry', { relPath })
}

export function listArtifacts(): Promise<StudioArtifact[]> {
  return invoke<StudioArtifact[]>('list_artifacts')
}

export function getStudioInfo(): Promise<StudioInfo> {
  return invoke<StudioInfo>('studio_info')
}

export function openScribeFlow(newProject = false): Promise<void> {
  return invoke<void>('open_scribeflow', { newProject })
}

export function drainOutbox(): Promise<OutboxReport> {
  return invoke<OutboxReport>('drain_outbox')
}

export function getStats(): Promise<AppStats> {
  return invoke<AppStats>('get_stats')
}

export function getIndexStatus(): Promise<IndexStatus> {
  return invoke<IndexStatus>('get_index_status')
}

export function onIndexStatus(
  handler: (status: IndexStatus) => void,
): Promise<UnlistenFn> {
  return listen<IndexStatus>('index-status', (event) => handler(event.payload))
}

export function appReady(): Promise<void> {
  return invoke<void>('app_ready')
}

export function onVaultChanged(
  handler: (stats: IndexStats) => void,
): Promise<UnlistenFn> {
  return listen<IndexStats>('vault-changed', (event) => handler(event.payload))
}

export async function chooseVaultFolder(): Promise<string | null> {
  const selected = await open({
    directory: true,
    multiple: false,
    title: '选择笔记库',
  })
  return typeof selected === 'string' ? selected : null
}

export function errorText(error: unknown): string {
  if (typeof error === 'string') return error
  if (error instanceof Error) return error.message
  return String(error)
}

export function productionTemplates(): Promise<ProductionTemplate[]> {
  return invoke<ProductionTemplate[]>('production_templates')
}

export function productionList(): Promise<ProductionJob[]> {
  return invoke<ProductionJob[]>('production_list')
}

export function productionGet(id: string): Promise<ProductionJobDetail | null> {
  return invoke<ProductionJobDetail | null>('production_get', { id })
}

export function productionRunGraph(id: string): Promise<ProductionRunGraph> {
  return invoke<ProductionRunGraph>('production_run_graph', { id })
}

export function productionRunSnapshot(id: string, afterLogId = 0): Promise<ProductionRunSnapshot> {
  return invoke<ProductionRunSnapshot>('production_run_snapshot', { id, afterLogId })
}

export function productionArtifactText(id: number): Promise<string> {
  return invoke<string>('production_artifact_text', { id })
}

export function productionTestModel(provider: string, baseUrl: string, model: string, apiKey = ''): Promise<TestModelResult> {
  return invoke<TestModelResult>('production_test_model', { provider, baseUrl, model, apiKey })
}

export function productionVersions(noteId: string): Promise<ProductionVersion[]> {
  return invoke<ProductionVersion[]>('production_versions', { noteId })
}

export function productionDuplicateNotes(noteId: string, notePath = ''): Promise<ProductionDuplicateNote[]> {
  return invoke<ProductionDuplicateNote[]>('production_duplicate_notes', {
    noteId,
    notePath: notePath || null,
  })
}

export function productionConsolidateVersions(noteId: string, notePath = ''): Promise<VersionConsolidationReport> {
  return invoke<VersionConsolidationReport>('production_consolidate_versions', {
    noteId,
    notePath: notePath || null,
  })
}

export function productionVersionContent(noteId: string, versionId: string): Promise<string> {
  return invoke<string>('production_version_content', { noteId, versionId })
}

export function productionVersionAnnotate(noteId: string, versionId: string, note: string): Promise<void> {
  return invoke<void>('production_version_annotate', { noteId, versionId, note })
}

export function productionRestoreVersion(noteId: string, versionId: string): Promise<string> {
  return invoke<string>('production_restore_version', { noteId, versionId })
}

export function productionConflictCheck(request: ProductionStartRequest): Promise<ProductionConflict | null> {
  return invoke<ProductionConflict | null>('production_conflict_check', { request })
}

export function productionStart(request: ProductionStartRequest): Promise<ProductionJob> {
  return invoke<ProductionJob>('production_start', { request })
}

export function productionExpandStart(input: ExpandStartInput): Promise<ProductionJob> {
  return invoke<ProductionJob>('production_expand_start', { input })
}

export function productionExpandTree(noteId: string, notePath = ''): Promise<ExpandTree> {
  return invoke<ExpandTree>('production_expand_tree', { noteId, notePath })
}

export function productionExpandCreate(input: {
  parentId: string
  parentPath: string
  title: string
  question: string
  quote: string
  blockId: string
  requestKey: string
}): Promise<ExpandCreated> {
  return invoke<ExpandCreated>('production_expand_create', { input })
}

export function productionExpandRename(noteId: string, notePath: string, title: string): Promise<string> {
  return invoke<string>('production_expand_rename', { noteId, notePath, title })
}

export function productionExpandSearch(
  noteId: string,
  notePath: string,
  query: string,
): Promise<ExpandSearchHit[]> {
  return invoke<ExpandSearchHit[]>('production_expand_search', { noteId, notePath, query })
}

export function productionExpandSetStatus(
  noteId: string,
  notePath: string,
  resolved: boolean,
): Promise<void> {
  return invoke<void>('production_expand_set_status', { noteId, notePath, resolved })
}

export function productionExpandReorder(parentId: string, noteIds: string[]): Promise<void> {
  return invoke<void>('production_expand_reorder', { parentId, noteIds })
}

export function productionExpandReparent(input: {
  noteId: string
  notePath: string
  newParentId: string
  newParentPath: string
}): Promise<void> {
  return invoke<void>('production_expand_reparent', input)
}

export function productionExpandDelete(
  noteId: string,
  notePath: string,
  cascade: boolean,
): Promise<ExpandDeleteResult> {
  return invoke<ExpandDeleteResult>('production_expand_delete', { noteId, notePath, cascade })
}

export function productionCancel(id: string): Promise<void> {
  return invoke<void>('production_cancel', { id })
}

export function productionRetry(id: string): Promise<ProductionJob> {
  return invoke<ProductionJob>('production_retry', { id })
}

export function productionResumeInfo(id: string): Promise<ProductionResumeInfo> {
  return invoke<ProductionResumeInfo>('production_resume_info', { id })
}

export function productionResume(id: string): Promise<ProductionJob> {
  return invoke<ProductionJob>('production_resume', { id })
}

export function productionRename(id: string, title: string): Promise<ProductionJob> {
  return invoke<ProductionJob>('production_rename', { id, title })
}

export function productionDelete(id: string): Promise<void> {
  return invoke<void>('production_delete', { id })
}

export function productionSettings(): Promise<ProductionSettings> {
  return invoke<ProductionSettings>('production_settings')
}

export function productionVisualSkills(): Promise<VisualSkillInfo[]> {
  return invoke<VisualSkillInfo[]>('production_visual_skills')
}

export function productionImportVisualSkill(path: string): Promise<VisualSkillInfo> {
  return invoke<VisualSkillInfo>('production_import_visual_skill', { path })
}

export function productionOpenVisualSkillsDir(): Promise<string> {
  return invoke<string>('production_open_visual_skills_dir')
}

export function productionRerunVisual(input: VisualRerunInput): Promise<VisualRerunResult> {
  return invoke<VisualRerunResult>('production_rerun_visual', { input })
}

export function productionSaveSettings(input: ProductionSaveSettings): Promise<ProductionSettings> {
  return invoke<ProductionSettings>('production_save_settings', { input })
}

export function productionPrompts(): Promise<ProductionPrompt[]> {
  return invoke<ProductionPrompt[]>('production_prompts')
}

export function productionSavePrompt(prompt: ProductionPrompt): Promise<ProductionPrompt> {
  return invoke<ProductionPrompt>('production_save_prompt', { prompt })
}

export function productionPromptVersions(promptId: string): Promise<PromptVersion[]> {
  return invoke<PromptVersion[]>('production_prompt_versions', { promptId })
}

export function productionPromptVersion(promptId: string, version: number): Promise<PromptVersion> {
  return invoke<PromptVersion>('production_prompt_version', { promptId, version })
}

export function productionRestorePromptVersion(promptId: string, version: number): Promise<ProductionPrompt> {
  return invoke<ProductionPrompt>('production_restore_prompt_version', { promptId, version })
}

export function productionDeletePrompt(id: string): Promise<void> {
  return invoke<void>('production_delete_prompt', { id })
}

export function productionBiliLoginStart(): Promise<BiliLoginStart> {
  return invoke<BiliLoginStart>('production_bili_login_start')
}

export function productionBiliLoginPoll(key: string): Promise<BiliLoginPoll> {
  return invoke<BiliLoginPoll>('production_bili_login_poll', { key })
}

export function productionBiliLogout(): Promise<void> {
  return invoke<void>('production_bili_logout')
}

export function productionBiliAccount(): Promise<BiliAccount | null> {
  return invoke<BiliAccount | null>('production_bili_account')
}

export function productionBiliFavorites(): Promise<BiliFolder[]> {
  return invoke<BiliFolder[]>('production_bili_favorites')
}

export function productionBiliFollowings(page = 1): Promise<BiliFollowingPage> {
  return invoke<BiliFollowingPage>('production_bili_followings', { page })
}

export function productionBiliFolderVideos(mediaId: number, page = 1): Promise<BiliVideoPage> {
  return invoke<BiliVideoPage>('production_bili_folder_videos', { mediaId, page })
}

export function productionBiliWatchLater(): Promise<BiliVideoRef[]> {
  return invoke<BiliVideoRef[]>('production_bili_watch_later')
}

export function productionBiliPreview(url: string): Promise<BiliVideoPreview> {
  return invoke<BiliVideoPreview>('production_bili_preview', { url })
}

export function productionUpLookup(query: string): Promise<BiliUpProfile> {
  return invoke<BiliUpProfile>('production_up_lookup', { query })
}

export function productionSubscriptions(): Promise<ProductionSubscription[]> {
  return invoke<ProductionSubscription[]>('production_subscriptions')
}

export function productionSubscriptionSave(input: SubscriptionInput): Promise<ProductionSubscription> {
  return invoke<ProductionSubscription>('production_subscription_save', { input })
}

export function productionSubscriptionDelete(id: string): Promise<void> {
  return invoke<void>('production_subscription_delete', { id })
}

export function productionSubscriptionSeen(id: string): Promise<SeenVideo[]> {
  return invoke<SeenVideo[]>('production_subscription_seen', { id })
}

export function productionSubscriptionCheck(id: string): Promise<SubscriptionCheckResult> {
  return invoke<SubscriptionCheckResult>('production_subscription_check', { id })
}

export function productionAutoSettings(): Promise<AutoSettings> {
  return invoke<AutoSettings>('production_auto_settings')
}

export function productionAutoHealth(): Promise<AutoHealth> {
  return invoke<AutoHealth>('production_auto_health')
}

export function productionSaveAutoSettings(input: SaveAutoSettings): Promise<AutoSettings> {
  return invoke<AutoSettings>('production_save_auto_settings', { input })
}

export function onSubscriptionsChanged(handler: () => void): Promise<UnlistenFn> {
  return listen('production-subscriptions-changed', () => handler())
}

export function productionNoteFacts(noteId: string, runId = ''): Promise<Fact[]> {
  return invoke<Fact[]>('production_note_facts', { noteId, runId })
}

export function productionFacts(status = '', query = '', limit = 100): Promise<Fact[]> {
  return invoke<Fact[]>('production_facts', { status, query, limit })
}

export function productionNoteCitations(noteId: string): Promise<NoteCitation[]> {
  return invoke<NoteCitation[]>('production_note_citations', { noteId })
}

export function productionAllNoteCitations(limit = 500): Promise<NoteCitation[]> {
  return invoke<NoteCitation[]>('production_all_note_citations', { limit })
}

export function productionCiteNote(input: {
  noteId: string
  title: string
  body: string
  maxCitations?: number
}): Promise<CiteNoteReport> {
  return invoke<CiteNoteReport>('production_cite_note', { input })
}

export function gitpaneRpc(method: string, params: Record<string, unknown> = {}): Promise<unknown> {
  return invoke('gitpane_rpc', { method, params })
}

export function gitpanePickFolder(): Promise<string | null> {
  return invoke<string | null>('gitpane_pick_folder')
}

export function weekpaneRpc(
  method: string,
  params: Record<string, unknown> = {},
  requestId?: string,
): Promise<unknown> {
  return invoke('weekpane_rpc', { method, params, requestId })
}

export function weekpaneCancel(requestId: string): Promise<boolean> {
  return invoke<boolean>('weekpane_cancel', { requestId })
}

export function groupferryRpc(method: string, params: Record<string, unknown> = {}): Promise<unknown> {
  return invoke('groupferry_rpc', { method, params })
}

export function watchRpc(method: string, params: Record<string, unknown> = {}): Promise<unknown> {
  return invoke('watch_rpc', { method, params })
}

export interface WeekpaneProgress {
  requestId: string
  stage: string
  percent: number
  message: string
}

export function onWeekpaneProgress(handler: (progress: WeekpaneProgress) => void): Promise<UnlistenFn> {
  return listen<WeekpaneProgress>('weekpane-progress', (event) => handler(event.payload))
}

export function weekpanePickRepo(): Promise<string | null> {
  return invoke<string | null>('weekpane_pick_repo')
}

export function weekpanePickRepos(): Promise<string[]> {
  return invoke<string[]>('weekpane_pick_repos')
}

export function weekpanePickScheduleFiles(): Promise<string[]> {
  return invoke<string[]>('weekpane_pick_schedule_files')
}

export function packrunnerRpc(
  method: string,
  params: Record<string, unknown> = {},
  requestId?: string,
): Promise<unknown> {
  return invoke('packrunner_rpc', { method, params, requestId })
}

export function packrunnerCancel(requestId: string): Promise<boolean> {
  return invoke<boolean>('packrunner_cancel', { requestId })
}

export function vibefatherRpc<T = unknown>(
  method: string,
  params: Record<string, unknown> = {},
): Promise<T> {
  return invoke<T>('vibefather_rpc', { method, params })
}

export async function vibefatherPickFolder(): Promise<string | null> {
  const selected = await open({
    directory: true,
    multiple: false,
    title: '选择 VibeFather 项目目录',
  })
  return typeof selected === 'string' ? selected : null
}

export interface PackrunnerProgress {
  requestId: string
  stage: string
  percent: number
  message: string
}

export function onPackrunnerProgress(
  handler: (progress: PackrunnerProgress) => void,
): Promise<UnlistenFn> {
  return listen<PackrunnerProgress>('packrunner-progress', (event) => handler(event.payload))
}

export function deployRpc(
  method: string,
  params: Record<string, unknown> = {},
  requestId?: string,
): Promise<unknown> {
  return invoke('deploy_rpc', { method, params, requestId })
}

export function deployCancel(requestId: string): Promise<boolean> {
  return invoke<boolean>('deploy_cancel', { requestId })
}

export interface DeployProgress {
  requestId: string
  stage: string
  percent: number
  message: string
}

export function onDeployProgress(handler: (progress: DeployProgress) => void): Promise<UnlistenFn> {
  return listen<DeployProgress>('deploy-progress', (event) => handler(event.payload))
}

export function productionNoteCitationDelete(id: string): Promise<void> {
  return invoke<void>('production_note_citation_delete', { id })
}

export function productionNoteCitationSetOriginal(id: string, text: string, url = ''): Promise<NoteCitation> {
  return invoke<NoteCitation>('production_note_citation_set_original', { id, text, url })
}

export function productionCiteFillOriginal(id: string): Promise<FillOriginalReport> {
  return invoke<FillOriginalReport>('production_cite_fill_original', { id })
}

export function productionNoteCitationAdd(input: {
  noteId: string
  noteQuote: string
  workTitle: string
  url?: string
  originalText?: string
  status?: string
}): Promise<NoteCitation> {
  return invoke<NoteCitation>('production_note_citation_add', { input })
}

export function productionTraceNote(input: TraceNoteInput): Promise<ProductionJob> {
  return invoke<ProductionJob>('production_trace_note', { input })
}

export function productionVerifyFact(id: string): Promise<Fact> {
  return invoke<Fact>('production_verify_fact', { id })
}

export function productionMergeFact(targetId: string, sourceId: string): Promise<Fact> {
  return invoke<Fact>('production_merge_fact', { targetId, sourceId })
}

export function productionFactSplit(id: string, children: string[]): Promise<FactSplit> {
  return invoke<FactSplit>('production_fact_split', { id, children })
}

export function productionFactSplitInfo(id: string): Promise<FactSplit | null> {
  return invoke<FactSplit | null>('production_fact_split_info', { id })
}

export function productionFactSplitUndo(splitId: string): Promise<FactSplit> {
  return invoke<FactSplit>('production_fact_split_undo', { splitId })
}

export function productionHistorySearch(query: string): Promise<SourceSearchResult> {
  return invoke<SourceSearchResult>('production_history_search', { query })
}

export function productionSources(query = '', sourceType = '', limit = 100): Promise<Source[]> {
  return invoke<Source[]>('production_sources', { query, sourceType, limit })
}

export function productionSource(
  id: string,
  query = '',
  limit = 50,
  offset = 0,
): Promise<SourcePage> {
  return invoke<SourcePage>('production_source', { id, query, limit, offset })
}

export function productionSourceReader(
  id: string,
  query = '',
  page = 1,
  pageSize = 200,
): Promise<SourceReaderPage> {
  return invoke<SourceReaderPage>('production_source_reader', { id, query, page, pageSize })
}

export function productionSourceChapters(id: string): Promise<SourceChapter[]> {
  return invoke<SourceChapter[]>('production_source_chapters', { id })
}

export function productionSourceSave(input: SourceInput): Promise<Source> {
  return invoke<Source>('production_source_save', { input })
}

export function productionLocalCorpusImport(input: {
  workTitle: string
  sectionTitle?: string
  author?: string
  era?: string
  text: string
}): Promise<LocalCorpusReport> {
  return invoke<LocalCorpusReport>('production_local_corpus_import', { input })
}

export function productionSourcePassageSave(input: PassageInput): Promise<SourcePassage> {
  return invoke<SourcePassage>('production_source_passage_save', { input })
}

export function productionSourcePassageDelete(id: string): Promise<void> {
  return invoke<void>('production_source_passage_delete', { id })
}

export function productionSourceDelete(id: string): Promise<void> {
  return invoke<void>('production_source_delete', { id })
}

export function productionFactCitations(factId: string): Promise<FactCitation[]> {
  return invoke<FactCitation[]>('production_fact_citations', { factId })
}

export function productionCitationSave(input: CitationInput): Promise<FactCitation> {
  return invoke<FactCitation>('production_citation_save', { input })
}

export function productionCitationDelete(id: string): Promise<void> {
  return invoke<void>('production_citation_delete', { id })
}

export function productionEvents(query = '', limit = 100): Promise<HistoryEvent[]> {
  return invoke<HistoryEvent[]>('production_events', { query, limit })
}

export function productionEvent(id: string): Promise<EventDetail> {
  return invoke<EventDetail>('production_event', { id })
}

export function productionEventSave(input: EventInput): Promise<HistoryEvent> {
  return invoke<HistoryEvent>('production_event_save', { input })
}

export function productionFactEventSet(factId: string, eventId: string): Promise<void> {
  return invoke<void>('production_fact_event_set', { factId, eventId })
}

export function productionFactHistorySet(factId: string, historicalStatus: string, claimKind = ''): Promise<void> {
  return invoke<void>('production_fact_history_set', { factId, historicalStatus, claimKind })
}

export function productionFact(id: string): Promise<Fact> {
  return invoke<Fact>('production_fact', { id })
}

export function productionFactDomainSet(factId: string, domain: string): Promise<Fact> {
  return invoke<Fact>('production_fact_domain_set', { factId, domain })
}

export function productionFactHistoryIngest(id: string, force = false): Promise<HistoryIngestReport> {
  return invoke<HistoryIngestReport>('production_fact_history_ingest', { id, force })
}

export function productionFactHistoryCandidates(factId: string): Promise<HistoryCandidate[]> {
  return invoke<HistoryCandidate[]>('production_fact_history_candidates', { factId })
}

export function productionHistoryCandidatesAll(status = 'candidate', limit = 500): Promise<HistoryCandidate[]> {
  return invoke<HistoryCandidate[]>('production_history_candidates_all', { status, limit })
}

export function productionFactHistoryCandidateImport(candidateId: string, text: string): Promise<HistoryCandidate> {
  return invoke<HistoryCandidate>('production_fact_history_candidate_import', { candidateId, text })
}

export function productionFactChecks(id: string, limit = 30): Promise<FactCheck[]> {
  return invoke<FactCheck[]>('production_fact_checks', { id, limit })
}

export function productionFactMerges(limit = 20): Promise<FactMerge[]> {
  return invoke<FactMerge[]>('production_fact_merges', { limit })
}

export function productionUndoFactMerge(id: string): Promise<Fact> {
  return invoke<Fact>('production_undo_fact_merge', { id })
}

export function productionFactConflictResolutions(): Promise<FactConflictResolution[]> {
  return invoke<FactConflictResolution[]>('production_fact_conflict_resolutions')
}

export function productionFactConflictResolve(input: ConflictResolutionInput): Promise<FactConflictResolution> {
  return invoke<FactConflictResolution>('production_fact_conflict_resolve', { input })
}

export function productionFactReviews(): Promise<FactReview[]> {
  return invoke<FactReview[]>('production_fact_reviews')
}

export function productionFactReviewSet(factId: string, status: string, note = ''): Promise<FactReview | null> {
  return invoke<FactReview | null>('production_fact_review_set', { factId, status, note })
}

export function productionDataUsage(): Promise<ProductionDataUsage> {
  return invoke<ProductionDataUsage>('production_data_usage')
}

export function productionClearTemp(): Promise<ProductionClearTempResult> {
  return invoke<ProductionClearTempResult>('production_clear_temp')
}

export function productionClearFinished(): Promise<number> {
  return invoke<number>('production_clear_finished')
}

export function productionClearResumable(): Promise<number> {
  return invoke<number>('production_clear_resumable')
}

export function onProductionUpdate(handler: (job: ProductionJob) => void): Promise<UnlistenFn> {
  return listen<ProductionJob>('production-update', (event) => handler(event.payload))
}

export async function chooseMediaFile(): Promise<string | null> {
  const selected = await open({
    multiple: false,
    title: '选择本地音视频',
    filters: [
      { name: '音视频', extensions: ['mp4', 'm4a', 'mkv', 'flv', 'mov', 'wav', 'mp3', 'aac', 'webm', 'm4v'] },
    ],
  })
  return typeof selected === 'string' ? selected : null
}

export function openExternalUrl(url: string): Promise<void> {
  return invoke<void>('open_external_url', { url })
}

export interface BrowserBounds {
  x: number
  y: number
  width: number
  height: number
}

export function browserOpen(
  url: string,
  bounds: BrowserBounds,
  visible = true,
  label?: string,
): Promise<number> {
  return invoke<number>('browser_open', { url, bounds, visible, label })
}

export function browserSetBounds(bounds: BrowserBounds, label?: string): Promise<void> {
  return invoke<void>('browser_set_bounds', { bounds, label })
}

export function browserSetVisible(visible: boolean, label?: string): Promise<void> {
  return invoke<void>('browser_set_visible', { visible, label })
}

export function browserSyncCommon(active: string | null): Promise<void> {
  return invoke<void>('browser_sync_common', { active })
}

export function browserNavigate(url: string, label?: string): Promise<void> {
  return invoke<void>('browser_navigate', { url, label })
}

export function browserReload(label?: string): Promise<void> {
  return invoke<void>('browser_reload', { label })
}

export function browserGo(delta: number, label?: string): Promise<void> {
  return invoke<void>('browser_go', { delta, label })
}

export function browserUrl(label?: string): Promise<string | null> {
  return invoke<string | null>('browser_url', { label })
}

export function browserClose(label?: string): Promise<void> {
  return invoke<void>('browser_close', { label })
}

export function productionBiliHistory(): Promise<BiliVideoRef[]> {
  return invoke<BiliVideoRef[]>('production_bili_history')
}

export function productionProviders(): Promise<ProviderPreset[]> {
  return invoke<ProviderPreset[]>('production_providers')
}

export function productionModels(provider: string, baseUrl = '', apiKey = ''): Promise<ModelList> {
  return invoke<ModelList>('production_models', { provider, baseUrl, apiKey })
}

export function productionPrice(provider: string, model: string): Promise<PriceQuote | null> {
  return invoke<PriceQuote | null>('production_price', { provider, model })
}

export function productionModelPrices(): Promise<ModelPrice[]> {
  return invoke<ModelPrice[]>('production_model_prices')
}

export function productionSetModelPrice(provider: string, model: string, inputCny: number, outputCny: number): Promise<ModelPrice> {
  return invoke<ModelPrice>('production_set_model_price', { provider, model, inputCny, outputCny })
}

export function productionDeleteModelPrice(provider: string, model: string): Promise<void> {
  return invoke<void>('production_delete_model_price', { provider, model })
}

export function productionBalance(provider: string, baseUrl = '', apiKey = ''): Promise<BalanceResult> {
  return invoke<BalanceResult>('production_balance', { provider, baseUrl, apiKey })
}

export function productionUsageSummary(): Promise<UsageSummary> {
  return invoke<UsageSummary>('production_usage_summary')
}

export function productionAsrUsage(days = 7): Promise<AsrUsageSummary> {
  return invoke<AsrUsageSummary>('production_asr_usage', { days })
}

export interface SyncState {
  configured: boolean
  vaultId: string
  deviceId: string
  cursor: number
  serverUrl: string
  hasToken: boolean
  autoEnabled: boolean
  autoMinutes: number
  lastSyncAt: number
  lastError: string
  knownEntities: number
  conflictRecords: number
  running: boolean
}

export interface SyncReport {
  pushed: number
  pulled: number
  applied: number
  skipped: number
  conflicts: number
  blobsUploaded: number
  blobsDownloaded: number
}

export interface ServerProbe {
  url: string
  ok: boolean
  status: number
  latencyMs: number
  error: string
  kind: 'loopback' | 'tailscale' | 'private' | 'public' | 'invalid'
  loopback: boolean
  legacy: boolean
}

export interface SyncHealth {
  configured: boolean
  vaultId: string
  current: ServerProbe
  candidates: ServerProbe[]
  recommendedUrl: string
  lastSyncAt: number
  lastError: string
  hint: string
}

export interface PairingSession {
  code: string
  expiresAt: number
  serverUrl: string
  payload: string
}

export interface PairingDevice {
  id: string
  name: string
  createdAt: number
  lastSeenAt: number
}

export function syncStatus(): Promise<SyncState> {
  return invoke<SyncState>('sync_status')
}

export function syncHealth(): Promise<SyncHealth> {
  return invoke<SyncHealth>('sync_health')
}

export function syncConfigure(serverUrl: string, token: string, vaultId: string): Promise<void> {
  return invoke<void>('sync_configure', { serverUrl, token, vaultId })
}

export function syncSetAuto(enabled: boolean, minutes: number): Promise<void> {
  return invoke<void>('sync_set_auto', { enabled, minutes })
}

export function syncNow(): Promise<SyncReport> {
  return invoke<SyncReport>('sync_now')
}

export function syncCreatePairing(ttlSeconds = 300): Promise<PairingSession> {
  return invoke<PairingSession>('sync_create_pairing', { ttlSeconds })
}

export function syncListDevices(): Promise<PairingDevice[]> {
  return invoke<PairingDevice[]>('sync_list_devices')
}

export function syncRevokeDevice(deviceId: string): Promise<void> {
  return invoke<void>('sync_revoke_device', { deviceId })
}

export function markNoteSeen(noteId: string): Promise<void> {
  return invoke<void>('mark_note_seen', { noteId })
}

export interface WhiteboardBoard {
  id: string
  name: string
  createdAt: number
  updatedAt: number
}

export interface WhiteboardItem {
  id: string
  boardId: string
  kind: 'sticky' | 'link' | 'image' | 'todo' | 'agent'
  x: number
  y: number
  w: number
  h: number
  z: number
  text: string
  title: string
  url: string
  assetPath: string
  color: string
  checked: boolean
  noteId: string
  jobId: string
  dataJson: string
  createdAt: number
  updatedAt: number
}

export interface WhiteboardItemInput {
  id?: string
  boardId?: string
  kind: WhiteboardItem['kind']
  x?: number
  y?: number
  w?: number
  h?: number
  z?: number
  text?: string
  title?: string
  url?: string
  assetPath?: string
  color?: string
  checked?: boolean
  noteId?: string
  jobId?: string
  dataJson?: string
}

export interface ImportedImage {
  path: string
  dataUrl: string
  size: number
  mime: string
}

export interface WhiteboardLinkPreview {
  url: string
  title: string
  domain: string
  description: string
}

export interface WhiteboardResearchStart {
  item: WhiteboardItem
  jobId: string
}

export function openWhiteboard(): Promise<void> {
  return invoke<void>('open_whiteboard')
}

export function whiteboardBoard(): Promise<WhiteboardBoard> {
  return invoke<WhiteboardBoard>('whiteboard_board')
}

export function whiteboardBoards(): Promise<WhiteboardBoard[]> {
  return invoke<WhiteboardBoard[]>('whiteboard_boards')
}

export function whiteboardCreateBoard(name: string): Promise<WhiteboardBoard> {
  return invoke<WhiteboardBoard>('whiteboard_board_create', { name })
}

export function whiteboardRenameBoard(
  id: string,
  name: string,
): Promise<WhiteboardBoard> {
  return invoke<WhiteboardBoard>('whiteboard_board_rename', { id, name })
}

export function whiteboardDeleteBoard(id: string): Promise<boolean> {
  return invoke<boolean>('whiteboard_board_delete', { id })
}

export function whiteboardItems(boardId: string): Promise<WhiteboardItem[]> {
  return invoke<WhiteboardItem[]>('whiteboard_items', { boardId })
}

export function whiteboardSaveItem(input: WhiteboardItemInput): Promise<WhiteboardItem> {
  return invoke<WhiteboardItem>('whiteboard_item_save', { input })
}

export function whiteboardDeleteItem(id: string): Promise<boolean> {
  return invoke<boolean>('whiteboard_item_delete', { id })
}

export function whiteboardImportImage(path: string): Promise<ImportedImage> {
  return invoke<ImportedImage>('whiteboard_import_image', { path })
}

export function whiteboardSaveImage(data: string, ext: string): Promise<ImportedImage> {
  return invoke<ImportedImage>('whiteboard_save_image', { data, ext })
}

export function whiteboardAssetData(path: string): Promise<string> {
  return invoke<string>('whiteboard_asset_data', { path })
}

export function whiteboardLinkPreview(url: string): Promise<WhiteboardLinkPreview> {
  return invoke<WhiteboardLinkPreview>('whiteboard_link_preview', { url })
}

export function whiteboardResearch(
  boardId: string,
  itemIds: string[],
  prompt: string,
): Promise<WhiteboardResearchStart> {
  return invoke<WhiteboardResearchStart>('whiteboard_research', { boardId, itemIds, prompt })
}

export function whiteboardOpenNote(noteId: string): Promise<void> {
  return invoke<void>('whiteboard_open_note', { noteId })
}

export function onOpenNote(handler: (noteId: string) => void): Promise<UnlistenFn> {
  return listen<string>('open-note', (event) => handler(event.payload))
}

export interface InvestigationProgress {
  requestId: string
  step: 'vision' | 'reverse' | 'search' | 'synthesis' | string
  status: 'running' | 'done' | 'failed' | 'empty' | 'skipped' | string
  detail: string
  count: number
  ms: number
}

export interface SourceCandidate {
  title: string
  url: string
  site: string
  confidence: 'high' | 'medium' | 'low' | string
  kind: 'reverse' | 'anime' | 'search' | string
  evidence: string
  thumbnail: string
}

export interface SimilarImage {
  title: string
  url: string
  site: string
  imageUrl: string
  thumbnail: string
  provider: string
}

export interface ProviderStatus {
  id: string
  label: string
  status: string
  count: number
  ms: number
  error: string
}

export interface ImageUsage {
  promptTokens: number
  completionTokens: number
  searchCalls: number
  searchCostCny: number
  totalMs: number
}

export interface ImageInvestigation {
  description: string
  visibleText: string[]
  entities: string[]
  kind: string
  verdict: 'found' | 'likely' | 'not_found' | string
  summary: string
  sources: SourceCandidate[]
  similar: SimilarImage[]
  queries: string[]
  providers: ProviderStatus[]
  usage: ImageUsage
}

export function whiteboardImageInvestigate(
  id: string,
  mode: 'source' | 'similar',
  requestId: string,
): Promise<ImageInvestigation> {
  return invoke<ImageInvestigation>('whiteboard_image_investigate', { id, mode, requestId })
}

export function onImageInvestigationProgress(
  handler: (progress: InvestigationProgress) => void,
): Promise<UnlistenFn> {
  return listen<InvestigationProgress>('image-investigation-progress', (event) => handler(event.payload))
}

export function pluginsList(): Promise<PluginInfo[]> {
  return invoke<PluginInfo[]>('plugins_list')
}

export function pluginSetEnabled(
  id: string,
  enabled: boolean,
  permissions: string[],
): Promise<PluginInfo> {
  return invoke<PluginInfo>('plugins_set_enabled', { id, enabled, permissions })
}

export function pluginSaveSettings(
  id: string,
  settings: Record<string, unknown>,
): Promise<PluginInfo> {
  return invoke<PluginInfo>('plugins_save_settings', { id, settings })
}

export function pluginSource(id: string): Promise<string> {
  return invoke<string>('plugins_source', { id })
}

export function pluginStorageGet(id: string, key: string): Promise<string | null> {
  return invoke<string | null>('plugin_storage_get', { id, key })
}

export function pluginStorageSet(id: string, key: string, value: string): Promise<void> {
  return invoke<void>('plugin_storage_set', { id, key, value })
}

export function pluginFavicon(id: string, url: string): Promise<string> {
  return invoke<string>('plugin_favicon', { id, url })
}

export function pluginOpenDir(): Promise<string> {
  return invoke<string>('plugins_open_dir')
}

export function pluginInstallExamples(): Promise<PluginInfo[]> {
  return invoke<PluginInfo[]>('plugins_install_examples')
}

export function pluginInstallZip(
  path: string,
  allowDowngrade = false,
): Promise<PluginInstallResult> {
  return invoke<PluginInstallResult>('plugins_install_zip', { path, allowDowngrade })
}

export function pluginCheckUpdates(): Promise<PluginUpdateStatus[]> {
  return invoke<PluginUpdateStatus[]>('plugins_check_updates')
}

export function pluginInstallRegistryUpdate(id: string): Promise<PluginInstallResult> {
  return invoke<PluginInstallResult>('plugins_install_registry_update', { id })
}

export function pluginCatalog(): Promise<PluginCatalog> {
  return invoke<PluginCatalog>('plugins_catalog')
}

export function pluginInstallCatalog(id: string): Promise<PluginInstallResult> {
  return invoke<PluginInstallResult>('plugins_install_catalog', { id })
}

export function pluginRollback(id: string): Promise<PluginInfo> {
  return invoke<PluginInfo>('plugins_rollback', { id })
}

export async function pickPluginZip(): Promise<string | null> {
  const selected = await open({
    multiple: false,
    title: '选择插件 ZIP',
    filters: [{ name: '插件包', extensions: ['zip'] }],
  })
  return typeof selected === 'string' ? selected : null
}

export function pluginUninstall(id: string, removeStorage = false): Promise<void> {
  return invoke<void>('plugins_uninstall', { id, removeStorage })
}

export function pluginSiteUrl(id: string, local: string): Promise<string | null> {
  return invoke<string | null>('plugins_site_url', { id, local })
}

export function pluginAuditRecord(
  input: Omit<import('../types').PluginAuditEvent, 'timestamp'>,
): Promise<void> {
  return invoke<void>('plugin_audit_record', { input })
}

export function pluginAuditRecent(
  pluginId: string,
  limit = 50,
): Promise<import('../types').PluginAuditEvent[]> {
  return invoke('plugin_audit_recent', { pluginId, limit })
}

export function pluginAuditClear(pluginId: string): Promise<void> {
  return invoke<void>('plugin_audit_clear', { pluginId })
}

export function resourceSnapshot(force = false): Promise<import('../types').ResourceSnapshot> {
  return invoke('resource_snapshot', { force })
}

export function pluginMetricsRecord(
  input: import('../types').PluginMetricInput,
): Promise<void> {
  return invoke('plugin_metrics_record', { input })
}

export function pluginMetricsSummary(
  since?: number,
  limit?: number,
): Promise<import('../types').PluginMetricSummary[]> {
  return invoke('plugin_metrics_summary', { since, limit })
}

export function pluginMetricsRecent(limit = 80): Promise<import('../types').PluginMetricRecord[]> {
  return invoke('plugin_metrics_recent', { limit })
}

export function pluginMetricsClear(): Promise<void> {
  return invoke('plugin_metrics_clear')
}

export function pluginPanelMetricsRecord(
  input: import('../types').PluginPanelMetricInput,
): Promise<void> {
  return invoke('plugin_panel_metrics_record', { input })
}

export function pluginPanelMetricsSummary(
  since?: number,
  limit?: number,
): Promise<import('../types').PluginPanelMetricSummary[]> {
  return invoke('plugin_panel_metrics_summary', { since, limit })
}

export function pluginPanelMetricsRecent(
  limit = 40,
): Promise<import('../types').PluginPanelMetricRecord[]> {
  return invoke('plugin_panel_metrics_recent', { limit })
}

export function mcpConfigRead(): Promise<McpConfigView> {
  return invoke<McpConfigView>('mcp_config_read')
}

export function mcpConfigSave(text: string): Promise<McpConfigView> {
  return invoke<McpConfigView>('mcp_config_save', { text })
}

export function mcpConfigTest(text: string): Promise<McpTestResult[]> {
  return invoke<McpTestResult[]>('mcp_config_test', { text })
}

export function mapContext(noteId: string, cachedOnly = false): Promise<MapContext> {
  return invoke<MapContext>('map_context', { noteId, cachedOnly })
}

export function mapContextSave(noteId: string, context: MapContextInput): Promise<MapContext> {
  return invoke<MapContext>('map_context_save', { noteId, context })
}

export function chatThreads(limit = 30): Promise<import('../types').ChatThread[]> {
  return invoke('chat_threads', { limit })
}

export function chatThreadGet(id: string): Promise<import('../types').ChatThreadDetail | null> {
  return invoke('chat_thread_get', { id })
}

export function chatThreadNew(noteId: string, scope: string): Promise<import('../types').ChatThread> {
  return invoke('chat_thread_new', { noteId, scope })
}

export function chatThreadDelete(id: string): Promise<void> {
  return invoke('chat_thread_delete', { id })
}

export function chatAsk(input: {
  requestId: string
  threadId: string
  question: string
  scope: string
  noteId: string
}): Promise<import('../types').ChatAskResult> {
  return invoke('chat_ask', input)
}

export function chatCancel(requestId: string): Promise<void> {
  return invoke('chat_cancel', { requestId })
}
