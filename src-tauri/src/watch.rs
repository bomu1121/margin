//! Bilibili watch-later ("待看") host service.
//!
//! The workbench panel is only a view. Videos, folders and manual ordering
//! live in the app's SQLite database and travel with the normal sync engine.
//! Bilibili metadata is fetched by the host so the panel iframe needs no
//! cross-origin API access; covers are still loaded lazily from hdslb CDN.

use std::collections::{HashMap, HashSet};
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use futures_util::{StreamExt, stream};
use rusqlite::{Connection, OptionalExtension, params};
use serde_json::{Value, json};
use uuid::Uuid;

const MAX_URL_INPUT_CHARS: usize = 200_000;
const MAX_FOLDER_NAME_CHARS: usize = 40;
const BILI_VIEW_API: &str = "https://api.bilibili.com/x/web-interface/view";

const CATEGORIES: &[(&str, &[&str])] = &[
    (
        "游戏",
        &[
            "蓝色星原",
            "白银之城",
            "炉石",
            "逗鱼时刻",
            "游戏",
            "攻略",
            "开荒",
            "配队",
            "宠物",
            "强度榜",
            "原神",
            "崩坏",
            "星铁",
            "鸣潮",
            "绝区零",
            "王者",
            "英雄联盟",
            "lol",
            "中单",
            "抽卡",
            "养成",
            "副本",
            "通关",
            "实况",
        ],
    ),
    (
        "时事 · 社会",
        &[
            "时事",
            "社会",
            "政治",
            "经济",
            "金融",
            "股市",
            "a股",
            "股票",
            "政策",
            "国际",
            "战争",
            "美国",
            "法国",
            "出口",
            "裁员",
            "商业",
            "创业",
            "公司",
            "apec",
            "康有为",
            "公车上书",
            "历史",
        ],
    ),
    (
        "AI · 编程",
        &[
            "ai",
            "agent",
            "大模型",
            "deepseek",
            "claude",
            "codex",
            "openai",
            "gpt",
            "gemini",
            "提示词",
            "编程",
            "开发",
            "代码",
            "github",
            "开源",
            "前端",
            "后端",
            "软件",
            "算法",
            "模型",
            "推理",
            "harness",
            "skill",
            "mcp",
            "vibecoding",
            "antigravity",
            "comfyui",
            "langgraph",
            "fastapi",
            "架构",
            "程序员",
            "app",
        ],
    ),
    (
        "知识 · 科技",
        &[
            "科普",
            "知识",
            "物理",
            "数学",
            "科技",
            "芯片",
            "工程",
            "技术",
            "学习",
            "课程",
            "入门",
            "教程",
            "原理",
            "系统",
            "工具",
            "研究",
            "论文",
            "算力",
            "机器人",
            "vps",
            "服务器",
            "cloudflare",
            "tailscale",
            "windows",
            "数据库",
            "图谱",
        ],
    ),
    (
        "影视 · 娱乐",
        &[
            "电影",
            "影视",
            "动画",
            "动漫",
            "解说",
            "综艺",
            "音乐",
            "搞笑",
            "梗",
            "鬼畜",
            "娱乐",
            "一人之下",
            "说书",
            "播客",
        ],
    ),
    (
        "生活 · 美食",
        &[
            "减脂",
            "减肥",
            "美食",
            "做饭",
            "食谱",
            "健身",
            "生活",
            "旅行",
            "装修",
            "好物",
            "购物",
            "电竞房",
            "健康",
            "家常",
        ],
    ),
];
const OTHER_CATEGORY: &str = "其他";

const SCHEMA: &str = r#"
CREATE TABLE IF NOT EXISTS watch_folders (
  id TEXT PRIMARY KEY,
  name TEXT NOT NULL,
  sort_order INTEGER NOT NULL DEFAULT 0,
  created_at INTEGER NOT NULL,
  updated_at INTEGER NOT NULL
);

CREATE INDEX IF NOT EXISTS idx_watch_folders_order
  ON watch_folders(sort_order, created_at);

CREATE TABLE IF NOT EXISTS watch_videos (
  video_key TEXT PRIMARY KEY,
  bvid TEXT NOT NULL DEFAULT '',
  url TEXT NOT NULL,
  title TEXT NOT NULL,
  cover TEXT NOT NULL DEFAULT '',
  author TEXT NOT NULL DEFAULT '',
  duration INTEGER NOT NULL DEFAULT 0,
  views INTEGER NOT NULL DEFAULT 0,
  pubdate INTEGER NOT NULL DEFAULT 0,
  description TEXT NOT NULL DEFAULT '',
  source TEXT NOT NULL DEFAULT 'manual',
  folder_id TEXT NOT NULL DEFAULT '',
  watched INTEGER NOT NULL DEFAULT 0,
  sort_order INTEGER NOT NULL DEFAULT 0,
  added_at INTEGER NOT NULL,
  updated_at INTEGER NOT NULL,
  last_opened_at INTEGER NOT NULL DEFAULT 0
);

CREATE INDEX IF NOT EXISTS idx_watch_videos_order
  ON watch_videos(folder_id, sort_order, added_at DESC);
CREATE INDEX IF NOT EXISTS idx_watch_videos_last_opened
  ON watch_videos(last_opened_at DESC);
"#;

#[derive(Debug, Clone)]
struct VideoMeta {
    bvid: String,
    title: String,
    cover: String,
    author: String,
    duration: i64,
    views: i64,
    pubdate: i64,
    description: String,
}

struct ImportOutcome {
    added: usize,
    skipped: usize,
    meta_failed: usize,
}

