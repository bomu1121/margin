//! Grounded chat over the local note library.
//!
//! This is deliberately not a generic chat endpoint. A question is first
//! planned into several retrieval queries, then the note library is searched
//! at block level. The model receives an evidence pack with stable `[S#]`
//! citations; tools can search/read more notes, but every answer is checked
//! against the citations that were actually retrieved. If the library has
//! nothing relevant we abstain instead of letting the model improvise.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::Path;
use std::sync::{Arc, Mutex};
use std::time::{SystemTime, UNIX_EPOCH};

use rusqlite::{Connection, OptionalExtension, params};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use tauri::{AppHandle, Emitter};
use tokio_util::sync::CancellationToken;

use crate::db::{NoteMeta, Store};
use crate::production::ProductionService;
use crate::production::clients::{self, AiConfig, ChatMessage, ToolCall, ToolSpec};
use crate::rag_api::{self, RetrievalApiConfig};

const MAX_QUERIES: usize = 4;
const MAX_EVIDENCE: usize = 8;
const MAX_ROUNDS: usize = 5;
const MAX_PROMPT_TOKENS: u64 = 120_000;
const MAX_CANDIDATES: usize = 30;
const DENSE_CANDIDATES: usize = 50;
const EMBED_BATCH: usize = 64;
/// bge-m3 cosine gate for a dense-only query (BM25 found nothing). Calibrated
/// on the 40-positive + 4-negative retrieval set: positive min 0.4871,
/// negative max 0.4667. Model-specific; re-calibrate after changing embedding
/// models. BM25-supported queries are not gated by this value.
const DENSE_MIN_SCORE: f32 = 0.48;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ChatThread {
    pub id: String,
    pub title: String,
    pub note_id: String,
    #[serde(default)]
    pub note_title: String,
    pub scope: String,
    pub created_at: i64,
    pub updated_at: i64,
    pub message_count: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ChatCitation {
    pub id: String,
    pub note_id: String,
    pub note_title: String,
    pub date: String,
    pub section: String,
    pub quote: String,
    pub kind: String,
    #[serde(default)]
    pub tags: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct ChatStep {
    pub stage: String,
    pub label: String,
    #[serde(default)]
    pub detail: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct ChatUsage {
    pub prompt_tokens: u64,
    pub completion_tokens: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ChatMessageRecord {
    pub id: String,
    pub thread_id: String,
    pub role: String,
    pub content: String,
    #[serde(default)]
    pub citations: Vec<ChatCitation>,
    #[serde(default)]
    pub trace: Vec<ChatStep>,
    pub created_at: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ChatThreadDetail {
    pub thread: ChatThread,
    pub messages: Vec<ChatMessageRecord>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ChatAskResult {
    pub thread: ChatThread,
    pub answer: String,
    pub citations: Vec<ChatCitation>,
    pub trace: Vec<ChatStep>,
    pub usage: ChatUsage,
    pub grounded: bool,
    #[serde(default)]
    pub warning: String,
}

#[derive(Debug, Clone, Default)]
struct ChatPlan {
    queries: Vec<String>,
    tags: Vec<String>,
    people: Vec<String>,
    events: Vec<String>,
    intent: String,
}

#[derive(Debug, Clone)]
struct Chunk {
    note_id: String,
    title: String,
    date: String,
    tags: Vec<String>,
    people: Vec<String>,
    events: Vec<String>,
    section: String,
    text: String,
    search_text: String,
    embed_text: String,
    hash: String,
    terms: HashMap<String, usize>,
    len: usize,
}

struct Corpus {
    chunks: Vec<Chunk>,
    df: HashMap<String, usize>,
    avg_len: f64,
    note_scope: bool,
}

pub struct ResearchChatService {
    conn: Mutex<Connection>,
    store: Arc<Store>,
    production: Arc<ProductionService>,
    app: AppHandle,
    tokens: Mutex<HashMap<String, CancellationToken>>,
}

impl ResearchChatService {
    pub fn open(
        db_path: &Path,
        store: Arc<Store>,
        production: Arc<ProductionService>,
        app: AppHandle,
    ) -> Result<Self, String> {
        let conn = Connection::open(db_path).map_err(|error| error.to_string())?;
        conn.execute_batch(
            "
            PRAGMA journal_mode = WAL;
            PRAGMA synchronous = NORMAL;
            PRAGMA busy_timeout = 30000;
            CREATE TABLE IF NOT EXISTS chat_threads (
              id TEXT PRIMARY KEY,
              title TEXT NOT NULL DEFAULT '',
              note_id TEXT NOT NULL DEFAULT '',
              scope TEXT NOT NULL DEFAULT 'library',
              created_at INTEGER NOT NULL,
              updated_at INTEGER NOT NULL
            );
            CREATE TABLE IF NOT EXISTS chat_messages (
              id TEXT PRIMARY KEY,
              thread_id TEXT NOT NULL,
              role TEXT NOT NULL,
              content TEXT NOT NULL,
              citations TEXT NOT NULL DEFAULT '[]',
              trace TEXT NOT NULL DEFAULT '[]',
              created_at INTEGER NOT NULL
            );
            CREATE INDEX IF NOT EXISTS idx_chat_messages_thread
              ON chat_messages(thread_id, created_at);
            CREATE TABLE IF NOT EXISTS chat_chunk_embeddings (
              model TEXT NOT NULL,
              hash TEXT NOT NULL,
              note_id TEXT NOT NULL,
              dim INTEGER NOT NULL,
              vector BLOB NOT NULL,
              updated_at INTEGER NOT NULL,
              PRIMARY KEY (model, hash)
            );
            CREATE INDEX IF NOT EXISTS idx_chat_chunk_embeddings_note
              ON chat_chunk_embeddings(note_id);
            ",
        )
        .map_err(|error| error.to_string())?;
        Ok(Self {
            conn: Mutex::new(conn),
            store,
            production,
            app,
            tokens: Mutex::new(HashMap::new()),
        })
    }

    pub fn list_threads(&self, limit: usize) -> Result<Vec<ChatThread>, String> {
        let limit = limit.clamp(1, 100) as i64;
        let conn = self.conn.lock().map_err(|_| "对话库锁失败".to_string())?;
        let mut stmt = conn
            .prepare(
                "SELECT t.id, t.title, t.note_id, t.scope, t.created_at, t.updated_at,
                        (SELECT COUNT(*) FROM chat_messages m WHERE m.thread_id = t.id)
                 FROM chat_threads t
                 ORDER BY t.updated_at DESC
                 LIMIT ?1",
            )
            .map_err(|error| error.to_string())?;
        let rows = stmt
            .query_map(params![limit], |row| {
                Ok(ChatThread {
                    id: row.get(0)?,
                    title: row.get(1)?,
                    note_id: row.get(2)?,
                    note_title: String::new(),
                    scope: row.get(3)?,
                    created_at: row.get(4)?,
                    updated_at: row.get(5)?,
                    message_count: row.get(6)?,
                })
            })
            .map_err(|error| error.to_string())?;
        let mut threads = rows
            .collect::<Result<Vec<_>, _>>()
            .map_err(|error| error.to_string())?;
        for thread in &mut threads {
            thread.note_title = self.note_title(&thread.note_id);
        }
        Ok(threads)
    }

    pub fn create_thread(&self, note_id: &str, scope: &str) -> Result<ChatThread, String> {
        let scope = normalize_scope(scope, note_id);
        let now = now_ms();
        let id = format!("th_{}", uuid::Uuid::new_v4().simple());
        let conn = self.conn.lock().map_err(|_| "对话库锁失败".to_string())?;
        conn.execute(
            "INSERT INTO chat_threads (id, title, note_id, scope, created_at, updated_at)
             VALUES (?1, '新对话', ?2, ?3, ?4, ?4)",
            params![id, note_id, scope, now],
        )
        .map_err(|error| error.to_string())?;
        drop(conn);
        self.thread(&id)?.ok_or_else(|| "新建对话失败".to_string())
    }

    pub fn delete_thread(&self, id: &str) -> Result<(), String> {
        let mut conn = self.conn.lock().map_err(|_| "对话库锁失败".to_string())?;
        let tx = conn.transaction().map_err(|error| error.to_string())?;
        tx.execute(
            "DELETE FROM chat_messages WHERE thread_id = ?1",
            params![id],
        )
        .map_err(|error| error.to_string())?;
        tx.execute("DELETE FROM chat_threads WHERE id = ?1", params![id])
            .map_err(|error| error.to_string())?;
        tx.commit().map_err(|error| error.to_string())?;
        Ok(())
    }

    pub fn get_thread(&self, id: &str) -> Result<Option<ChatThreadDetail>, String> {
        let Some(thread) = self.thread(id)? else {
            return Ok(None);
        };
        let conn = self.conn.lock().map_err(|_| "对话库锁失败".to_string())?;
        let mut stmt = conn
            .prepare(
                "SELECT id, thread_id, role, content, citations, trace, created_at
                 FROM chat_messages WHERE thread_id = ?1 ORDER BY created_at ASC",
            )
            .map_err(|error| error.to_string())?;
        let rows = stmt
            .query_map(params![id], |row| {
                let citations: String = row.get(4)?;
                let trace: String = row.get(5)?;
                Ok(ChatMessageRecord {
                    id: row.get(0)?,
                    thread_id: row.get(1)?,
                    role: row.get(2)?,
                    content: row.get(3)?,
                    citations: serde_json::from_str(&citations).unwrap_or_default(),
                    trace: serde_json::from_str(&trace).unwrap_or_default(),
                    created_at: row.get(6)?,
                })
            })
            .map_err(|error| error.to_string())?;
        let messages = rows
            .collect::<Result<Vec<_>, _>>()
            .map_err(|error| error.to_string())?;
        Ok(Some(ChatThreadDetail { thread, messages }))
    }

    pub fn cancel(&self, request_id: &str) {
        if let Ok(tokens) = self.tokens.lock() {
            if let Some(token) = tokens.get(request_id) {
                token.cancel();
            }
        }
    }

    fn retrieval_api(&self) -> Result<Option<RetrievalApiConfig>, String> {
        let settings = self.production.settings();
        if !settings.rag_enabled {
            return Ok(None);
        }
        let mut missing = Vec::new();
        if settings.rag_base_url.trim().is_empty() {
            missing.push("Base URL");
        }
        if self.production.rag_api_key().trim().is_empty() {
            missing.push("API Key");
        }
        if settings.rag_embedding_model.trim().is_empty() {
            missing.push("Embedding 模型");
        }
        if settings.rag_rerank_model.trim().is_empty() {
            missing.push("Rerank 模型");
        }
        if !missing.is_empty() {
            return Err(format!(
                "RAG 混合检索未配置完整：缺少{}。请到「设置 → 模型与检索 → RAG 检索」补全；\
                 本次回答已停止，没有降级到 BM25。",
                missing.join("、")
            ));
        }
        Ok(Some(RetrievalApiConfig {
            base_url: settings.rag_base_url,
            api_key: self.production.rag_api_key(),
            embedding_model: settings.rag_embedding_model,
            rerank_model: settings.rag_rerank_model,
        }))
    }

    fn load_cached_embeddings(&self, model: &str) -> Result<HashMap<String, Vec<f32>>, String> {
        let conn = self.conn.lock().map_err(|_| "对话库锁失败".to_string())?;
        let mut stmt = conn
            .prepare("SELECT hash, vector FROM chat_chunk_embeddings WHERE model = ?1")
            .map_err(|error| error.to_string())?;
        let rows = stmt
            .query_map(params![model], |row| {
                Ok((row.get::<_, String>(0)?, row.get::<_, Vec<u8>>(1)?))
            })
            .map_err(|error| error.to_string())?;
        let mut out = HashMap::new();
        for row in rows {
            let (hash, bytes) = row.map_err(|error| error.to_string())?;
            if !bytes.is_empty() && bytes.len() % 4 == 0 {
                out.insert(hash, bytes_to_f32(&bytes));
            }
        }
        Ok(out)
    }

    fn save_embeddings(
        &self,
        model: &str,
        rows: &[(String, String, Vec<f32>)],
    ) -> Result<(), String> {
        if rows.is_empty() {
            return Ok(());
        }
        let mut conn = self.conn.lock().map_err(|_| "对话库锁失败".to_string())?;
        let tx = conn.transaction().map_err(|error| error.to_string())?;
        for (hash, note_id, vector) in rows {
            let bytes = f32_to_bytes(vector);
            tx.execute(
                "INSERT INTO chat_chunk_embeddings (model, hash, note_id, dim, vector, updated_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6)
                 ON CONFLICT(model, hash) DO UPDATE SET
                   note_id = excluded.note_id,
                   dim = excluded.dim,
                   vector = excluded.vector,
                   updated_at = excluded.updated_at",
                params![model, hash, note_id, vector.len() as i64, bytes, now_ms()],
            )
            .map_err(|error| error.to_string())?;
        }
        tx.commit().map_err(|error| error.to_string())
    }

    async fn ensure_embeddings(
        &self,
        corpus: &Corpus,
        config: &RetrievalApiConfig,
        token: &CancellationToken,
    ) -> Result<HashMap<String, Vec<f32>>, String> {
        let mut vectors = self.load_cached_embeddings(&config.embedding_model)?;
        let mut seen = HashSet::new();
        let missing: Vec<Chunk> = corpus
            .chunks
            .iter()
            .filter(|chunk| !vectors.contains_key(&chunk.hash) && seen.insert(chunk.hash.clone()))
            .cloned()
            .collect();
        for batch in missing.chunks(EMBED_BATCH) {
            if token.is_cancelled() {
                return Err("已取消".into());
            }
            let texts: Vec<String> = batch.iter().map(|chunk| chunk.embed_text.clone()).collect();
            let embedded = rag_api::embed_texts(config, &texts, token).await?;
            if embedded.len() != batch.len() {
                return Err("向量条数与请求不一致".into());
            }
            let mut rows = Vec::with_capacity(batch.len());
            for (chunk, vector) in batch.iter().zip(embedded.into_iter()) {
                if vector.is_empty() {
                    return Err("向量接口返回空向量".into());
                }
                vectors.insert(chunk.hash.clone(), vector.clone());
                rows.push((chunk.hash.clone(), chunk.note_id.clone(), vector));
            }
            self.save_embeddings(&config.embedding_model, &rows)?;
        }
        Ok(vectors)
    }

    async fn embed_queries(
        &self,
        config: &RetrievalApiConfig,
        queries: &[String],
        token: &CancellationToken,
    ) -> Result<HashMap<String, Vec<f32>>, String> {
        let mut unique = Vec::new();
        let mut seen = HashSet::new();
        for query in queries {
            let query = query.trim();
            if !query.is_empty() && seen.insert(query.to_string()) {
                unique.push(query.to_string());
            }
        }
        if unique.is_empty() {
            return Ok(HashMap::new());
        }
        let vectors = rag_api::embed_texts(config, &unique, token).await?;
        if vectors.len() != unique.len() {
            return Err("查询向量条数与请求不一致".into());
        }
        Ok(unique.into_iter().zip(vectors).collect())
    }

    async fn retrieve_hybrid(
        &self,
        config: &RetrievalApiConfig,
        corpus: &Corpus,
        plan: &ChatPlan,
        question: &str,
        note_id: &str,
        note_scope: bool,
        token: &CancellationToken,
    ) -> Result<(Vec<usize>, String), String> {
        let embeddings = self.ensure_embeddings(corpus, config, token).await?;
        let queries = if plan.queries.is_empty() {
            vec![question.to_string()]
        } else {
            plan.queries.clone()
        };
        let query_vectors = self.embed_queries(config, &queries, token).await?;
        let candidates = retrieve_candidates(
            corpus,
            plan,
            question,
            note_id,
            note_scope,
            Some(&embeddings),
            Some(&query_vectors),
        );
        let mut mode = format!("BM25 + dense（{} 段向量）", embeddings.len());
        match rerank_candidates(config, question, corpus, &candidates, note_scope, token).await {
            Ok(selected) => {
                mode.push_str(" + rerank");
                Ok((selected, mode))
            }
            Err(error) => {
                mode.push_str(&format!("；rerank 失败：{error}"));
                Ok((candidates.into_iter().take(MAX_EVIDENCE).collect(), mode))
            }
        }
    }

    /// Retrieval-only entry point used by the offline evaluation harness. It
    /// never calls the chat model; when the optional embedding/rerank API is
    /// configured it does use that API, otherwise it is BM25-only.
    pub async fn search(
        &self,
        query: &str,
        note_id: &str,
        scope: &str,
        limit: usize,
    ) -> Result<Vec<ChatCitation>, String> {
        let note_scope = scope == "note" && !note_id.is_empty();
        let corpus = self.build_corpus(note_id, note_scope)?;
        let plan = fallback_plan(query);
        let limit = limit.clamp(1, MAX_EVIDENCE);
        let selected = if let Some(config) = self.retrieval_api()? {
            let (indices, _) = self
                .retrieve_hybrid(
                    &config,
                    &corpus,
                    &plan,
                    query,
                    note_id,
                    note_scope,
                    &CancellationToken::new(),
                )
                .await
                .map_err(|error| {
                    format!("RAG 混合检索失败：{error}；本次回答已停止，没有降级到 BM25")
                })?;
            indices
        } else {
            retrieve_candidates(&corpus, &plan, query, note_id, note_scope, None, None)
        };
        Ok(citations_from_indices(&corpus, selected, limit, note_scope))
    }

    pub async fn ask(
        &self,
        request_id: String,
        thread_id: String,
        question: String,
        scope: String,
        note_id: String,
    ) -> Result<ChatAskResult, String> {
        let question = question.trim().to_string();
        if question.is_empty() {
            return Err("问题不能为空".into());
        }
        let ai = self.production.chat_ai_config()?;
        // Fail before persisting the user turn: a half-configured RAG must not
        // look like a normal conversation or silently fall back to BM25.
        let _ = self.retrieval_api()?;
        let scope = normalize_scope(&scope, &note_id);
        let thread = if thread_id.trim().is_empty() {
            self.create_thread(&note_id, scope)?
        } else {
            self.thread(&thread_id)?
                .ok_or_else(|| "对话不存在".to_string())?
        };
        let history = self
            .get_thread(&thread.id)?
            .map(|detail| detail.messages)
            .unwrap_or_default();
        let history = history
            .into_iter()
            .rev()
            .take(6)
            .collect::<Vec<_>>()
            .into_iter()
            .rev()
            .collect::<Vec<_>>();
        let title = if thread.title.trim().is_empty() || thread.title == "新对话" {
            question.chars().take(36).collect::<String>()
        } else {
            thread.title.clone()
        };
        {
            let conn = self.conn.lock().map_err(|_| "对话库锁失败".to_string())?;
            conn.execute(
                "UPDATE chat_threads SET title = ?2,
                   note_id = CASE WHEN note_id = '' THEN ?3 ELSE note_id END,
                   scope = ?4, updated_at = ?5 WHERE id = ?1",
                params![thread.id, title, note_id, scope, now_ms()],
            )
            .map_err(|error| error.to_string())?;
        }
        self.insert_message(&thread.id, "user", &question, &[], &[])?;

        let token = CancellationToken::new();
        if let Ok(mut tokens) = self.tokens.lock() {
            tokens.insert(request_id.clone(), token.clone());
        }
        let result = self
            .answer(
                &request_id,
                &thread.id,
                &note_id,
                &question,
                scope,
                &history,
                &ai,
                &token,
            )
            .await;
        if let Ok(mut tokens) = self.tokens.lock() {
            tokens.remove(&request_id);
        }
        let mut result = result?;
        let assistant = self.insert_message(
            &thread.id,
            "assistant",
            &result.answer,
            &result.citations,
            &result.trace,
        )?;
        let _ = assistant;
        result.thread = self
            .thread(&thread.id)?
            .ok_or_else(|| "对话不存在".to_string())?;
        Ok(result)
    }

    async fn answer(
        &self,
        request_id: &str,
        thread_id: &str,
        note_id: &str,
        question: &str,
        scope: &str,
        history: &[ChatMessageRecord],
        ai: &AiConfig,
        token: &CancellationToken,
    ) -> Result<ChatAskResult, String> {
        let mut trace = Vec::new();
        let mut usage = ChatUsage::default();
        self.step(
            request_id,
            thread_id,
            &mut trace,
            "plan",
            "理解问题",
            "把问题拆成检索查询",
        );

        let current_title = if note_id.is_empty() {
            "未指定".to_string()
        } else {
            self.store
                .get_note(note_id)
                .ok()
                .flatten()
                .map(|note| note.meta.title)
                .unwrap_or_else(|| "未指定".to_string())
        };
        let plan = match self
            .plan_queries(ai, question, &current_title, history, token)
            .await
        {
            Ok((plan, plan_usage)) => {
                usage.prompt_tokens += plan_usage.prompt_tokens;
                usage.completion_tokens += plan_usage.completion_tokens;
                plan
            }
            Err(_) => ChatPlan {
                queries: vec![question.to_string()],
                intent: "fallback".into(),
                ..ChatPlan::default()
            },
        };
        self.step(
            request_id,
            thread_id,
            &mut trace,
            "retrieve",
            "检索笔记库",
            &format!(
                "{} 组查询{}",
                plan.queries.len(),
                if plan.intent.is_empty() {
                    String::new()
                } else {
                    format!(" · {}", plan.intent)
                }
            ),
        );

        let corpus = self.build_corpus(note_id, scope == "note")?;
        if corpus.chunks.is_empty() {
            return self.no_evidence(
                request_id,
                thread_id,
                question,
                scope,
                trace,
                usage,
                "笔记库里还没有可检索的内容",
            );
        }
        let mut retrieval_mode = "BM25（RAG 已关闭）".to_string();
        let initial = if let Some(config) = self.retrieval_api()? {
            self.step(
                request_id,
                thread_id,
                &mut trace,
                "embed",
                "准备向量索引",
                "首次建立后复用缓存；调用失败会停止回答，不会降级 BM25",
            );
            let (indices, mode) = self
                .retrieve_hybrid(
                    &config,
                    &corpus,
                    &plan,
                    question,
                    note_id,
                    scope == "note",
                    token,
                )
                .await
                .map_err(|error| {
                    format!("RAG 混合检索失败：{error}；本次回答已停止，没有降级到 BM25")
                })?;
            retrieval_mode = mode;
            citations_from_indices(&corpus, indices, MAX_EVIDENCE, scope == "note")
        } else {
            retrieve(&corpus, &plan, question, note_id, scope == "note")
        };
        self.step(
            request_id,
            thread_id,
            &mut trace,
            "rerank",
            "排序证据",
            &retrieval_mode,
        );
        if initial.is_empty() {
            return self.no_evidence(
                request_id,
                thread_id,
                question,
                scope,
                trace,
                usage,
                "没有找到与问题相关的笔记段落",
            );
        }
        let mut evidence: BTreeMap<String, ChatCitation> = BTreeMap::new();
        let mut next = 1usize;
        for citation in initial {
            insert_evidence(&mut evidence, &mut next, citation);
        }
        self.step(
            request_id,
            thread_id,
            &mut trace,
            "evidence",
            "整理证据",
            &format!("{} 段笔记，{} 篇", evidence.len(), unique_notes(&evidence)),
        );

        let mut initial_lines = Vec::new();
        for citation in evidence.values() {
            initial_lines.push(format!(
                "[{}] 《{}》{}{}\n{}",
                citation.id,
                citation.note_title,
                if citation.date.is_empty() {
                    String::new()
                } else {
                    format!(" · {}", citation.date)
                },
                if citation.section.is_empty() {
                    String::new()
                } else {
                    format!(" · {}", citation.section)
                },
                citation.quote
            ));
        }
        let scope_text = if scope == "note" {
            "当前笔记"
        } else {
            "整个笔记库"
        };
        let system = agent_system();
        let mut messages = vec![ChatMessage::system(system)];
        for item in history {
            if item.content.trim().is_empty() {
                continue;
            }
            if item.role == "user" {
                messages.push(ChatMessage::user(item.content.clone()));
            } else if item.role == "assistant" {
                messages.push(ChatMessage::assistant(
                    Some(item.content.clone()),
                    Vec::new(),
                ));
            }
        }
        messages.push(ChatMessage::user(format!(
            "范围：{}\n当前笔记：{}\n用户问题：{}\n\n初始检索证据（只能引用这些编号，工具会返回更多）：\n{}",
            scope_text,
            if current_title.is_empty() { "未指定" } else { &current_title },
            question,
            initial_lines.join("\n\n")
        )));
        let tools = agent_tools();
        let mut answer = String::new();
        let mut answer_finish_reason = String::new();
        let mut finished = false;
        let mut rounds = 0usize;
        let mut tool_calls = 0usize;
        for _ in 0..MAX_ROUNDS {
            rounds += 1;
            if token.is_cancelled() {
                return Err("已取消".into());
            }
            let response = match clients::chat_tools(
                ai,
                &messages,
                &tools,
                Some(0.2),
                Some(1600),
                token,
            )
            .await
            {
                Ok(response) => response,
                Err(error) if error.contains("空内容") => {
                    log::warn!(
                        "chat round returned empty content: thread={thread_id} round={rounds} \
                         tool_calls={tool_calls}"
                    );
                    break;
                }
                Err(error) => return Err(error),
            };
            usage.prompt_tokens += response.prompt_tokens;
            usage.completion_tokens += response.completion_tokens;
            if usage.prompt_tokens > MAX_PROMPT_TOKENS {
                return Err(format!(
                    "这次对话的上下文超过预算（{} tokens），请换个更短的问题",
                    usage.prompt_tokens
                ));
            }
            if response.tool_calls.is_empty() {
                answer = response.content;
                answer_finish_reason = response.finish_reason;
                finished = true;
                break;
            }
            tool_calls += response.tool_calls.len();
            messages.push(ChatMessage::assistant(
                if response.content.trim().is_empty() {
                    None
                } else {
                    Some(response.content)
                },
                response.tool_calls.clone(),
            ));
            for call in response.tool_calls {
                let observation = self.execute_tool(&call, &corpus, &mut evidence, &mut next);
                self.step(
                    request_id,
                    thread_id,
                    &mut trace,
                    "tool",
                    &tool_label(&call),
                    &format!("新增证据 {}", evidence.len()),
                );
                messages.push(ChatMessage::tool(call.id.clone(), observation));
            }
        }
        if !finished || answer.trim().is_empty() {
            // A broad question can make the model keep searching until the
            // tool-round budget is exhausted. Make one final no-tools call so
            // the evidence already gathered is still synthesized into an
            // answer instead of failing the whole chat.
            if token.is_cancelled() {
                return Err("已取消".into());
            }
            messages.push(ChatMessage::user(
                "检索已经结束。现在只基于上面的证据直接回答，不要再调用任何工具；\
                 每个事实判断必须带对应的 [S#] 引用。",
            ));
            match clients::chat_tools_no_call(ai, &messages, &tools, Some(0.2), Some(8000), token)
                .await
            {
                Ok(response) => {
                    usage.prompt_tokens += response.prompt_tokens;
                    usage.completion_tokens += response.completion_tokens;
                    answer = response.content;
                    answer_finish_reason = response.finish_reason.clone();
                    finished = !answer.trim().is_empty();
                    if response.finish_reason == "length" {
                        log::warn!(
                            "chat final answer hit max tokens: thread={thread_id} chars={} completion_tokens={} reasoning_tokens={}",
                            answer.chars().count(),
                            response.completion_tokens,
                            response.reasoning_tokens
                        );
                    }
                }
                Err(error) if error.contains("空内容") => {}
                Err(error) => return Err(error),
            }
        }
        if !finished || answer.trim().is_empty() {
            log::warn!(
                "chat answer failed: thread={thread_id} rounds={rounds} finished={finished} \
                 answer_chars={} tool_calls={tool_calls} prompt_tokens={} completion_tokens={}",
                answer.chars().count(),
                usage.prompt_tokens,
                usage.completion_tokens
            );
            let reason = if !finished {
                format!("模型连续调用工具，{MAX_ROUNDS} 轮内没有收束")
            } else {
                "模型返回了空回答".to_string()
            };
            return Err(format!("{reason}，请重试"));
        }

        let (cleaned, used, invalid) = validate_citations(&answer, &evidence);
        let mut warning = String::new();
        if answer_finish_reason == "length" {
            warning = "回答达到模型输出上限，可能未完整；请重试或缩短问题".into();
        }
        if invalid > 0 {
            let extra = format!("有 {invalid} 个引用没有找到对应笔记，已标记为 [?]");
            warning = if warning.is_empty() {
                extra
            } else {
                format!("{warning}；{extra}")
            };
        } else if used.is_empty() {
            let extra = "这次回答没有引用笔记证据；请把问题问得更具体，或换一个范围";
            warning = if warning.is_empty() {
                extra.into()
            } else {
                format!("{warning}；{extra}")
            };
        }
        self.step(
            request_id,
            thread_id,
            &mut trace,
            "answer",
            "整理回答",
            &format!("引用 {} 段", used.len()),
        );
        let grounded =
            invalid == 0 && !evidence.is_empty() && !answer.trim().is_empty() && !used.is_empty();
        Ok(ChatAskResult {
            thread: self
                .thread(thread_id)?
                .ok_or_else(|| "对话不存在".to_string())?,
            answer: cleaned,
            citations: used,
            trace,
            usage,
            grounded,
            warning,
        })
    }

    async fn plan_queries(
        &self,
        ai: &AiConfig,
        question: &str,
        current_title: &str,
        history: &[ChatMessageRecord],
        token: &CancellationToken,
    ) -> Result<(ChatPlan, ChatUsage), String> {
        let system = "你是本地笔记库的检索规划器。只输出 JSON，不要回答用户问题。\
输出字段：queries（2–4 个中文检索短句，覆盖同义词、人物、事件、对比角度）、\
tags、people、events（从问题中提取，不要编造）、intent（fact / compare / summary / timeline / how / unknown）。\
不要输出 Markdown 代码块。";
        let history_text = history
            .iter()
            .rev()
            .take(4)
            .cloned()
            .collect::<Vec<_>>()
            .into_iter()
            .rev()
            .map(|item| format!("{}: {}", item.role, item.content))
            .collect::<Vec<_>>()
            .join("\n");
        let user = format!(
            "当前笔记：{}\n最近对话：\n{}\n\n本次问题：{}\n只返回 JSON。",
            current_title, history_text, question
        );
        let result = clients::chat(ai, system, &user, token).await?;
        let plan = parse_plan(&result.content, question);
        Ok((
            plan,
            ChatUsage {
                prompt_tokens: result.prompt_tokens,
                completion_tokens: result.completion_tokens,
            },
        ))
    }

    fn build_corpus(&self, note_id: &str, note_scope: bool) -> Result<Corpus, String> {
        let notes = if note_scope && !note_id.is_empty() {
            self.store
                .get_note(note_id)?
                .map(|detail| vec![detail.meta])
                .unwrap_or_default()
        } else {
            self.store.list_notes()?
        };
        let mut chunks = Vec::new();
        for meta in notes {
            // HTML notes are rendered pages, not prose. Keeping their raw
            // markup out of chat retrieval avoids citing code/CSS as evidence.
            if tags_mark_html(&meta.tags) {
                continue;
            }
            let Some(detail) = self.store.get_note(&meta.id)? else {
                continue;
            };
            for (section, text) in chunk_markdown(&detail.body) {
                let search_text = format!(
                    "{} {} {} {} {} {}",
                    meta.title,
                    section,
                    meta.tags.join(" "),
                    meta.people.join(" "),
                    meta.events.join(" "),
                    text
                )
                .to_lowercase();
                let terms = term_freq(&search_text);
                if terms.is_empty() {
                    continue;
                }
                let len = terms.values().sum::<usize>();
                let embed_text = if section.is_empty() {
                    format!("《{}》\n{}", meta.title, text)
                } else {
                    format!("《{}》· {}\n{}", meta.title, section, text)
                };
                let hash = chunk_hash(&embed_text);
                chunks.push(Chunk {
                    note_id: meta.id.clone(),
                    title: meta.title.clone(),
                    date: meta.date.clone(),
                    tags: meta.tags.clone(),
                    people: meta.people.clone(),
                    events: meta.events.clone(),
                    section,
                    text,
                    search_text,
                    embed_text,
                    hash,
                    terms,
                    len,
                });
            }
        }
        let mut df = HashMap::new();
        for chunk in &chunks {
            for term in chunk.terms.keys() {
                *df.entry(term.clone()).or_insert(0usize) += 1;
            }
        }
        let avg_len = if chunks.is_empty() {
            0.0
        } else {
            chunks.iter().map(|chunk| chunk.len as f64).sum::<f64>() / chunks.len() as f64
        };
        Ok(Corpus {
            chunks,
            df,
            avg_len,
            note_scope,
        })
    }

    fn execute_tool(
        &self,
        call: &ToolCall,
        corpus: &Corpus,
        evidence: &mut BTreeMap<String, ChatCitation>,
        next: &mut usize,
    ) -> String {
        let args: Value = match serde_json::from_str(&call.function.arguments) {
            Ok(value) => value,
            Err(_) => return "工具参数不是合法 JSON".into(),
        };
        match call.function.name.as_str() {
            "search_notes" => {
                let query = args
                    .get("query")
                    .and_then(Value::as_str)
                    .unwrap_or_default()
                    .trim();
                if query.is_empty() {
                    return "缺少 query".into();
                }
                let hits = corpus.rank(query, &ChatPlan::default(), 8);
                let mut items = Vec::new();
                for (index, _) in hits {
                    let chunk = &corpus.chunks[index];
                    let id = insert_evidence(evidence, next, citation_from_chunk(chunk));
                    items.push(json!({
                        "id": id,
                        "noteId": chunk.note_id,
                        "title": chunk.title,
                        "date": chunk.date,
                        "section": chunk.section,
                        "quote": truncate_chars(&chunk.text, 700),
                    }));
                }
                serde_json::to_string(&json!({"results": items}))
                    .unwrap_or_else(|_| "检索失败".into())
            }
            "read_note" => {
                let note_id = args
                    .get("note_id")
                    .and_then(Value::as_str)
                    .unwrap_or_default()
                    .trim();
                let mut items = Vec::new();
                let mut text = Vec::new();
                for chunk in corpus
                    .chunks
                    .iter()
                    .filter(|chunk| chunk.note_id == note_id)
                    .take(6)
                {
                    let id = insert_evidence(evidence, next, citation_from_chunk(chunk));
                    items.push(json!({
                        "id": id,
                        "section": chunk.section,
                        "quote": truncate_chars(&chunk.text, 700),
                    }));
                    text.push(if chunk.section.is_empty() {
                        chunk.text.clone()
                    } else {
                        format!("【{}】{}", chunk.section, chunk.text)
                    });
                }
                if items.is_empty() {
                    return format!("笔记 {note_id} 没有可读段落");
                }
                serde_json::to_string(&json!({
                    "noteId": note_id,
                    "evidence": items,
                    "text": truncate_chars(&text.join("\n\n"), 12_000),
                }))
                .unwrap_or_else(|_| "读取失败".into())
            }
            "related_notes" => {
                let note_id = args
                    .get("note_id")
                    .and_then(Value::as_str)
                    .unwrap_or_default()
                    .trim();
                let source = corpus.chunks.iter().find(|chunk| chunk.note_id == note_id);
                let Some(source) = source else {
                    return "找不到这篇笔记".into();
                };
                let mut rows = Vec::new();
                let mut seen = HashSet::new();
                for chunk in &corpus.chunks {
                    if chunk.note_id == note_id || !seen.insert(chunk.note_id.clone()) {
                        continue;
                    }
                    let score = shared_metadata(source, chunk);
                    if score >= 2 {
                        rows.push((score, chunk));
                    }
                }
                rows.sort_by(|a, b| b.0.cmp(&a.0));
                rows.truncate(6);
                let results: Vec<Value> = rows
                    .into_iter()
                    .map(|(score, chunk)| {
                        json!({
                            "noteId": chunk.note_id,
                            "title": chunk.title,
                            "date": chunk.date,
                            "shared": score,
                        })
                    })
                    .collect();
                serde_json::to_string(&json!({"results": results}))
                    .unwrap_or_else(|_| "查找失败".into())
            }
            "list_annotations" => {
                let note_id = args
                    .get("note_id")
                    .and_then(Value::as_str)
                    .unwrap_or_default()
                    .trim();
                let note_title = corpus
                    .chunks
                    .iter()
                    .find(|chunk| chunk.note_id == note_id)
                    .map(|chunk| chunk.title.clone())
                    .unwrap_or_else(|| note_id.to_string());
                let Ok(annotations) = self.store.list_annotations(note_id) else {
                    return "读取标注失败".into();
                };
                let mut items = Vec::new();
                for annotation in annotations {
                    let quote = if annotation.body.trim().is_empty() {
                        annotation.quote.clone()
                    } else {
                        format!("{} —— {}", annotation.quote, annotation.body)
                    };
                    let id = insert_evidence(
                        evidence,
                        next,
                        ChatCitation {
                            id: String::new(),
                            note_id: note_id.to_string(),
                            note_title: note_title.clone(),
                            date: String::new(),
                            section: "标注".into(),
                            quote: truncate_chars(&quote, 700),
                            kind: "annotation".into(),
                            tags: Vec::new(),
                        },
                    );
                    items.push(json!({"id": id, "quote": truncate_chars(&quote, 500)}));
                }
                serde_json::to_string(&json!({"results": items}))
                    .unwrap_or_else(|_| "读取标注失败".into())
            }
            other => format!("未知工具：{other}"),
        }
    }

    fn no_evidence(
        &self,
        _request_id: &str,
        thread_id: &str,
        question: &str,
        scope: &str,
        trace: Vec<ChatStep>,
        usage: ChatUsage,
        reason: &str,
    ) -> Result<ChatAskResult, String> {
        let range = if scope == "note" {
            "这篇笔记"
        } else {
            "笔记库"
        };
        let answer = format!(
            "我在{range}里没有找到与「{}」直接相关的内容（{reason}）。可以换成具体的人名、事件或关键词，或把范围切到「全库」。",
            truncate_chars(question, 60)
        );
        Ok(ChatAskResult {
            thread: self
                .thread(thread_id)?
                .ok_or_else(|| "对话不存在".to_string())?,
            answer,
            citations: Vec::new(),
            trace,
            usage,
            grounded: false,
            warning: reason.to_string(),
        })
    }

    fn step(
        &self,
        request_id: &str,
        thread_id: &str,
        trace: &mut Vec<ChatStep>,
        stage: &str,
        label: &str,
        detail: &str,
    ) {
        let step = ChatStep {
            stage: stage.into(),
            label: label.into(),
            detail: detail.into(),
        };
        trace.push(step.clone());
        let _ = self.app.emit(
            "chat-step",
            json!({
                "requestId": request_id,
                "threadId": thread_id,
                "stage": step.stage,
                "label": step.label,
                "detail": step.detail,
            }),
        );
    }

    fn note_title(&self, note_id: &str) -> String {
        if note_id.is_empty() {
            return String::new();
        }
        self.store
            .get_note(note_id)
            .ok()
            .flatten()
            .map(|note| note.meta.title)
            .unwrap_or_default()
    }

    fn thread(&self, id: &str) -> Result<Option<ChatThread>, String> {
        let conn = self.conn.lock().map_err(|_| "对话库锁失败".to_string())?;
        let mut thread = conn
            .query_row(
                "SELECT t.id, t.title, t.note_id, t.scope, t.created_at, t.updated_at,
                        (SELECT COUNT(*) FROM chat_messages m WHERE m.thread_id = t.id)
                 FROM chat_threads t WHERE t.id = ?1",
                params![id],
                |row| {
                    Ok(ChatThread {
                        id: row.get(0)?,
                        title: row.get(1)?,
                        note_id: row.get(2)?,
                        note_title: String::new(),
                        scope: row.get(3)?,
                        created_at: row.get(4)?,
                        updated_at: row.get(5)?,
                        message_count: row.get(6)?,
                    })
                },
            )
            .optional()
            .map_err(|error| error.to_string())?;
        drop(conn);
        if let Some(item) = &mut thread {
            item.note_title = self.note_title(&item.note_id);
        }
        Ok(thread)
    }

    fn insert_message(
        &self,
        thread_id: &str,
        role: &str,
        content: &str,
        citations: &[ChatCitation],
        trace: &[ChatStep],
    ) -> Result<ChatMessageRecord, String> {
        let id = format!("msg_{}", uuid::Uuid::new_v4().simple());
        let now = now_ms();
        let citations_json = serde_json::to_string(citations).unwrap_or_else(|_| "[]".into());
        let trace_json = serde_json::to_string(trace).unwrap_or_else(|_| "[]".into());
        let conn = self.conn.lock().map_err(|_| "对话库锁失败".to_string())?;
        conn.execute(
            "INSERT INTO chat_messages (id, thread_id, role, content, citations, trace, created_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            params![
                id,
                thread_id,
                role,
                content,
                citations_json,
                trace_json,
                now
            ],
        )
        .map_err(|error| error.to_string())?;
        Ok(ChatMessageRecord {
            id,
            thread_id: thread_id.to_string(),
            role: role.to_string(),
            content: content.to_string(),
            citations: citations.to_vec(),
            trace: trace.to_vec(),
            created_at: now,
        })
    }
}

fn normalize_scope(scope: &str, note_id: &str) -> &'static str {
    if scope == "note" && !note_id.is_empty() {
        "note"
    } else {
        "library"
    }
}

fn now_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|value| value.as_millis() as i64)
        .unwrap_or(0)
}

fn agent_system() -> &'static str {
    "你是「文溯·问笔记」，只基于用户本地笔记库回答。\
证据会以 [S1]、[S2] 这样的编号给出；工具返回的新证据也会带编号。\
必须遵守：\
1. 先给结论，再给依据。开头 1 至 2 句直接回答核心问题（约 80 字以内），不要铺垫。\
2. 结论之后用 3 至 5 条短分论点展开，每条约 60 字以内，用加粗短语开头；只有一条依据时不要硬凑列表。\
3. 常规回答控制在约 400 字以内。只有用户明确要求详述、逐段分析，或问题本身需要多步推理时才展开。\
4. 每一个事实、数字、书名、人物和判断句都要在句末带 [S#]；不要引用不存在的编号。\
5. 只能使用证据；笔记没有覆盖的内容直接说“笔记库里没有覆盖”，不要用常识补写。\
6. 区分“笔记原意”和“我的推断”；需要推断时放在最后单独一段，以“我的推断：”开头。\
7. 跨笔记回答要写清哪篇笔记、哪一节；不要把多篇笔记的观点混成作者原意。\
8. 不输出检索过程、思维链或工具日志；检索过程由界面展示。\
9. 如果证据互相冲突，先并列冲突，再说哪边证据更强。\
10. 工具查询没有命中时，直接说没有覆盖；不要引用邻近或无关笔记来证明“没有”，没有证据就不要列来源。\
11. 不要仅凭检索结果断言“唯一”“所有”“没有其他”；不确定就写“在检索到的笔记中”。"
}

fn agent_tools() -> Vec<ToolSpec> {
    vec![
        ToolSpec {
            name: "search_notes".into(),
            description: "在用户笔记库里做一次块级关键词/元数据检索，返回带 [S#] 编号的段落。问题拆得越具体越好。".into(),
            parameters: json!({
                "type": "object",
                "properties": {
                    "query": {"type": "string", "description": "中文检索短句，尽量包含人物、事件或关键词"}
                },
                "required": ["query"]
            }),
        },
        ToolSpec {
            name: "read_note".into(),
            description: "读取一篇笔记的元数据和最多 6 个相关段落，返回带 [S#] 编号的证据。只有需要核对全文时使用。".into(),
            parameters: json!({
                "type": "object",
                "properties": {"note_id": {"type": "string"}},
                "required": ["note_id"]
            }),
        },
        ToolSpec {
            name: "related_notes".into(),
            description: "按人物、事件、标签找与某篇笔记相关的其他笔记标题和 id；不直接给出大段正文。".into(),
            parameters: json!({
                "type": "object",
                "properties": {"note_id": {"type": "string"}},
                "required": ["note_id"]
            }),
        },
        ToolSpec {
            name: "list_annotations".into(),
            description: "读取某篇笔记里用户写过的标注（引用 + 批注），作为用户自己的理解证据。".into(),
            parameters: json!({
                "type": "object",
                "properties": {"note_id": {"type": "string"}},
                "required": ["note_id"]
            }),
        },
    ]
}

fn tool_label(call: &ToolCall) -> String {
    let query = serde_json::from_str::<Value>(&call.function.arguments)
        .ok()
        .and_then(|value| {
            value
                .get("query")
                .or_else(|| value.get("note_id"))
                .and_then(Value::as_str)
                .map(str::to_string)
        })
        .unwrap_or_default();
    match call.function.name.as_str() {
        "search_notes" => format!("再检索「{}」", truncate_chars(&query, 24)),
        "read_note" => "读取笔记".into(),
        "related_notes" => "查找相关笔记".into(),
        "list_annotations" => "读取标注".into(),
        other => other.to_string(),
    }
}

fn parse_plan(text: &str, question: &str) -> ChatPlan {
    let Some(start) = text.find('{') else {
        return fallback_plan(question);
    };
    let Some(end) = text.rfind('}') else {
        return fallback_plan(question);
    };
    let Ok(value) = serde_json::from_str::<Value>(&text[start..=end]) else {
        return fallback_plan(question);
    };
    let mut plan = ChatPlan {
        queries: string_list(&value, "queries"),
        tags: string_list(&value, "tags"),
        people: string_list(&value, "people"),
        events: string_list(&value, "events"),
        intent: value
            .get("intent")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_string(),
    };
    plan.queries.retain(|item| !item.trim().is_empty());
    plan.queries.truncate(MAX_QUERIES);
    if plan.queries.is_empty() {
        plan.queries.push(question.to_string());
    }
    plan.tags.truncate(6);
    plan.people.truncate(6);
    plan.events.truncate(6);
    plan
}

fn fallback_plan(question: &str) -> ChatPlan {
    ChatPlan {
        queries: vec![question.to_string()],
        intent: "fallback".into(),
        ..ChatPlan::default()
    }
}

fn string_list(value: &Value, key: &str) -> Vec<String> {
    value
        .get(key)
        .and_then(Value::as_array)
        .map(|items| {
            items
                .iter()
                .filter_map(Value::as_str)
                .map(|item| item.trim().to_string())
                .filter(|item| !item.is_empty())
                .collect()
        })
        .unwrap_or_default()
}

fn retrieve(
    corpus: &Corpus,
    plan: &ChatPlan,
    question: &str,
    current_note: &str,
    note_scope: bool,
) -> Vec<ChatCitation> {
    let selected =
        retrieve_candidates(corpus, plan, question, current_note, note_scope, None, None);
    citations_from_indices(corpus, selected, MAX_EVIDENCE, note_scope)
}

fn retrieve_candidates(
    corpus: &Corpus,
    plan: &ChatPlan,
    question: &str,
    current_note: &str,
    note_scope: bool,
    dense: Option<&HashMap<String, Vec<f32>>>,
    query_vectors: Option<&HashMap<String, Vec<f32>>>,
) -> Vec<usize> {
    let mut fused: HashMap<usize, f64> = HashMap::new();
    let queries = if plan.queries.is_empty() {
        vec![question.to_string()]
    } else {
        plan.queries.clone()
    };
    for query in &queries {
        let bm25 = corpus.rank(query, plan, 50);
        let bm25_empty = bm25.is_empty();
        for (rank, (index, _)) in bm25.into_iter().enumerate() {
            *fused.entry(index).or_insert(0.0) += 1.0 / (60.0 + rank as f64);
        }
        let Some(dense) = dense else { continue };
        let Some(query_vector) = query_vectors.and_then(|vectors| vectors.get(query)) else {
            continue;
        };
        let mut scored: Vec<(usize, f32)> = corpus
            .chunks
            .iter()
            .enumerate()
            .filter_map(|(index, chunk)| {
                dense
                    .get(&chunk.hash)
                    .map(|vector| (index, cosine(query_vector, vector)))
            })
            .filter(|(_, score)| *score > -0.999)
            .collect();
        scored.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));
        if bm25_empty {
            let Some((_, top_score)) = scored.first() else {
                continue;
            };
            if *top_score < DENSE_MIN_SCORE {
                continue;
            }
        }
        for (rank, (index, _)) in scored.into_iter().take(DENSE_CANDIDATES).enumerate() {
            *fused.entry(index).or_insert(0.0) += 1.0 / (60.0 + rank as f64);
        }
    }
    if !current_note.is_empty() {
        for (index, chunk) in corpus.chunks.iter().enumerate() {
            if chunk.note_id == current_note {
                *fused.entry(index).or_insert(0.0) += 0.006;
            }
        }
    }
    let mut ranked: Vec<(usize, f64)> = fused.into_iter().collect();
    ranked.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));
    let per_note = if note_scope { MAX_CANDIDATES } else { 3 };
    let mut per_note_count: HashMap<&str, usize> = HashMap::new();
    let mut selected = Vec::new();
    for (index, _) in ranked {
        let chunk = &corpus.chunks[index];
        let count = per_note_count.entry(chunk.note_id.as_str()).or_insert(0);
        if *count >= per_note {
            continue;
        }
        *count += 1;
        selected.push(index);
        if selected.len() >= MAX_CANDIDATES {
            break;
        }
    }
    selected
}