pub struct WatchService {
    conn: Mutex<Connection>,
}

impl WatchService {
    pub fn open(db_path: &Path) -> Result<Self, String> {
        let conn = open_db(db_path)?;
        conn.execute_batch(SCHEMA).map_err(|error| error.to_string())?;
        Ok(Self {
            conn: Mutex::new(conn),
        })
    }

    pub async fn rpc(&self, method: &str, params: &Value) -> Result<Value, String> {
        match method {
            "state" => self.state(),
            "previewChromeTabs" => self.preview_chrome_tabs(),
            "importUrls" => self.import_urls(params).await,
            "importChromeTabs" => self.import_chrome_tabs(params).await,
            "createFolder" => self.create_folder(params),
            "renameFolder" => self.rename_folder(params),
            "deleteFolder" => self.delete_folder(params),
            "setFolder" => self.set_folder(params),
            "reorder" => self.reorder(params),
            "update" => self.update_video(params),
            "delete" => self.delete_videos(params),
            "autoClassify" => self.auto_classify(params),
            "open" => self.open_video(params).await,
            other => Err(format!("待看能力不支持方法：{other}")),
        }
    }

    fn state(&self) -> Result<Value, String> {
        let conn = lock(&self.conn)?;
        build_state(&conn)
    }

    fn preview_chrome_tabs(&self) -> Result<Value, String> {
        let (path, mut bvids) = read_chrome_session_bvids()?;
        bvids.reverse();
        let urls: Vec<String> = bvids
            .iter()
            .map(|bvid| format!("https://www.bilibili.com/video/{bvid}"))
            .collect();
        Ok(json!({
            "count": urls.len(),
            "urls": urls,
            "file": path.file_name().and_then(|name| name.to_str()).unwrap_or(""),
        }))
    }

    async fn import_urls(&self, params: &Value) -> Result<Value, String> {
        let folder_id = param_string(params, "folderId");
        let auto_classify = param_bool(params, "autoClassify");
        self.ensure_folder_exists(&folder_id)?;
        let inputs = collect_input_strings(params)?;
        let bvids = collect_bvids(&inputs);
        if bvids.is_empty() {
            return Err("没有识别到 B 站 BV 号或视频链接".into());
        }
        self.import_bvids(bvids, &folder_id, "manual", auto_classify)
            .await
    }

    async fn import_chrome_tabs(&self, params: &Value) -> Result<Value, String> {
        let folder_id = param_string(params, "folderId");
        let auto_classify = param_bool(params, "autoClassify");
        self.ensure_folder_exists(&folder_id)?;
        let (path, mut bvids) = read_chrome_session_bvids()?;
        if bvids.is_empty() {
            return Err("Chrome 会话里没有找到 B 站视频页".into());
        }
        // Session commands are written in opening order; newest tabs should
        // land at the top of the manual list.
        bvids.reverse();
        let found = bvids.len();
        let mut result = self
            .import_bvids(bvids, &folder_id, "chrome", auto_classify)
            .await?;
        if let Some(object) = result.as_object_mut() {
            object.insert("found".into(), json!(found));
            object.insert(
                "file".into(),
                json!(path
                    .file_name()
                    .and_then(|name| name.to_str())
                    .unwrap_or("")),
            );
        }
        Ok(result)
    }

    async fn import_bvids(
        &self,
        bvids: Vec<String>,
        folder_id: &str,
        source: &str,
        auto_classify: bool,
    ) -> Result<Value, String> {
        let mut unique = Vec::new();
        let mut seen = HashSet::new();
        for bvid in bvids {
            let key = bvid.to_ascii_lowercase();
            if seen.insert(key) {
                unique.push(bvid);
            }
        }
        let mut to_fetch = Vec::new();
        let mut skipped_before = 0usize;
        {
            let conn = lock(&self.conn)?;
            for bvid in unique {
                let exists: Option<String> = conn
                    .query_row(
                        "SELECT video_key FROM watch_videos WHERE lower(video_key) = ?1",
                        [bvid.to_ascii_lowercase()],
                        |row| row.get(0),
                    )
                    .optional()
                    .map_err(|error| error.to_string())?;
                if exists.is_some() {
                    skipped_before += 1;
                } else {
                    to_fetch.push(bvid);
                }
            }
        }
        if to_fetch.is_empty() {
            let conn = lock(&self.conn)?;
            return Ok(json!({
                "state": build_state(&conn)?,
                "added": 0,
                "skipped": skipped_before,
                "failed": 0,
            }));
        }
        let client = reqwest::Client::builder()
            .timeout(Duration::from_secs(15))
            .user_agent("Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36")
            .build()
            .map_err(|error| error.to_string())?;
        let mut fetched = stream::iter(to_fetch.into_iter().enumerate().map(|(index, bvid)| {
            let client = client.clone();
            async move {
                match fetch_meta_with_retry(&client, &bvid).await {
                    Ok(meta) => (index, bvid, Ok(meta)),
                    Err(error) => (index, bvid, Err(error)),
                }
            }
        }))
        .buffer_unordered(4)
        .collect::<Vec<_>>()
        .await;
        fetched.sort_by_key(|(index, _, _)| *index);
        let (outcome, state) = {
            let mut conn = lock(&self.conn)?;
            let tx = conn.transaction().map_err(|error| error.to_string())?;
            let mut min_sort: i64 = tx
                .query_row(
                    "SELECT COALESCE(MIN(sort_order), 0) FROM watch_videos",
                    [],
                    |row| row.get(0),
                )
                .map_err(|error| error.to_string())?;
            let now = now_ms();
            let mut outcome = ImportOutcome {
                added: 0,
                skipped: skipped_before,
                meta_failed: 0,
            };
            for (_index, bvid, result) in fetched {
                let lower_key = bvid.to_ascii_lowercase();
                let exists: Option<String> = tx
                    .query_row(
                        "SELECT video_key FROM watch_videos WHERE lower(video_key) = ?1",
                        [&lower_key],
                        |row| row.get(0),
                    )
                    .optional()
                    .map_err(|error| error.to_string())?;
                if exists.is_some() {
                    outcome.skipped += 1;
                    continue;
                }
                let (meta, meta_failed) = match result {
                    Ok(meta) => (meta, false),
                    Err(_) => (
                        VideoMeta {
                            bvid: bvid.clone(),
                            title: bvid.clone(),
                            cover: String::new(),
                            author: String::new(),
                            duration: 0,
                            views: 0,
                            pubdate: 0,
                            description: String::new(),
                        },
                        true,
                    ),
                };
                min_sort -= 1;
                if meta_failed {
                    outcome.meta_failed += 1;
                }
                tx.execute(
                    "INSERT INTO watch_videos(
                       video_key, bvid, url, title, cover, author, duration, views,
                       pubdate, description, source, folder_id, watched, sort_order,
                       added_at, updated_at, last_opened_at
                     ) VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12,0,?13,?14,?14,0)",
                    params![
                        meta.bvid,
                        meta.bvid,
                        format!("https://www.bilibili.com/video/{}", meta.bvid),
                        meta.title,
                        meta.cover,
                        meta.author,
                        meta.duration,
                        meta.views,
                        meta.pubdate,
                        meta.description,
                        source,
                        folder_id,
                        min_sort,
                        now,
                    ],
                )
                .map_err(|error| error.to_string())?;
                outcome.added += 1;
            }
            if auto_classify && folder_id.is_empty() {
                auto_classify_conn(&tx, false)?;
            }
            tx.commit().map_err(|error| error.to_string())?;
            let state = build_state(&conn)?;
            (outcome, state)
        };
        Ok(json!({
            "state": state,
            "added": outcome.added,
            "skipped": outcome.skipped,
            "failed": outcome.meta_failed,
        }))
    }

    fn create_folder(&self, params: &Value) -> Result<Value, String> {
        let name = clean_folder_name(&param_string(params, "name"))?;
        let conn = lock(&self.conn)?;
        if folder_name_exists(&conn, &name, None)? {
            return Err("已有同名收藏夹".into());
        }
        let now = now_ms();
        let sort_order: i64 = conn
            .query_row(
                "SELECT COALESCE(MAX(sort_order), 0) + 1 FROM watch_folders",
                [],
                |row| row.get(0),
            )
            .map_err(|error| error.to_string())?;
        let id = Uuid::new_v4().to_string();
        conn.execute(
            "INSERT INTO watch_folders(id, name, sort_order, created_at, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?4)",
            params![id, name, sort_order, now],
        )
        .map_err(|error| error.to_string())?;
        Ok(json!({ "state": build_state(&conn)?, "folderId": id }))
    }

    fn rename_folder(&self, params: &Value) -> Result<Value, String> {
        let id = param_string(params, "id");
        let name = clean_folder_name(&param_string(params, "name"))?;
        if id.is_empty() {
            return Err("缺少收藏夹 id".into());
        }
        let conn = lock(&self.conn)?;
        let exists: Option<String> = conn
            .query_row("SELECT id FROM watch_folders WHERE id = ?1", [&id], |row| {
                row.get(0)
            })
            .optional()
            .map_err(|error| error.to_string())?;
        if exists.is_none() {
            return Err("收藏夹不存在".into());
        }
        if folder_name_exists(&conn, &name, Some(&id))? {
            return Err("已有同名收藏夹".into());
        }
        conn.execute(
            "UPDATE watch_folders SET name = ?1, updated_at = ?2 WHERE id = ?3",
            params![name, now_ms(), id],
        )
        .map_err(|error| error.to_string())?;
        Ok(json!({ "state": build_state(&conn)? }))
    }

    fn delete_folder(&self, params: &Value) -> Result<Value, String> {
        let id = param_string(params, "id");
        if id.is_empty() {
            return Err("缺少收藏夹 id".into());
        }
        let mut conn = lock(&self.conn)?;
        let tx = conn.transaction().map_err(|error| error.to_string())?;
        let now = now_ms();
        tx.execute(
            "UPDATE watch_videos SET folder_id = '', updated_at = ?1 WHERE folder_id = ?2",
            params![now, id],
        )
        .map_err(|error| error.to_string())?;
        tx.execute("DELETE FROM watch_folders WHERE id = ?1", [&id])
            .map_err(|error| error.to_string())?;
        tx.commit().map_err(|error| error.to_string())?;
        Ok(json!({ "state": build_state(&conn)? }))
    }

    fn set_folder(&self, params: &Value) -> Result<Value, String> {
        let keys = param_string_array(params, "keys");
        let folder_id = param_string(params, "folderId");
        if keys.is_empty() {
            return Err("没有选择视频".into());
        }
        let mut conn = lock(&self.conn)?;
        let tx = conn.transaction().map_err(|error| error.to_string())?;
        if !folder_id.is_empty() {
            let exists: Option<String> = tx
                .query_row(
                    "SELECT id FROM watch_folders WHERE id = ?1",
                    [&folder_id],
                    |row| row.get(0),
                )
                .optional()
                .map_err(|error| error.to_string())?;
            if exists.is_none() {
                return Err("目标收藏夹不存在".into());
            }
        }
        let mut next: i64 = tx
            .query_row(
                "SELECT COALESCE(MAX(sort_order), 0) + 1 FROM watch_videos WHERE folder_id = ?1",
                [&folder_id],
                |row| row.get(0),
            )
            .map_err(|error| error.to_string())?;
        let now = now_ms();
        for key in keys {
            let changed = tx
                .execute(
                    "UPDATE watch_videos
                     SET folder_id = ?1, sort_order = ?2, updated_at = ?3
                     WHERE video_key = ?4",
                    params![folder_id, next, now, key],
                )
                .map_err(|error| error.to_string())?;
            if changed > 0 {
                next += 1;
            }
        }
        tx.commit().map_err(|error| error.to_string())?;
        Ok(json!({ "state": build_state(&conn)? }))
    }

    fn reorder(&self, params: &Value) -> Result<Value, String> {
        let keys = param_string_array(params, "keys");
        if keys.is_empty() {
            return Err("没有收到排序列表".into());
        }
        let mut conn = lock(&self.conn)?;
        let tx = conn.transaction().map_err(|error| error.to_string())?;
        let now = now_ms();
        for (index, key) in keys.iter().enumerate() {
            tx.execute(
                "UPDATE watch_videos SET sort_order = ?1, updated_at = ?2 WHERE video_key = ?3",
                params![index as i64, now, key],
            )
            .map_err(|error| error.to_string())?;
        }
        tx.commit().map_err(|error| error.to_string())?;
        Ok(json!({ "state": build_state(&conn)? }))
    }

    fn update_video(&self, params: &Value) -> Result<Value, String> {
        let key = param_string(params, "key");
        if key.is_empty() {
            return Err("缺少视频 key".into());
        }
        let conn = lock(&self.conn)?;
        let exists: Option<String> = conn
            .query_row(
                "SELECT video_key FROM watch_videos WHERE video_key = ?1",
                [&key],
                |row| row.get(0),
            )
            .optional()
            .map_err(|error| error.to_string())?;
        if exists.is_none() {
            return Err("视频不在待看列表中".into());
        }
        let now = now_ms();
        if let Some(title) = params.get("title").and_then(Value::as_str) {
            let title = title.trim().chars().take(200).collect::<String>();
            if title.is_empty() {
                return Err("标题不能为空".into());
            }
            conn.execute(
                "UPDATE watch_videos SET title = ?1, updated_at = ?2 WHERE video_key = ?3",
                params![title, now, key],
            )
            .map_err(|error| error.to_string())?;
        }
        if let Some(watched) = params.get("watched").and_then(Value::as_bool) {
            conn.execute(
                "UPDATE watch_videos SET watched = ?1, updated_at = ?2 WHERE video_key = ?3",
                params![if watched { 1 } else { 0 }, now, key],
            )
            .map_err(|error| error.to_string())?;
        }
        Ok(json!({ "state": build_state(&conn)? }))
    }

    fn delete_videos(&self, params: &Value) -> Result<Value, String> {
        let keys = param_string_array(params, "keys");
        if keys.is_empty() {
            return Err("没有选择视频".into());
        }
        let mut conn = lock(&self.conn)?;
        let tx = conn.transaction().map_err(|error| error.to_string())?;
        for key in keys {
            tx.execute("DELETE FROM watch_videos WHERE video_key = ?1", [&key])
                .map_err(|error| error.to_string())?;
        }
        tx.commit().map_err(|error| error.to_string())?;
        Ok(json!({ "state": build_state(&conn)? }))
    }

    fn auto_classify(&self, params: &Value) -> Result<Value, String> {
        let reclassify_all = param_bool(params, "reclassifyAll");
        let mut conn = lock(&self.conn)?;
        let tx = conn.transaction().map_err(|error| error.to_string())?;
        let (moved, folders_created) = auto_classify_conn(&tx, reclassify_all)?;
        tx.commit().map_err(|error| error.to_string())?;
        Ok(json!({
            "state": build_state(&conn)?,
            "moved": moved,
            "foldersCreated": folders_created,
        }))
    }

    async fn open_video(&self, params: &Value) -> Result<Value, String> {
        let key = param_string(params, "key");
        if key.is_empty() {
            return Err("缺少视频 key".into());
        }
        let url: String = {
            let conn = lock(&self.conn)?;
            conn.query_row(
                "SELECT url FROM watch_videos WHERE video_key = ?1",
                [&key],
                |row| row.get(0),
            )
            .optional()
            .map_err(|error| error.to_string())?
            .ok_or_else(|| "视频不在待看列表中".to_string())?
        };
        crate::open_external_url(url)?;
        let conn = lock(&self.conn)?;
        conn.execute(
            "UPDATE watch_videos SET last_opened_at = ?1, updated_at = ?1 WHERE video_key = ?2",
            params![now_ms(), key],
        )
        .map_err(|error| error.to_string())?;
        Ok(json!({ "state": build_state(&conn)?, "opened": true }))
    }

    fn ensure_folder_exists(&self, folder_id: &str) -> Result<(), String> {
        if folder_id.is_empty() {
            return Ok(());
        }
        let conn = lock(&self.conn)?;
        let exists: Option<String> = conn
            .query_row(
                "SELECT id FROM watch_folders WHERE id = ?1",
                [folder_id],
                |row| row.get(0),
            )
            .optional()
            .map_err(|error| error.to_string())?;
        if exists.is_none() {
            return Err("目标收藏夹不存在".into());
        }
        Ok(())
    }
}