fn citations_from_indices(
    corpus: &Corpus,
    indices: Vec<usize>,
    limit: usize,
    note_scope: bool,
) -> Vec<ChatCitation> {
    let per_note = if note_scope { limit } else { 3 };
    let mut per_note_count: HashMap<&str, usize> = HashMap::new();
    let mut selected = Vec::new();
    for index in indices {
        let chunk = &corpus.chunks[index];
        let count = per_note_count.entry(chunk.note_id.as_str()).or_insert(0);
        if *count >= per_note {
            continue;
        }
        *count += 1;
        selected.push(index);
        if selected.len() >= limit {
            break;
        }
    }
    selected
        .into_iter()
        .enumerate()
        .map(|(index, chunk_index)| {
            let mut citation = citation_from_chunk(&corpus.chunks[chunk_index]);
            citation.id = format!("S{}", index + 1);
            citation
        })
        .collect()
}

async fn rerank_candidates(
    config: &RetrievalApiConfig,
    question: &str,
    corpus: &Corpus,
    candidates: &[usize],
    note_scope: bool,
    token: &CancellationToken,
) -> Result<Vec<usize>, String> {
    if candidates.is_empty() {
        return Ok(Vec::new());
    }
    let documents: Vec<String> = candidates
        .iter()
        .map(|&index| {
            let chunk = &corpus.chunks[index];
            let text = if chunk.section.is_empty() {
                format!("《{}》\n{}", chunk.title, chunk.text)
            } else {
                format!("《{}》· {}\n{}", chunk.title, chunk.section, chunk.text)
            };
            truncate_chars(&text, 900)
        })
        .collect();
    let ranked = rag_api::rerank(config, question, &documents, token).await?;
    let per_note = if note_scope { MAX_EVIDENCE } else { 3 };
    let mut selected = Vec::new();
    let mut used = HashSet::new();
    let mut per_note_count: HashMap<&str, usize> = HashMap::new();
    for (position, _) in ranked {
        let Some(&chunk_index) = candidates.get(position) else {
            continue;
        };
        if !used.insert(chunk_index) {
            continue;
        }
        let chunk = &corpus.chunks[chunk_index];
        let count = per_note_count.entry(chunk.note_id.as_str()).or_insert(0);
        if *count >= per_note {
            continue;
        }
        *count += 1;
        selected.push(chunk_index);
        if selected.len() >= MAX_EVIDENCE {
            break;
        }
    }
    for &chunk_index in candidates {
        if selected.len() >= MAX_EVIDENCE {
            break;
        }
        if !used.insert(chunk_index) {
            continue;
        }
        let chunk = &corpus.chunks[chunk_index];
        let count = per_note_count.entry(chunk.note_id.as_str()).or_insert(0);
        if *count >= per_note {
            continue;
        }
        *count += 1;
        selected.push(chunk_index);
    }
    Ok(selected)
}