fn open_db(path: &Path) -> Result<Connection, String> {
    let conn = Connection::open(path).map_err(|error| error.to_string())?;
    conn.execute_batch(
        "PRAGMA journal_mode = WAL;
         PRAGMA synchronous = NORMAL;
         PRAGMA busy_timeout = 30000;",
    )
    .map_err(|error| error.to_string())?;
    Ok(conn)
}

fn lock(conn: &Mutex<Connection>) -> Result<std::sync::MutexGuard<'_, Connection>, String> {
    conn.lock().map_err(|_| "待看数据库暂时不可用".to_string())
}

fn now_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|value| value.as_millis() as i64)
        .unwrap_or(0)
}

fn build_state(conn: &Connection) -> Result<Value, String> {
    let mut folder_stmt = conn
        .prepare(
            "SELECT f.id, f.name, f.sort_order, f.created_at, f.updated_at,
                    (SELECT COUNT(*) FROM watch_videos v WHERE v.folder_id = f.id)
             FROM watch_folders f
             ORDER BY f.sort_order ASC, f.created_at ASC, f.name ASC",
        )
        .map_err(|error| error.to_string())?;
    let folders = folder_stmt
        .query_map([], |row| {
            Ok(json!({
                "id": row.get::<_, String>(0)?,
                "name": row.get::<_, String>(1)?,
                "sortOrder": row.get::<_, i64>(2)?,
                "createdAt": row.get::<_, i64>(3)?,
                "updatedAt": row.get::<_, i64>(4)?,
                "videoCount": row.get::<_, i64>(5)?,
            }))
        })
        .map_err(|error| error.to_string())?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|error| error.to_string())?;

    let mut video_stmt = conn
        .prepare(
            "SELECT video_key, bvid, url, title, cover, author, duration, views,
                    pubdate, description, source, folder_id, watched, sort_order,
                    added_at, updated_at, last_opened_at
             FROM watch_videos
             ORDER BY sort_order ASC, added_at DESC, video_key ASC",
        )
        .map_err(|error| error.to_string())?;
    let videos = video_stmt
        .query_map([], |row| {
            Ok(json!({
                "key": row.get::<_, String>(0)?,
                "bvid": row.get::<_, String>(1)?,
                "url": row.get::<_, String>(2)?,
                "title": row.get::<_, String>(3)?,
                "cover": row.get::<_, String>(4)?,
                "author": row.get::<_, String>(5)?,
                "duration": row.get::<_, i64>(6)?,
                "views": row.get::<_, i64>(7)?,
                "pubdate": row.get::<_, i64>(8)?,
                "description": row.get::<_, String>(9)?,
                "source": row.get::<_, String>(10)?,
                "folderId": row.get::<_, String>(11)?,
                "watched": row.get::<_, i64>(12)? != 0,
                "sortOrder": row.get::<_, i64>(13)?,
                "addedAt": row.get::<_, i64>(14)?,
                "updatedAt": row.get::<_, i64>(15)?,
                "lastOpenedAt": row.get::<_, i64>(16)?,
            }))
        })
        .map_err(|error| error.to_string())?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|error| error.to_string())?;

    Ok(json!({ "videos": videos, "folders": folders }))
}

fn param_string(params: &Value, key: &str) -> String {
    params
        .get(key)
        .and_then(Value::as_str)
        .unwrap_or("")
        .trim()
        .to_string()
}

fn param_bool(params: &Value, key: &str) -> bool {
    params.get(key).and_then(Value::as_bool).unwrap_or(false)
}

fn param_string_array(params: &Value, key: &str) -> Vec<String> {
    params
        .get(key)
        .and_then(Value::as_array)
        .map(|items| {
            items
                .iter()
                .filter_map(Value::as_str)
                .map(str::trim)
                .filter(|value| !value.is_empty())
                .map(str::to_string)
                .collect()
        })
        .unwrap_or_default()
}

fn collect_input_strings(params: &Value) -> Result<Vec<String>, String> {
    let mut out = Vec::new();
    if let Some(items) = params.get("urls").and_then(Value::as_array) {
        for item in items {
            if let Some(text) = item.as_str() {
                out.push(text.to_string());
            }
        }
    }
    if let Some(text) = params.get("text").and_then(Value::as_str) {
        out.push(text.to_string());
    }
    let total: usize = out.iter().map(|text| text.chars().count()).sum();
    if total > MAX_URL_INPUT_CHARS {
        return Err("导入文本过长".into());
    }
    Ok(out)
}

fn collect_bvids(inputs: &[String]) -> Vec<String> {
    let mut seen = HashSet::new();
    let mut out = Vec::new();
    for input in inputs {
        for bvid in extract_bvids(input) {
            let key = bvid.to_ascii_lowercase();
            if seen.insert(key) {
                out.push(bvid);
            }
        }
    }
    out
}

fn extract_bvids(text: &str) -> Vec<String> {
    let bytes = text.as_bytes();
    let mut out = Vec::new();
    let mut index = 0usize;
    while index + 12 <= bytes.len() {
        if matches!(bytes[index], b'B' | b'b')
            && matches!(bytes[index + 1], b'V' | b'v')
            && bytes[index + 2..index + 12]
                .iter()
                .all(u8::is_ascii_alphanumeric)
        {
            let suffix = &text[index + 2..index + 12];
            out.push(format!("BV{suffix}"));
            index += 12;
        } else {
            index += 1;
        }
    }
    out
}

fn clean_folder_name(name: &str) -> Result<String, String> {
    let name = name.trim();
    let count = name.chars().count();
    if count == 0 {
        return Err("收藏夹名称不能为空".into());
    }
    if count > MAX_FOLDER_NAME_CHARS {
        return Err(format!("收藏夹名称最多 {MAX_FOLDER_NAME_CHARS} 个字符"));
    }
    Ok(name.to_string())
}