fn chunk_hash(text: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(text.as_bytes());
    format!("{:x}", hasher.finalize())
}

fn f32_to_bytes(values: &[f32]) -> Vec<u8> {
    let mut out = Vec::with_capacity(values.len() * 4);
    for value in values {
        out.extend_from_slice(&value.to_le_bytes());
    }
    out
}

fn bytes_to_f32(bytes: &[u8]) -> Vec<f32> {
    bytes
        .chunks_exact(4)
        .map(|chunk| f32::from_le_bytes([chunk[0], chunk[1], chunk[2], chunk[3]]))
        .collect()
}

fn cosine(left: &[f32], right: &[f32]) -> f32 {
    if left.len() != right.len() || left.is_empty() {
        return -1.0;
    }
    let mut dot = 0.0f32;
    let mut left_norm = 0.0f32;
    let mut right_norm = 0.0f32;
    for (a, b) in left.iter().zip(right.iter()) {
        dot += a * b;
        left_norm += a * a;
        right_norm += b * b;
    }
    if left_norm <= f32::EPSILON || right_norm <= f32::EPSILON {
        return -1.0;
    }
    dot / (left_norm.sqrt() * right_norm.sqrt())
}

fn citation_from_chunk(chunk: &Chunk) -> ChatCitation {
    ChatCitation {
        id: String::new(),
        note_id: chunk.note_id.clone(),
        note_title: chunk.title.clone(),
        date: chunk.date.clone(),
        section: chunk.section.clone(),
        quote: truncate_chars(&chunk.text, 700),
        kind: "note".into(),
        tags: chunk.tags.clone(),
    }
}