fn folder_name_exists(
    conn: &Connection,
    name: &str,
    exclude_id: Option<&str>,
) -> Result<bool, String> {
    let found: Option<String> = match exclude_id {
        Some(id) => conn
            .query_row(
                "SELECT id FROM watch_folders WHERE lower(name) = lower(?1) AND id != ?2",
                params![name, id],
                |row| row.get(0),
            )
            .optional()
            .map_err(|error| error.to_string())?,
        None => conn
            .query_row(
                "SELECT id FROM watch_folders WHERE lower(name) = lower(?1)",
                [name],
                |row| row.get(0),
            )
            .optional()
            .map_err(|error| error.to_string())?,
    };
    Ok(found.is_some())
}

async fn fetch_meta_with_retry(
    client: &reqwest::Client,
    bvid: &str,
) -> Result<VideoMeta, String> {
    let mut last_error = String::new();
    for attempt in 0..3 {
        match fetch_meta_once(client, bvid).await {
            Ok(meta) => return Ok(meta),
            Err(error) => {
                last_error = error;
                if attempt < 2 {
                    tokio::time::sleep(Duration::from_millis(350 * (attempt + 1) as u64)).await;
                }
            }
        }
    }
    Err(last_error)
}

async fn fetch_meta_once(client: &reqwest::Client, bvid: &str) -> Result<VideoMeta, String> {
    let response = client
        .get(BILI_VIEW_API)
        .query(&[("bvid", bvid)])
        .header("Referer", "https://www.bilibili.com/")
        .header("Accept", "application/json, text/plain, */*")
        .send()
        .await
        .map_err(|error| error.to_string())?;
    if !response.status().is_success() {
        return Err(format!("B 站接口 HTTP {}", response.status()));
    }
    let payload: Value = response.json().await.map_err(|error| error.to_string())?;
    let code = payload.get("code").and_then(Value::as_i64).unwrap_or(-1);
    if code != 0 {
        let message = payload
            .get("message")
            .and_then(Value::as_str)
            .unwrap_or("未知错误");
        return Err(format!("B 站接口 {code}：{message}"));
    }
    let data = payload
        .get("data")
        .ok_or_else(|| "B 站接口缺少 data".to_string())?;
    let returned_bvid = data
        .get("bvid")
        .and_then(Value::as_str)
        .filter(|value| !value.is_empty())
        .unwrap_or(bvid);
    let title = data
        .get("title")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .unwrap_or(returned_bvid);
    let cover = data
        .get("pic")
        .and_then(Value::as_str)
        .map(normalize_cover)
        .unwrap_or_default();
    let author = data
        .get("owner")
        .and_then(|owner| owner.get("name"))
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string();
    let duration = data.get("duration").and_then(Value::as_i64).unwrap_or(0);
    let views = data
        .get("stat")
        .and_then(|stat| stat.get("view"))
        .and_then(Value::as_i64)
        .unwrap_or(0);
    let pubdate = data.get("pubdate").and_then(Value::as_i64).unwrap_or(0);
    let description = data
        .get("desc")
        .and_then(Value::as_str)
        .unwrap_or("")
        .chars()
        .take(1000)
        .collect::<String>();
    Ok(VideoMeta {
        bvid: returned_bvid.to_string(),
        title: title.chars().take(200).collect(),
        cover,
        author,
        duration,
        views,
        pubdate,
        description,
    })
}

fn normalize_cover(raw: &str) -> String {
    let mut base = raw.trim().to_string();
    if base.is_empty() {
        return String::new();
    }
    if let Some(rest) = base.strip_prefix("//") {
        base = format!("https://{rest}");
    } else if let Some(rest) = base.strip_prefix("http://") {
        base = format!("https://{rest}");
    }
    if !base.contains('@') {
        base.push_str("@480w_270h_1c.webp");
    }
    base
}

fn auto_classify_conn(conn: &Connection, reclassify_all: bool) -> Result<(usize, usize), String> {
    let mut stmt = conn
        .prepare(
            "SELECT video_key, title, author, description, folder_id
             FROM watch_videos ORDER BY sort_order ASC, added_at DESC",
        )
        .map_err(|error| error.to_string())?;
    let rows = stmt
        .query_map([], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, String>(2)?,
                row.get::<_, String>(3)?,
                row.get::<_, String>(4)?,
            ))
        })
        .map_err(|error| error.to_string())?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|error| error.to_string())?;
    drop(stmt);

    let mut folders: HashMap<String, String> = HashMap::new();
    {
        let mut folder_stmt = conn
            .prepare("SELECT id, name FROM watch_folders")
            .map_err(|error| error.to_string())?;
        let existing = folder_stmt
            .query_map([], |row| {
                Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
            })
            .map_err(|error| error.to_string())?
            .collect::<Result<Vec<_>, _>>()
            .map_err(|error| error.to_string())?;
        for (id, name) in existing {
            folders.insert(name.to_lowercase(), id);
        }
    }

    let now = now_ms();
    let mut moved = 0usize;
    let mut folders_created = 0usize;
    for (key, title, author, description, current_folder) in rows {
        if !reclassify_all && !current_folder.is_empty() {
            continue;
        }
        let category = classify_video(&title, &author, &description);
        let folder_id = if let Some(id) = folders.get(&category.to_lowercase()) {
            id.clone()
        } else {
            let id = Uuid::new_v4().to_string();
            let sort_order = category_sort_order(category);
            conn.execute(
                "INSERT INTO watch_folders(id, name, sort_order, created_at, updated_at)
                 VALUES (?1, ?2, ?3, ?4, ?4)",
                params![id, category, sort_order, now],
            )
            .map_err(|error| error.to_string())?;
            folders.insert(category.to_lowercase(), id.clone());
            folders_created += 1;
            id
        };
        if current_folder != folder_id {
            conn.execute(
                "UPDATE watch_videos SET folder_id = ?1, updated_at = ?2 WHERE video_key = ?3",
                params![folder_id, now, key],
            )
            .map_err(|error| error.to_string())?;
            moved += 1;
        }
    }
    Ok((moved, folders_created))
}

fn category_sort_order(category: &str) -> i64 {
    CATEGORIES
        .iter()
        .position(|(name, _)| *name == category)
        .map(|index| index as i64)
        .unwrap_or(CATEGORIES.len() as i64)
}

fn classify_video(title: &str, author: &str, description: &str) -> &'static str {
    let raw = format!("{title} {author} {description}");
    let haystack = raw.to_ascii_lowercase();
    let tokens: HashSet<&str> = haystack
        .split(|character: char| !character.is_ascii_alphanumeric())
        .filter(|token| !token.is_empty())
        .collect();
    for (category, keywords) in CATEGORIES {
        if keywords
            .iter()
            .any(|keyword| matches_keyword(&haystack, &tokens, keyword))
        {
            return category;
        }
    }
    OTHER_CATEGORY
}

fn matches_keyword(haystack: &str, tokens: &HashSet<&str>, keyword: &str) -> bool {
    if keyword.is_ascii() {
        let lower = keyword.to_ascii_lowercase();
        let compact = lower
            .chars()
            .all(|character| character.is_ascii_alphanumeric());
        if compact && lower.len() <= 4 {
            tokens.contains(lower.as_str())
        } else {
            haystack.contains(&lower)
        }
    } else {
        haystack.contains(keyword)
    }
}

fn read_chrome_session_bvids() -> Result<(PathBuf, Vec<String>), String> {
    let candidates = chrome_session_candidates();
    for path in candidates {
        let Ok(bytes) = fs::read(&path) else {
            continue;
        };
        if bytes.is_empty() {
            continue;
        }
        let text = String::from_utf8_lossy(&bytes);
        let mut seen = HashSet::new();
        let mut bvids = Vec::new();
        for bvid in extract_session_bvids(&text) {
            if seen.insert(bvid.to_ascii_lowercase()) {
                bvids.push(bvid);
            }
        }
        if !bvids.is_empty() {
            return Ok((path, bvids));
        }
    }
    Err("未找到可读取的 Chrome 会话文件；请确认 Chrome 已打开过 B 站视频页".into())
}

fn chrome_session_candidates() -> Vec<PathBuf> {
    let mut roots = Vec::new();
    if let Ok(local) = env::var("LOCALAPPDATA") {
        roots.push(PathBuf::from(local).join("Google").join("Chrome").join("User Data"));
    }
    if let Ok(home) = env::var("USERPROFILE") {
        roots.push(
            PathBuf::from(home)
                .join("AppData")
                .join("Local")
                .join("Google")
                .join("Chrome")
                .join("User Data"),
        );
    }
    let mut candidates: Vec<(SystemTime, PathBuf)> = Vec::new();
    let mut seen_paths = HashSet::new();
    for root in roots {
        let Ok(entries) = fs::read_dir(&root) else {
            continue;
        };
        for entry in entries.flatten() {
            let profile = entry.path();
            let Some(name) = profile.file_name().and_then(|value| value.to_str()) else {
                continue;
            };
            if name != "Default" && !name.starts_with("Profile ") {
                continue;
            }
            let sessions = profile.join("Sessions");
            let Ok(files) = fs::read_dir(&sessions) else {
                continue;
            };
            for file in files.flatten() {
                let path = file.path();
                let Some(file_name) = path.file_name().and_then(|value| value.to_str()) else {
                    continue;
                };
                if file_name != "Current Session"
                    && file_name != "Last Session"
                    && !file_name.starts_with("Session_")
                {
                    continue;
                }
                if !seen_paths.insert(path.clone()) {
                    continue;
                }
                let Ok(meta) = file.metadata() else {
                    continue;
                };
                if meta.len() == 0 || !meta.is_file() {
                    continue;
                }
                candidates.push((
                    meta.modified().unwrap_or(SystemTime::UNIX_EPOCH),
                    path,
                ));
            }
        }
    }
    candidates.sort_by(|left, right| right.0.cmp(&left.0));
    candidates.into_iter().map(|(_, path)| path).collect()
}