impl Corpus {
    fn rank(&self, query: &str, plan: &ChatPlan, limit: usize) -> Vec<(usize, f64)> {
        let query_terms = tokenize(query);
        if query_terms.is_empty() {
            return Vec::new();
        }
        let mut unique = HashSet::new();
        let terms: Vec<String> = query_terms
            .into_iter()
            .filter(|term| unique.insert(term.clone()))
            .collect();
        let query_norm = normalize_phrase(query);
        let min_terms = if self.note_scope || terms.len() == 1 {
            1
        } else {
            2
        };
        let total = self.chunks.len().max(1) as f64;
        let k1 = 1.2;
        let b = 0.75;
        let weighted: Vec<(String, f64)> = terms
            .iter()
            .map(|term| {
                let df = self.df.get(term).copied().unwrap_or(1) as f64;
                (term.clone(), ((total + 1.0) / (df + 1.0)).ln() + 1.0)
            })
            .collect();
        let total_idf = weighted.iter().map(|(_, idf)| idf).sum::<f64>().max(0.001);
        let min_coverage = if self.note_scope { 0.12 } else { 0.32 };
        let mut scored = Vec::new();
        for (index, chunk) in self.chunks.iter().enumerate() {
            let matched = weighted
                .iter()
                .filter(|(term, _)| chunk.terms.contains_key(term))
                .count();
            if matched < min_terms {
                continue;
            }
            let matched_idf = weighted
                .iter()
                .filter(|(term, _)| chunk.terms.contains_key(term))
                .map(|(_, idf)| idf)
                .sum::<f64>();
            if matched_idf / total_idf < min_coverage {
                continue;
            }
            let mut score = 0.0;
            for (term, idf) in &weighted {
                let Some(tf) = chunk.terms.get(term).copied() else {
                    continue;
                };
                let len = chunk.len as f64;
                let denom = tf as f64 + k1 * (1.0 - b + b * len / self.avg_len.max(1.0));
                score += idf * (tf as f64 * (k1 + 1.0)) / denom.max(0.001);
            }
            if query_norm.chars().count() >= 2
                && query_norm.chars().count() <= 24
                && chunk.search_text.contains(&query_norm)
            {
                score += 2.5;
            }
            for term in &terms {
                let needle = term.as_str();
                if chunk.title.to_lowercase().contains(needle) {
                    score += 0.6;
                }
                if chunk
                    .tags
                    .iter()
                    .any(|value| value.to_lowercase().contains(needle))
                {
                    score += 0.35;
                }
                if chunk
                    .people
                    .iter()
                    .any(|value| value.to_lowercase().contains(needle))
                    || chunk
                        .events
                        .iter()
                        .any(|value| value.to_lowercase().contains(needle))
                {
                    score += 0.45;
                }
            }
            for filter in plan
                .tags
                .iter()
                .chain(plan.people.iter())
                .chain(plan.events.iter())
            {
                if metadata_contains(&chunk.tags, filter)
                    || metadata_contains(&chunk.people, filter)
                    || metadata_contains(&chunk.events, filter)
                {
                    score += 1.2;
                }
            }
            if score > 0.0 {
                scored.push((index, score));
            }
        }
        scored.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));
        scored.truncate(limit.clamp(1, 60));
        scored
    }
}

fn metadata_contains(values: &[String], filter: &str) -> bool {
    let filter = filter.to_lowercase();
    values.iter().any(|value| {
        let value = value.to_lowercase();
        value.contains(&filter) || filter.contains(&value)
    })
}

fn shared_metadata(a: &Chunk, b: &Chunk) -> usize {
    let mut shared = 0;
    for left in a.tags.iter().chain(a.people.iter()).chain(a.events.iter()) {
        if b.tags
            .iter()
            .chain(b.people.iter())
            .chain(b.events.iter())
            .any(|right| right == left)
        {
            shared += 1;
        }
    }
    shared
}

fn insert_evidence(
    evidence: &mut BTreeMap<String, ChatCitation>,
    next: &mut usize,
    mut citation: ChatCitation,
) -> String {
    if let Some((id, _)) = evidence
        .iter()
        .find(|(_, value)| value.note_id == citation.note_id && value.quote == citation.quote)
    {
        return id.clone();
    }
    let id = format!("S{}", *next);
    *next += 1;
    citation.id = id.clone();
    evidence.insert(id.clone(), citation);
    id
}

fn unique_notes(evidence: &BTreeMap<String, ChatCitation>) -> usize {
    evidence
        .values()
        .map(|citation| citation.note_id.as_str())
        .collect::<HashSet<_>>()
        .len()
}