fn extract_session_bvids(text: &str) -> Vec<String> {
    let lower = text.to_ascii_lowercase();
    let needle = "bilibili.com/video/bv";
    let lower_bytes = lower.as_bytes();
    let text_bytes = text.as_bytes();
    let mut out = Vec::new();
    let mut cursor = 0usize;
    while let Some(relative) = lower[cursor..].find(needle) {
        let start = cursor + relative + needle.len();
        if start + 10 > lower_bytes.len() {
            break;
        }
        if lower_bytes[start..start + 10]
            .iter()
            .all(u8::is_ascii_alphanumeric)
        {
            let suffix = &text_bytes[start..start + 10];
            out.push(format!("BV{}", String::from_utf8_lossy(suffix)));
        }
        cursor = start + 1;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_service() -> WatchService {
        let dir = env::temp_dir().join(format!("yebian-watch-test-{}", Uuid::new_v4()));
        fs::create_dir_all(&dir).unwrap();
        WatchService::open(&dir.join("test.sqlite")).unwrap()
    }

    #[test]
    fn extracts_bvids_from_links_and_share_text() {
        let ids = collect_bvids(&[
            "https://www.bilibili.com/video/BV1FoS4zXE2p/?spm_id_from=333".to_string(),
            "【标题】 BV1FoS4zXE2p 分享".to_string(),
            "另一个 https://www.bilibili.com/video/bv18XUQzBEk8".to_string(),
        ]);
        assert_eq!(ids, vec!["BV1FoS4zXE2p", "BV18XUQzBEk8"]);
    }

    #[test]
    fn extracts_bvids_from_session_bytes() {
        let raw = b"\x10\x00\x00\x00https://www.bilibili.com/video/BV1FoS4zXE2p/?x=1\x00https://www.bilibili.com/video/BV18XUQzBEk8";
        let text = String::from_utf8_lossy(raw);
        let ids = extract_session_bvids(&text);
        assert_eq!(ids, vec!["BV1FoS4zXE2p", "BV18XUQzBEk8"]);
    }

    #[test]
    fn classifies_common_titles() {
        assert_eq!(classify_video("【蓝色星原】毕业宠物攻略", "永办", ""), "游戏");
        assert_eq!(classify_video("DeepSeek 装 29 个 Skill", "马丁", ""), "AI · 编程");
        assert_eq!(classify_video("生活化减脂！吃得干净真的会瘦", "阿力", ""), "生活 · 美食");
        assert_eq!(classify_video("APEC 全球新秩序", "寒清关下说书人", ""), "时事 · 社会");
        assert_eq!(classify_video("一个本地优先的知识工作台", "苏小小孟", "白板、AI"), "AI · 编程");
        assert_eq!(classify_video("完全无关的标题", "路人", ""), "其他");
    }

    #[test]
    fn folder_order_and_state_round_trip() {
        let service = test_service();
        service
            .create_folder(&json!({"name": "稍后精读"}))
            .unwrap();
        let conn = lock(&service.conn).unwrap();
        let now = now_ms();
        for (key, sort) in [("BV1FoS4zXE2p", 2), ("BV18XUQzBEk8", 1)] {
            conn.execute(
                "INSERT INTO watch_videos(
                   video_key, bvid, url, title, source, sort_order, added_at, updated_at
                 ) VALUES (?1, ?1, ?2, ?3, 'test', ?4, ?5, ?5)",
                params![
                    key,
                    format!("https://www.bilibili.com/video/{key}"),
                    key,
                    sort,
                    now
                ],
            )
            .unwrap();
        }
        drop(conn);
        let state = service
            .set_folder(&json!({"keys": ["BV18XUQzBEk8"], "folderId": ""}))
            .unwrap();
        let folder_id = state["state"]["folders"][0]["id"].as_str().unwrap().to_string();
        let state = service
            .set_folder(&json!({"keys": ["BV18XUQzBEk8"], "folderId": folder_id}))
            .unwrap();
        assert_eq!(state["state"]["folders"][0]["videoCount"], 1);
        let reordered = service
            .reorder(&json!({"keys": ["BV18XUQzBEk8", "BV1FoS4zXE2p"]}))
            .unwrap();
        assert_eq!(reordered["state"]["videos"][0]["key"], "BV18XUQzBEk8");
        let deleted = service
            .delete_folder(&json!({"id": folder_id}))
            .unwrap();
        assert_eq!(deleted["state"]["folders"].as_array().unwrap().len(), 0);
        assert_eq!(deleted["state"]["videos"][0]["folderId"], "");
    }

    #[test]
    fn auto_classify_only_moves_unfiled_by_default() {
        let service = test_service();
        let manual = service
            .create_folder(&json!({"name": "手动收藏夹"}))
            .unwrap();
        let manual_id = manual["folderId"].as_str().unwrap().to_string();
        let conn = lock(&service.conn).unwrap();
        let now = now_ms();
        conn.execute(
            "INSERT INTO watch_videos(
               video_key, bvid, url, title, source, folder_id, sort_order, added_at, updated_at
             ) VALUES (?1, ?1, ?2, ?3, 'test', ?4, 0, ?5, ?5)",
            params![
                "BV1FoS4zXE2p",
                "https://www.bilibili.com/video/BV1FoS4zXE2p",
                "【蓝色星原】毕业宠物攻略",
                manual_id,
                now
            ],
        )
        .unwrap();
        conn.execute(
            "INSERT INTO watch_videos(
               video_key, bvid, url, title, source, folder_id, sort_order, added_at, updated_at
             ) VALUES (?1, ?1, ?2, ?3, 'test', '', 1, ?4, ?4)",
            params![
                "BV18XUQzBEk8",
                "https://www.bilibili.com/video/BV18XUQzBEk8",
                "DeepSeek 装 29 个 Skill",
                now
            ],
        )
        .unwrap();
        drop(conn);
        let result = service.auto_classify(&json!({"reclassifyAll": false})).unwrap();
        assert_eq!(result["moved"], 1);
        let state = result["state"].clone();
        let videos = state["videos"].as_array().unwrap();
        let manual_video = videos
            .iter()
            .find(|item| item["key"] == "BV1FoS4zXE2p")
            .unwrap();
        assert_eq!(manual_video["folderId"], manual_id);
        let ai_video = videos
            .iter()
            .find(|item| item["key"] == "BV18XUQzBEk8")
            .unwrap();
        assert_ne!(ai_video["folderId"], manual_id);
    }
}