fn validate_citations(
    answer: &str,
    evidence: &BTreeMap<String, ChatCitation>,
) -> (String, Vec<ChatCitation>, usize) {
    let bytes = answer.as_bytes();
    let mut output = String::new();
    let mut used = Vec::new();
    let mut used_ids = HashSet::new();
    let mut invalid = 0usize;
    let mut index = 0usize;
    while index < bytes.len() {
        if bytes[index] == b'[' && index + 2 < bytes.len() && bytes[index + 1] == b'S' {
            let mut end = index + 2;
            while end < bytes.len() && bytes[end].is_ascii_digit() {
                end += 1;
            }
            if end < bytes.len() && bytes[end] == b']' && end > index + 2 {
                let id = &answer[index + 1..end];
                if let Some(citation) = evidence.get(id) {
                    if used_ids.insert(id.to_string()) {
                        used.push(citation.clone());
                    }
                    output.push_str(&answer[index..=end]);
                } else {
                    invalid += 1;
                    output.push_str("[?]");
                }
                index = end + 1;
                continue;
            }
        }
        let ch = answer[index..].chars().next().unwrap_or(' ');
        output.push(ch);
        index += ch.len_utf8();
    }
    used.sort_by(|a, b| citation_number(&a.id).cmp(&citation_number(&b.id)));
    (output, used, invalid)
}

fn citation_number(id: &str) -> usize {
    id.trim_start_matches('S')
        .parse::<usize>()
        .unwrap_or(usize::MAX)
}

fn truncate_chars(value: &str, max: usize) -> String {
    let count = value.chars().count();
    if count <= max {
        return value.to_string();
    }
    let mut out: String = value.chars().take(max).collect();
    out.push('…');
    out
}

fn normalize_phrase(value: &str) -> String {
    value
        .to_lowercase()
        .chars()
        .filter(|ch| !ch.is_whitespace())
        .collect()
}

fn term_freq(text: &str) -> HashMap<String, usize> {
    let mut out = HashMap::new();
    for term in tokenize(text) {
        *out.entry(term).or_insert(0usize) += 1;
    }
    out
}

fn tokenize(text: &str) -> Vec<String> {
    let lower = text.to_lowercase();
    let mut out = Vec::new();
    let mut ascii = String::new();
    let mut cjk: Vec<char> = Vec::new();
    let stop_bigrams: HashSet<&'static str> = [
        "什么",
        "哪些",
        "怎么",
        "为何",
        "如何",
        "是否",
        "这个",
        "那个",
        "一篇",
        "笔记",
        "文章",
        "内容",
        "提到",
        "关于",
        "我们",
        "你们",
        "他们",
        "可以",
        "能否",
        "为什",
        "么样",
        "怎样",
        "一下",
        "有没",
        "没有",
        "是不",
        "不是",
        "以及",
        "还是",
        "就是",
        "这个",
        "这些",
        "那些",
        "其中",
        "因为",
        "所以",
        "如果",
        "但是",
        "然后",
        "一个",
        "库里",
        "里面",
        "有没有",
        "讨论",
        "段落",
        "主要",
        "结论",
        "相关",
        "作者",
        "说的",
        "说了",
        "哪些",
        "一下",
        "这篇",
        "那篇",
        "本文",
        "全文",
        "问题",
        "回答",
    ]
    .into_iter()
    .collect();
    let stop_ascii: HashSet<&'static str> = [
        "the", "and", "of", "to", "in", "is", "a", "an", "for", "what", "how", "which", "note",
        "notes", "about", "with", "this", "that", "are", "was", "were", "can",
    ]
    .into_iter()
    .collect();
    let flush_ascii = |ascii: &mut String, out: &mut Vec<String>| {
        if ascii.len() >= 2 && !stop_ascii.contains(ascii.as_str()) {
            out.push(ascii.clone());
        }
        ascii.clear();
    };
    let flush_cjk = |cjk: &mut Vec<char>, out: &mut Vec<String>| {
        if cjk.len() == 1 {
            out.push(cjk[0].to_string());
        } else {
            for pair in cjk.windows(2) {
                let term: String = pair.iter().collect();
                if !stop_bigrams.contains(term.as_str()) {
                    out.push(term);
                }
            }
        }
        cjk.clear();
    };
    for ch in lower.chars() {
        if ch.is_ascii_alphanumeric() {
            flush_cjk(&mut cjk, &mut out);
            ascii.push(ch);
        } else if is_cjk(ch) {
            flush_ascii(&mut ascii, &mut out);
            cjk.push(ch);
        } else {
            flush_ascii(&mut ascii, &mut out);
            flush_cjk(&mut cjk, &mut out);
        }
    }
    flush_ascii(&mut ascii, &mut out);
    flush_cjk(&mut cjk, &mut out);
    out
}

fn is_cjk(ch: char) -> bool {
    ('\u{3400}'..='\u{9fff}').contains(&ch)
}

fn chunk_markdown(body: &str) -> Vec<(String, String)> {
    let body = strip_frontmatter(body);
    let mut out = Vec::new();
    let mut section = String::new();
    let mut buffer = String::new();
    let mut in_fence = false;
    let mut in_comment = false;
    let flush = |buffer: &mut String, section: &str, out: &mut Vec<(String, String)>| {
        let text = crate::vault::plain_text(buffer);
        buffer.clear();
        if text.chars().count() < 8 {
            return;
        }
        for piece in split_long(&text) {
            out.push((section.to_string(), piece));
        }
    };
    for line in body.lines() {
        let trimmed = line.trim();
        if in_comment {
            if trimmed.contains("-->") {
                in_comment = false;
            }
            continue;
        }
        if trimmed.starts_with("<!--") {
            if !trimmed.contains("-->") {
                in_comment = true;
            }
            continue;
        }
        if trimmed.starts_with("```") {
            flush(&mut buffer, &section, &mut out);
            in_fence = !in_fence;
            continue;
        }
        if in_fence {
            continue;
        }
        if let Some(heading) = trimmed.strip_prefix('#') {
            flush(&mut buffer, &section, &mut out);
            section = heading.trim_start_matches('#').trim().to_string();
            continue;
        }
        if trimmed.is_empty() {
            flush(&mut buffer, &section, &mut out);
            continue;
        }
        buffer.push_str(line);
        buffer.push('\n');
        if buffer.chars().count() > 900 {
            flush(&mut buffer, &section, &mut out);
        }
    }
    flush(&mut buffer, &section, &mut out);
    out
}

fn split_long(text: &str) -> Vec<String> {
    let chars: Vec<char> = text.chars().collect();
    if chars.len() <= 1000 {
        return vec![text.to_string()];
    }
    let mut out = Vec::new();
    let mut start = 0;
    while start < chars.len() {
        let end = (start + 900).min(chars.len());
        let mut cut = end;
        if end < chars.len() {
            for index in (start + 500..end).rev() {
                if "。！？；\n".contains(chars[index]) {
                    cut = index + 1;
                    break;
                }
            }
        }
        let piece: String = chars[start..cut].iter().collect();
        if piece.trim().chars().count() >= 8 {
            out.push(piece.trim().to_string());
        }
        start = cut;
    }
    out
}

fn tags_mark_html(tags: &[String]) -> bool {
    tags.iter()
        .any(|tag| tag.trim().eq_ignore_ascii_case("格式/HTML"))
}

fn strip_frontmatter(body: &str) -> &str {
    let trimmed = body.trim_start();
    if !trimmed.starts_with("---") {
        return body;
    }
    let rest = &trimmed[3..];
    let Some(end) = rest.find("\n---") else {
        return body;
    };
    &rest[end + 4..]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tokenizes_chinese_bigrams_and_ascii_words() {
        let terms = tokenize("刘秀在昆阳使用 AI Agent");
        assert!(terms.iter().any(|term| term == "刘秀"));
        assert!(terms.iter().any(|term| term == "昆阳"));
        assert!(terms.iter().any(|term| term == "agent"));
        assert!(!terms.iter().any(|term| term == "什么"));
    }

    #[test]
    fn chunks_skip_frontmatter_and_html_fences() {
        let body = "---\n标题: 测试\n---\n\n# 第一节\n\n这是第一节的正文。\n\n```html\n<div>视觉块</div>\n```\n\n第二节没有标题。";
        let chunks = chunk_markdown(body);
        assert!(
            chunks
                .iter()
                .any(|(section, text)| section == "第一节" && text.contains("第一节的正文"))
        );
        assert!(chunks.iter().all(|(_, text)| !text.contains("视觉块")));
        assert!(
            chunks
                .iter()
                .any(|(_, text)| text.contains("第二节没有标题"))
        );
    }

    #[test]
    fn vector_math_round_trips_and_ranks_aligned_vectors() {
        let values = vec![0.25f32, -0.5, 1.0];
        assert_eq!(bytes_to_f32(&f32_to_bytes(&values)), values);
        assert!(cosine(&[1.0, 0.0], &[1.0, 0.0]) > 0.999);
        assert!(cosine(&[1.0, 0.0], &[0.0, 1.0]).abs() < 0.001);
        assert_eq!(cosine(&[1.0], &[1.0, 0.0]), -1.0);
    }

    #[test]
    fn html_note_tag_is_case_insensitive() {
        assert!(tags_mark_html(&["格式/HTML".into()]));
        assert!(tags_mark_html(&[" 格式/html ".into()]));
        assert!(!tags_mark_html(&["格式/HTML 笔记".into()]));
        assert!(!tags_mark_html(&["主题/RAG".into()]));
    }

    #[test]
    fn citation_validation_marks_unknown_ids() {
        let mut evidence = BTreeMap::new();
        evidence.insert(
            "S1".to_string(),
            ChatCitation {
                id: "S1".into(),
                note_id: "n1".into(),
                note_title: "测试".into(),
                date: String::new(),
                section: String::new(),
                quote: "证据".into(),
                kind: "note".into(),
                tags: Vec::new(),
            },
        );
        let (text, used, invalid) = validate_citations("甲[S1]，乙[S9]。", &evidence);
        assert_eq!(text, "甲[S1]，乙[?]。");
        assert_eq!(used.len(), 1);
        assert_eq!(invalid, 1);
    }
}
