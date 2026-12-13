use std::collections::HashMap;

use base64::{engine::general_purpose::STANDARD as BASE64, Engine as _};
use chrono::{Duration as ChronoDuration, Utc};
use rusqlite::{params, params_from_iter, OptionalExtension, Row};
use serde_json::{json, Map, Value};

use super::media::{self, hash_distance};
use super::*;

type GfResult<T> = Result<T, String>;

const DEFAULT_DRAFT_SETTINGS: [i64; 2] = [800, 1800];
const DEFAULT_BATCH_GAP: [i64; 2] = [45_000, 90_000];
const DEFAULT_TEXT_DELAY: [i64; 2] = [500, 1_200];
const DEFAULT_ITEM_DELAY: [i64; 2] = [800, 1_800];
const HARVEST_HASH_DISTANCE: u32 = 8;

fn json_error(error: impl std::fmt::Display) -> String {
    error.to_string()
}

fn row_string(row: &Row<'_>, name: &str) -> String {
    row.get::<_, Option<String>>(name)
        .ok()
        .flatten()
        .unwrap_or_default()
}

fn row_optional_string(row: &Row<'_>, name: &str) -> Value {
    match row.get::<_, Option<String>>(name) {
        Ok(Some(value)) => Value::String(value),
        _ => Value::Null,
    }
}

fn row_i64(row: &Row<'_>, name: &str, default: i64) -> i64 {
    row.get::<_, Option<i64>>(name)
        .ok()
        .flatten()
        .unwrap_or(default)
}

impl Store {
    // ------------------------------------------------------------------ assets / clips
    fn asset_public(&self, row: &Row<'_>) -> GfResult<Value> {
        Ok(json!({
            "id": row_string(row, "id"),
            "original_name": row_string(row, "original_name"),
            "mime": row_string(row, "mime"),
            "size": row_i64(row, "size", 0),
            "width": row.get::<_, Option<i64>>("width").ok().flatten(),
            "height": row.get::<_, Option<i64>>("height").ok().flatten(),
            "sha256": row_string(row, "sha256"),
            "content_hash": row_string(row, "content_hash"),
            "created_at": row_string(row, "created_at"),
        }))
    }

    fn get_asset_row(&self, asset_id: &str) -> GfResult<Option<Value>> {
        let connection = self.conn()?;
        let mut statement = connection
            .prepare("SELECT * FROM assets WHERE id = ?1")
            .map_err(json_error)?;
        let mut rows = statement.query([asset_id]).map_err(json_error)?;
        let Some(row) = rows.next().map_err(json_error)? else {
            return Ok(None);
        };
        Ok(Some(self.asset_public(row)?))
    }

    fn create_asset(&self, saved: &media::SavedImage, id: &str) -> GfResult<Value> {
        let connection = self.conn()?;
        connection
            .execute(
                "INSERT INTO assets
                    (id, filename, original_name, mime, size, width, height, sha256,
                     content_hash, created_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
                params![
                    id,
                    saved.filename,
                    saved.original_name,
                    saved.mime,
                    saved.size,
                    saved.width,
                    saved.height,
                    saved.sha256,
                    saved.content_hash,
                    now_iso()
                ],
            )
            .map_err(json_error)?;
        self.get_asset_row(id)?
            .ok_or_else(|| "图片写入失败".to_string())
    }

    pub fn add_text_clip(&self, text: &str, source: &str) -> GfResult<Value> {
        let clean = text.trim();
        if clean.is_empty() {
            return Err("文本不能为空".into());
        }
        if clean.chars().count() > MAX_CLIP_TEXT {
            return Err(format!("文本最多 {MAX_CLIP_TEXT} 个字符"));
        }
        let clip_id = new_id("clip");
        let connection = self.conn()?;
        connection
            .execute(
                "INSERT INTO clips (id, kind, text, source, created_at)
                 VALUES (?1, 'text', ?2, ?3, ?4)",
                params![clip_id, clean, source, now_iso()],
            )
            .map_err(json_error)?;
        self.get_clip(&clip_id)?
            .ok_or_else(|| "素材写入失败".to_string())
    }

    pub fn add_image_clip(&self, params_value: &Value) -> GfResult<Value> {
        let name = p_str(params_value, "name");
        let data = p_str(params_value, "data");
        if data.len() > (MAX_UPLOAD_BYTES * 2) {
            return Err("图片编码后超过大小限制".into());
        }
        let bytes = BASE64
            .decode(data.as_bytes())
            .map_err(|_| "图片数据不是有效的 base64".to_string())?;
        let asset_id = new_id("asset");
        let saved = media::save_image(
            &bytes,
            &name,
            &self.asset_dir,
            &self.thumb_dir,
            &asset_id,
            MAX_UPLOAD_BYTES,
        )?;
        let asset = self.create_asset(&saved, &asset_id)?;
        let clip_id = new_id("clip");
        let source = {
            let value = p_str(params_value, "source");
            if value.is_empty() {
                "manual".to_string()
            } else {
                value
            }
        };
        let connection = self.conn()?;
        connection
            .execute(
                "INSERT INTO clips (id, kind, asset_id, source, created_at)
                 VALUES (?1, 'image', ?2, ?3, ?4)",
                params![clip_id, asset_id, source, now_iso()],
            )
            .map_err(json_error)?;
        let mut clip = self
            .get_clip(&clip_id)?
            .ok_or_else(|| "素材写入失败".to_string())?;
        clip["asset"] = asset;
        Ok(clip)
    }

    fn find_asset_by_content_hash(&self, content_hash: &str) -> GfResult<Option<Value>> {
        if content_hash.is_empty() {
            return Ok(None);
        }
        let connection = self.conn()?;
        let mut statement = connection
            .prepare(
                "SELECT * FROM assets WHERE content_hash != ''
                 ORDER BY created_at DESC LIMIT 800",
            )
            .map_err(json_error)?;
        let mut rows = statement.query([]).map_err(json_error)?;
        let mut best: Option<(u32, Value)> = None;
        while let Some(row) = rows.next().map_err(json_error)? {
            let distance = hash_distance(content_hash, &row_string(row, "content_hash"));
            if distance <= HARVEST_HASH_DISTANCE
                && best.as_ref().map(|item| distance < item.0).unwrap_or(true)
            {
                best = Some((distance, self.asset_public(row)?));
            }
        }
        Ok(best.map(|(_, asset)| asset))
    }

    pub fn store_uploaded_image(&self, data: &[u8], original_name: &str) -> GfResult<Value> {
        let asset_id = new_id("asset");
        let saved = media::save_image(
            data,
            original_name,
            &self.asset_dir,
            &self.thumb_dir,
            &asset_id,
            MAX_UPLOAD_BYTES,
        )?;
        if let Some(existing) = self.find_asset_by_content_hash(&saved.content_hash)? {
            let _ = std::fs::remove_file(self.asset_dir.join(&saved.filename));
            let _ = std::fs::remove_file(self.thumb_dir.join(format!("{asset_id}.jpg")));
            return Ok(existing);
        }
        self.create_asset(&saved, &asset_id)
    }

    pub fn add_image_clips(&self, params_value: &Value) -> GfResult<Value> {
        let files = p_array(params_value, "files");
        if files.is_empty() {
            return Err("没有收到图片".into());
        }
        if files.len() > MAX_IMAGE_BATCH {
            return Err(format!("一次最多接收 {MAX_IMAGE_BATCH} 张图片"));
        }
        let mut items = Vec::with_capacity(files.len());
        for file in files {
            items.push(self.add_image_clip(&file)?);
        }
        Ok(json!({ "items": items }))
    }

    fn clip_public(&self, row: &Row<'_>) -> GfResult<Value> {
        let asset_id = row_string(row, "asset_id");
        let asset = if asset_id.is_empty() {
            Value::Null
        } else {
            self.get_asset_row(&asset_id)?.unwrap_or(Value::Null)
        };
        Ok(json!({
            "id": row_string(row, "id"),
            "kind": row_string(row, "kind"),
            "text": row_optional_string(row, "text"),
            "source": row_string(row, "source"),
            "created_at": row_string(row, "created_at"),
            "asset": asset,
        }))
    }

    pub fn get_clip(&self, clip_id: &str) -> GfResult<Option<Value>> {
        let connection = self.conn()?;
        let mut statement = connection
            .prepare("SELECT * FROM clips WHERE id = ?1")
            .map_err(json_error)?;
        let mut rows = statement.query([clip_id]).map_err(json_error)?;
        let Some(row) = rows.next().map_err(json_error)? else {
            return Ok(None);
        };
        Ok(Some(self.clip_public(row)?))
    }

    pub fn list_clips(&self, limit: i64) -> GfResult<Value> {
        let limit = limit.clamp(1, 300);
        let connection = self.conn()?;
        let mut statement = connection
            .prepare("SELECT * FROM clips ORDER BY created_at DESC LIMIT ?1")
            .map_err(json_error)?;
        let mut rows = statement.query([limit]).map_err(json_error)?;
        let mut items = Vec::new();
        while let Some(row) = rows.next().map_err(json_error)? {
            items.push(self.clip_public(row)?);
        }
        Ok(json!({ "items": items }))
    }

    pub fn delete_clip(&self, clip_id: &str) -> GfResult<Value> {
        let connection = self.conn()?;
        let changed = connection
            .execute("DELETE FROM clips WHERE id = ?1", [clip_id])
            .map_err(json_error)?;
        if changed == 0 {
            return Err("素材不存在".into());
        }
        Ok(json!({ "ok": true }))
    }

    pub fn asset_data(&self, asset_id: &str, variant: &str) -> GfResult<Value> {
        let asset = self
            .get_asset_row(asset_id)?
            .ok_or_else(|| "图片不存在".to_string())?;
        // The row stores the actual filename; query it directly instead of
        // guessing from the MIME when a legacy asset is present.
        let connection = self.conn()?;
        let stored: Option<String> = connection
            .query_row("SELECT filename FROM assets WHERE id = ?1", [asset_id], |row| {
                row.get(0)
            })
            .optional()
            .map_err(json_error)?;
        let stored = stored.ok_or_else(|| "图片不存在".to_string())?;
        let path = self.asset_dir.join(&stored);
        let bytes = if variant == "thumb" {
            media::ensure_thumbnail(&path, &self.thumb_dir.join(format!("{asset_id}.jpg")))?
        } else {
            std::fs::read(&path).map_err(|error| error.to_string())?
        };
        Ok(json!({
            "id": asset_id,
            "mime": if variant == "thumb" { "image/jpeg" } else { asset["mime"].as_str().unwrap_or("application/octet-stream") },
            "base64": BASE64.encode(bytes),
        }))
    }

    pub fn assets_data(&self, ids: &[String], variant: &str) -> GfResult<Value> {
        let mut map = Map::new();
        for id in ids {
            if id.is_empty() || map.contains_key(id) {
                continue;
            }
            if let Ok(data) = self.asset_data(id, variant) {
                map.insert(id.clone(), data);
            }
        }
        Ok(Value::Object(map))
    }

    // ------------------------------------------------------------------ drafts
    fn sanitize_items(&self, raw_items: &[Value]) -> GfResult<Vec<Value>> {
        let connection = self.conn()?;
        let mut result = Vec::new();
        for raw in raw_items {
            let Some(object) = raw.as_object() else {
                continue;
            };
            let item_id = object
                .get("id")
                .and_then(|value| value.as_str())
                .filter(|value| !value.is_empty())
                .map(|value| value.to_string())
                .unwrap_or_else(|| new_id("item"));
            let mode = if object.get("mode").and_then(|value| value.as_str()) == Some("single") {
                "single"
            } else {
                "merge"
            };
            match object.get("type").and_then(|value| value.as_str()) {
                Some("text") => {
                    let text = object
                        .get("text")
                        .and_then(|value| value.as_str())
                        .unwrap_or_default()
                        .trim();
                    if !text.is_empty() {
                        result.push(json!({
                            "id": item_id,
                            "type": "text",
                            "text": text.chars().take(MAX_CLIP_TEXT).collect::<String>(),
                            "mode": mode,
                        }));
                    }
                }
                Some("image") => {
                    let asset_id = object
                        .get("asset_id")
                        .and_then(|value| value.as_str())
                        .unwrap_or_default();
                    let exists: Option<i64> = connection
                        .query_row("SELECT 1 FROM assets WHERE id = ?1", [asset_id], |row| {
                            row.get(0)
                        })
                        .optional()
                        .map_err(json_error)?;
                    if exists.is_some() {
                        result.push(json!({
                            "id": item_id,
                            "type": "image",
                            "asset_id": asset_id,
                            "mode": mode,
                        }));
                    }
                }
                _ => {}
            }
        }
        Ok(result)
    }

    fn hydrate_items(&self, items: &[Value]) -> GfResult<Vec<Value>> {
        let mut hydrated = Vec::with_capacity(items.len());
        for item in items {
            if item.get("type").and_then(|value| value.as_str()) == Some("image") {
                let asset_id = item
                    .get("asset_id")
                    .and_then(|value| value.as_str())
                    .unwrap_or_default();
                if let Some(asset) = self.get_asset_row(asset_id)? {
                    let mut copy = item.clone();
                    copy["asset"] = asset;
                    hydrated.push(copy);
                }
            } else {
                hydrated.push(item.clone());
            }
        }
        Ok(hydrated)
    }

    fn draft_public(&self, connection: &rusqlite::Connection, draft_id: &str) -> GfResult<Option<Value>> {
        let row = connection
            .query_row("SELECT * FROM drafts WHERE id = ?1", [draft_id], |row| {
                Ok((
                    row_string(row, "id"),
                    row_string(row, "title"),
                    row_string(row, "note"),
                    row_string(row, "items_json"),
                    row_string(row, "settings_json"),
                    row_string(row, "created_at"),
                    row_string(row, "updated_at"),
                ))
            })
            .optional()
            .map_err(json_error)?;
        let Some((id, title, note, items_json, settings_json, created_at, updated_at)) = row else {
            return Ok(None);
        };
        let items = json_load(Some(&items_json), json!([]));
        let items = items.as_array().cloned().unwrap_or_default();
        Ok(Some(json!({
            "id": id,
            "title": title,
            "note": note,
            "items": self.hydrate_items(&items)?,
            "settings": json_load(Some(&settings_json), json!({ "item_delay_ms": DEFAULT_DRAFT_SETTINGS })),
            "created_at": created_at,
            "updated_at": updated_at,
        })))
    }

    fn sanitize_draft_settings(&self, settings: Option<&Value>) -> Value {
        let pair = settings.and_then(|value| value.get("item_delay_ms"));
        json!({ "item_delay_ms": clamp_pair(pair, DEFAULT_DRAFT_SETTINGS, 100, 20_000) })
    }

    pub fn list_drafts(&self, limit: i64) -> GfResult<Value> {
        let limit = limit.clamp(1, 200);
        let connection = self.conn()?;
        let mut statement = connection
            .prepare("SELECT id FROM drafts ORDER BY updated_at DESC LIMIT ?1")
            .map_err(json_error)?;
        let ids: Vec<String> = statement
            .query_map([limit], |row| row.get::<_, String>(0))
            .map_err(json_error)?
            .filter_map(Result::ok)
            .collect();
        let mut items = Vec::new();
        for id in ids {
            if let Some(draft) = self.draft_public(&connection, &id)? {
                items.push(draft);
            }
        }
        Ok(json!({ "items": items }))
    }

    pub fn get_draft(&self, draft_id: &str) -> GfResult<Option<Value>> {
        let connection = self.conn()?;
        self.draft_public(&connection, draft_id)
    }

    pub fn create_draft(
        &self,
        title: &str,
        note: &str,
        items: &[Value],
        settings: Option<&Value>,
    ) -> GfResult<Value> {
        let draft_id = new_id("draft");
        let clean_title = clean_name(title, MAX_TITLE);
        let clean_title = if clean_title.is_empty() {
            "未命名编排".to_string()
        } else {
            clean_title
        };
        let clean_note: String = note.trim().chars().take(MAX_NOTE).collect();
        let clean_items = self.sanitize_items(items)?;
        let clean_settings = self.sanitize_draft_settings(settings);
        let now = now_iso();
        let connection = self.conn()?;
        connection
            .execute(
                "INSERT INTO drafts (id, title, note, items_json, settings_json, created_at, updated_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?6)",
                params![
                    draft_id,
                    clean_title,
                    clean_note,
                    json_dump(&Value::Array(clean_items)),
                    json_dump(&clean_settings),
                    now
                ],
            )
            .map_err(json_error)?;
        self.draft_public(&connection, &draft_id)?
            .ok_or_else(|| "草稿写入失败".to_string())
    }

    pub fn create_draft_from_clips(&self, clip_ids: &[String], title: &str, note: &str) -> GfResult<Value> {
        let mut items = Vec::new();
        let mut first_text = String::new();
        for clip_id in clip_ids {
            let Some(clip) = self.get_clip(clip_id)? else {
                continue;
            };
            if clip["kind"].as_str() == Some("text") {
                let text = clip["text"].as_str().unwrap_or_default().to_string();
                if first_text.is_empty() {
                    first_text = text.clone();
                }
                items.push(json!({ "id": new_id("item"), "type": "text", "text": text }));
            } else if let Some(asset_id) = clip["asset"]["id"].as_str() {
                items.push(json!({ "id": new_id("item"), "type": "image", "asset_id": asset_id }));
            }
        }
        if items.is_empty() {
            return Err("选中的内容已失效，请重新选择".into());
        }
        let clean_title = if title.trim().is_empty() {
            let excerpt = text_excerpt(&first_text, 42);
            if excerpt.is_empty() {
                "未命名编排".to_string()
            } else {
                excerpt
            }
        } else {
            title.to_string()
        };
        self.create_draft(&clean_title, note, &items, None)
    }

    pub fn update_draft(&self, draft_id: &str, params_value: &Value) -> GfResult<Value> {
        let current = self
            .get_draft(draft_id)?
            .ok_or_else(|| "编排不存在".to_string())?;
        let title = match params_value.get("title").and_then(|value| value.as_str()) {
            Some(value) => {
                let clean = clean_name(value, MAX_TITLE);
                if clean.is_empty() {
                    "未命名编排".to_string()
                } else {
                    clean
                }
            }
            None => current["title"].as_str().unwrap_or_default().to_string(),
        };
        let note = match params_value.get("note").and_then(|value| value.as_str()) {
            Some(value) => value.trim().chars().take(MAX_NOTE).collect(),
            None => current["note"].as_str().unwrap_or_default().to_string(),
        };
        let items = match params_value.get("items").and_then(|value| value.as_array()) {
            Some(value) => Value::Array(self.sanitize_items(value)?),
            None => current["items"].clone(),
        };
        let settings = match params_value.get("settings") {
            Some(value) => self.sanitize_draft_settings(Some(value)),
            None => current["settings"].clone(),
        };
        let connection = self.conn()?;
        connection
            .execute(
                "UPDATE drafts SET title = ?1, note = ?2, items_json = ?3, settings_json = ?4,
                    updated_at = ?5 WHERE id = ?6",
                params![
                    title,
                    note,
                    json_dump(&items),
                    json_dump(&settings),
                    now_iso(),
                    draft_id
                ],
            )
            .map_err(json_error)?;
        self.draft_public(&connection, draft_id)?
            .ok_or_else(|| "编排不存在".to_string())
    }

    pub fn duplicate_draft(&self, draft_id: &str) -> GfResult<Value> {
        let draft = self
            .get_draft(draft_id)?
            .ok_or_else(|| "编排不存在".to_string())?;
        let title = format!("{} · 副本", draft["title"].as_str().unwrap_or("未命名编排"));
        self.create_draft(
            &title,
            draft["note"].as_str().unwrap_or_default(),
            draft["items"].as_array().map(Vec::as_slice).unwrap_or_default(),
            draft.get("settings"),
        )
    }

    pub fn delete_draft(&self, draft_id: &str) -> GfResult<Value> {
        let connection = self.conn()?;
        connection
            .execute("DELETE FROM drafts WHERE id = ?1", [draft_id])
            .map_err(json_error)?;
        Ok(json!({ "ok": true }))
    }

    // ------------------------------------------------------------------ groups
    fn group_public(&self, row: &Row<'_>) -> Value {
        json!({
            "id": row_string(row, "id"),
            "name": row_string(row, "name"),
            "note": row_string(row, "note"),
            "enabled": row_i64(row, "enabled", 1) != 0,
            "source": row_string(row, "source"),
            "wechat_username": row_string(row, "wechat_username"),
            "has_avatar": !row_string(row, "avatar_filename").is_empty(),
            "avatar_updated_at": row_optional_string(row, "avatar_updated_at"),
            "created_at": row_string(row, "created_at"),
            "last_seen_at": row_optional_string(row, "last_seen_at"),
        })
    }

    pub fn list_groups(&self) -> GfResult<Value> {
        let connection = self.conn()?;
        let mut statement = connection
            .prepare("SELECT * FROM target_groups ORDER BY enabled DESC, created_at ASC")
            .map_err(json_error)?;
        let mut rows = statement.query([]).map_err(json_error)?;
        let mut items = Vec::new();
        while let Some(row) = rows.next().map_err(json_error)? {
            items.push(self.group_public(row));
        }
        Ok(json!({ "items": items }))
    }

    pub fn get_group(&self, group_id: &str) -> GfResult<Option<Value>> {
        let connection = self.conn()?;
        let mut statement = connection
            .prepare("SELECT * FROM target_groups WHERE id = ?1")
            .map_err(json_error)?;
        let mut rows = statement.query([group_id]).map_err(json_error)?;
        let Some(row) = rows.next().map_err(json_error)? else {
            return Ok(None);
        };
        Ok(Some(self.group_public(row)))
    }

    pub fn add_group(&self, name: &str, note: &str, enabled: bool) -> GfResult<Value> {
        let clean = clean_name(name, 80);
        if clean.is_empty() {
            return Err("群名不能为空".into());
        }
        let group_id = new_id("grp");
        let connection = self.conn()?;
        connection
            .execute(
                "INSERT INTO target_groups (id, name, note, enabled, source, created_at)
                 VALUES (?1, ?2, ?3, ?4, 'manual', ?5)",
                params![
                    group_id,
                    clean,
                    note.trim().chars().take(200).collect::<String>(),
                    i64::from(enabled),
                    now_iso()
                ],
            )
            .map_err(|error| {
                if error.to_string().contains("UNIQUE") {
                    "这个群已经在列表里了".to_string()
                } else {
                    error.to_string()
                }
            })?;
        self.get_group(&group_id)?
            .ok_or_else(|| "群写入失败".to_string())
    }

    pub fn update_group(&self, group_id: &str, params_value: &Value) -> GfResult<Value> {
        let current = self
            .get_group(group_id)?
            .ok_or_else(|| "群不存在".to_string())?;
        let name = match params_value.get("name").and_then(|value| value.as_str()) {
            Some(value) => {
                let clean = clean_name(value, 80);
                if clean.is_empty() {
                    return Err("群名不能为空".into());
                }
                clean
            }
            None => current["name"].as_str().unwrap_or_default().to_string(),
        };
        let note = match params_value.get("note").and_then(|value| value.as_str()) {
            Some(value) => value.trim().chars().take(200).collect(),
            None => current["note"].as_str().unwrap_or_default().to_string(),
        };
        let enabled = params_value
            .get("enabled")
            .and_then(|value| value.as_bool())
            .unwrap_or_else(|| current["enabled"].as_bool().unwrap_or(true));
        let connection = self.conn()?;
        connection
            .execute(
                "UPDATE target_groups SET name = ?1, note = ?2, enabled = ?3 WHERE id = ?4",
                params![name, note, i64::from(enabled), group_id],
            )
            .map_err(|error| {
                if error.to_string().contains("UNIQUE") {
                    "这个群名已经被另一条记录占用".to_string()
                } else {
                    error.to_string()
                }
            })?;
        self.get_group(group_id)?
            .ok_or_else(|| "群不存在".to_string())
    }

    pub fn delete_group(&self, group_id: &str) -> GfResult<Value> {
        let connection = self.conn()?;
        let avatar_filename: Option<String> = connection
            .query_row(
                "SELECT avatar_filename FROM target_groups WHERE id = ?1",
                [group_id],
                |row| row.get::<_, Option<String>>(0),
            )
            .optional()
            .map_err(json_error)?
            .flatten();
        connection
            .execute("DELETE FROM target_groups WHERE id = ?1", [group_id])
            .map_err(json_error)?;
        if let Some(filename) = avatar_filename {
            let safe = media::safe_filename(&filename);
            if !safe.is_empty() && safe == filename {
                let _ = std::fs::remove_file(self.avatar_dir.join(&safe));
            }
        }
        Ok(json!({ "ok": true }))
    }

    pub fn sync_groups(&self, names: &[String], complete: bool) -> GfResult<()> {
        let connection = self.conn()?;
        let now = now_iso();
        let mut keep: Vec<String> = Vec::new();
        for name in names {
            let clean = clean_name(name, 80);
            if clean.is_empty() {
                continue;
            }
            if !keep.contains(&clean) {
                keep.push(clean.clone());
            }
            let existing: Option<String> = connection
                .query_row("SELECT id FROM target_groups WHERE name = ?1", [&clean], |row| {
                    row.get(0)
                })
                .optional()
                .map_err(json_error)?;
            if let Some(id) = existing {
                connection
                    .execute(
                        "UPDATE target_groups SET last_seen_at = ?1,
                            source = CASE WHEN source = 'manual' THEN source ELSE 'wechat' END
                         WHERE id = ?2",
                        params![now, id],
                    )
                    .map_err(json_error)?;
            } else {
                connection
                    .execute(
                        "INSERT INTO target_groups
                            (id, name, note, enabled, source, created_at, last_seen_at)
                         VALUES (?1, ?2, '微信 · 自动同步', 1, 'wechat', ?3, ?3)",
                        params![new_id("grp"), clean, now],
                    )
                    .map_err(json_error)?;
            }
        }
        if complete && !keep.is_empty() {
            let placeholders = std::iter::repeat("?")
                .take(keep.len())
                .collect::<Vec<_>>()
                .join(",");
            let stale = {
                let mut statement = connection
                    .prepare(&format!(
                        "SELECT id, name, avatar_filename FROM target_groups
                         WHERE source = 'wechat' AND name NOT IN ({placeholders})"
                    ))
                    .map_err(json_error)?;
                let rows = statement
                    .query_map(params_from_iter(keep.iter()), |row| {
                        Ok((
                            row.get::<_, String>(0)?,
                            row.get::<_, String>(1)?,
                            row.get::<_, String>(2)?,
                        ))
                    })
                    .map_err(json_error)?;
                rows.collect::<Result<Vec<_>, _>>().map_err(json_error)?
            };
            for (id, name, avatar) in stale {
                connection
                    .execute("DELETE FROM target_groups WHERE id = ?1", [&id])
                    .map_err(json_error)?;
                connection
                    .execute("DELETE FROM watch_groups WHERE name = ?1", [&name])
                    .map_err(json_error)?;
                if !avatar.is_empty() {
                    let safe = media::safe_filename(&avatar);
                    if !safe.is_empty() && safe == avatar {
                        let _ = std::fs::remove_file(self.avatar_dir.join(&safe));
                    }
                }
            }
        }
        Ok(())
    }

    /// Store a runner-cropped group avatar by name.
    ///
    /// The runner only knows the group name; the host resolves it to the
    /// target row's id so the name never becomes a filename. Manual groups
    /// get an avatar too, but their source is left unchanged.
    pub fn save_group_avatar(&self, name: &str, data: &[u8]) -> GfResult<bool> {
        let clean = clean_name(name, 80);
        if clean.is_empty() {
            return Ok(false);
        }
        let connection = self.conn()?;
        let group_id: Option<String> = connection
            .query_row("SELECT id FROM target_groups WHERE name = ?1", [&clean], |row| {
                row.get(0)
            })
            .optional()
            .map_err(json_error)?;
        let Some(group_id) = group_id else {
            return Ok(false);
        };
        let saved = media::save_avatar(data, &self.avatar_dir, &group_id)?;
        let mut parts = saved.split('|');
        let filename = parts.next().unwrap_or_default();
        let md5 = parts.next().unwrap_or_default();
        connection
            .execute(
                "UPDATE target_groups
                 SET avatar_filename = ?1, avatar_md5 = ?2, avatar_updated_at = ?3
                 WHERE id = ?4",
                params![filename, md5, now_iso(), group_id],
            )
            .map_err(json_error)?;
        Ok(true)
    }

    pub fn avatar_data(&self, group_id: &str) -> GfResult<Value> {
        let connection = self.conn()?;
        let filename: Option<String> = connection
            .query_row(
                "SELECT avatar_filename FROM target_groups WHERE id = ?1",
                [group_id],
                |row| row.get(0),
            )
            .optional()
            .map_err(json_error)?;
        let filename = filename
            .filter(|value| !value.is_empty())
            .ok_or_else(|| "这个群还没有头像".to_string())?;
        let safe = media::safe_filename(&filename);
        if safe != filename {
            return Err("头像文件名不合法".into());
        }
        let path = self.avatar_dir.join(&safe);
        let bytes = std::fs::read(&path).map_err(|_| "头像文件不存在".to_string())?;
        Ok(json!({
            "id": group_id,
            "mime": "image/jpeg",
            "base64": BASE64.encode(bytes),
        }))
    }

    pub fn avatars_data(&self, ids: &[String]) -> GfResult<Value> {
        let mut map = Map::new();
        for id in ids {
            if id.is_empty() || map.contains_key(id) {
                continue;
            }
            if let Ok(data) = self.avatar_data(id) {
                map.insert(id.clone(), data);
            }
        }
        Ok(Value::Object(map))
    }

    // ------------------------------------------------------------------ agents
    fn agent_public(&self, row: &Row<'_>) -> Value {
        let last_seen = row_string(row, "last_seen_at");
        let online = parse_iso(&last_seen)
            .map(|time| (Utc::now() - time).num_seconds() <= AGENT_OFFLINE_SECONDS)
            .unwrap_or(false);
        json!({
            "id": row_string(row, "id"),
            "name": row_string(row, "name"),
            "mode": row_string(row, "mode"),
            "version": row_string(row, "version"),
            "capabilities": json_load(Some(&row_string(row, "capabilities_json")), json!({})),
            "status": if online { "online" } else { "offline" },
            "last_seen_at": last_seen,
            "created_at": row_string(row, "created_at"),
        })
    }

    pub fn heartbeat_agent(
        &self,
        agent_id: &str,
        name: &str,
        mode: &str,
        version: &str,
        capabilities: &Value,
        groups: &[String],
    ) -> GfResult<Value> {
        if !matches!(mode, "simulated" | "live") {
            return Err("执行端模式只能是 simulated 或 live".into());
        }
        let now = now_iso();
        let connection = self.conn()?;
        let existing: Option<String> = connection
            .query_row("SELECT id FROM agents WHERE id = ?1", [agent_id], |row| row.get(0))
            .optional()
            .map_err(json_error)?;
        if existing.is_some() {
            connection
                .execute(
                    "UPDATE agents SET name = ?1, mode = ?2, version = ?3,
                        capabilities_json = ?4, status = 'online', last_seen_at = ?5
                     WHERE id = ?6",
                    params![name, mode, version, json_dump(capabilities), now, agent_id],
                )
                .map_err(json_error)?;
        } else {
            connection
                .execute(
                    "INSERT INTO agents
                        (id, name, mode, version, capabilities_json, status, last_seen_at, created_at)
                     VALUES (?1, ?2, ?3, ?4, ?5, 'online', ?6, ?6)",
                    params![agent_id, name, mode, version, json_dump(capabilities), now],
                )
                .map_err(json_error)?;
        }
        if !groups.is_empty() {
            self.sync_groups(groups, false)?;
        }
        let mut statement = connection
            .prepare("SELECT * FROM agents WHERE id = ?1")
            .map_err(json_error)?;
        let mut rows = statement.query([agent_id]).map_err(json_error)?;
        let Some(row) = rows.next().map_err(json_error)? else {
            return Err("执行端写入失败".into());
        };
        Ok(self.agent_public(row))
    }

    pub fn list_agents(&self) -> GfResult<Vec<Value>> {
        let connection = self.conn()?;
        let mut statement = connection
            .prepare("SELECT * FROM agents ORDER BY last_seen_at DESC")
            .map_err(json_error)?;
        let mut rows = statement.query([]).map_err(json_error)?;
        let mut items = Vec::new();
        while let Some(row) = rows.next().map_err(json_error)? {
            items.push(self.agent_public(row));
        }
        Ok(items)
    }
}

impl Store {
    // ------------------------------------------------------------------ events
    fn insert_event(
        &self,
        connection: &rusqlite::Connection,
        batch_id: Option<&str>,
        job_id: Option<&str>,
        level: &str,
        event_type: &str,
        message: &str,
        payload: &Value,
    ) -> GfResult<()> {
        connection
            .execute(
                "INSERT INTO events (batch_id, job_id, level, type, message, payload_json, created_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
                params![
                    batch_id,
                    job_id,
                    level,
                    event_type,
                    message.chars().take(1000).collect::<String>(),
                    json_dump(payload),
                    now_iso()
                ],
            )
            .map_err(json_error)?;
        Ok(())
    }

    fn event(&self, batch_id: &str, event_type: &str, message: &str) -> GfResult<()> {
        let connection = self.conn()?;
        self.insert_event(
            &connection,
            Some(batch_id),
            None,
            "info",
            event_type,
            message,
            &json!({}),
        )
    }

    pub fn list_events(&self, limit: i64) -> GfResult<Value> {
        let limit = limit.clamp(1, 300);
        let connection = self.conn()?;
        let mut statement = connection
            .prepare("SELECT * FROM events ORDER BY id DESC LIMIT ?1")
            .map_err(json_error)?;
        let mut rows = statement.query([limit]).map_err(json_error)?;
        let mut items = Vec::new();
        while let Some(row) = rows.next().map_err(json_error)? {
            let mut payload = json_load(Some(&row_string(row, "payload_json")), json!({}));
            if let Some(object) = payload.as_object_mut() {
                object.remove("actions");
            }
            items.push(json!({
                "id": row_i64(row, "id", 0),
                "batch_id": row_optional_string(row, "batch_id"),
                "job_id": row_optional_string(row, "job_id"),
                "level": row_string(row, "level"),
                "type": row_string(row, "type"),
                "message": row_string(row, "message"),
                "payload": payload,
                "created_at": row_string(row, "created_at"),
            }));
        }
        Ok(json!({ "items": items }))
    }

    pub fn list_batch_events(&self, batch_id: &str, limit: i64) -> GfResult<Value> {
        let limit = limit.clamp(1, 300);
        let connection = self.conn()?;
        let mut statement = connection
            .prepare("SELECT * FROM events WHERE batch_id = ?1 ORDER BY id DESC LIMIT ?2")
            .map_err(json_error)?;
        let mut rows = statement.query(params![batch_id, limit]).map_err(json_error)?;
        let mut items = Vec::new();
        while let Some(row) = rows.next().map_err(json_error)? {
            let mut payload = json_load(Some(&row_string(row, "payload_json")), json!({}));
            if let Some(object) = payload.as_object_mut() {
                object.remove("actions");
            }
            items.push(json!({
                "id": row_i64(row, "id", 0),
                "batch_id": row_optional_string(row, "batch_id"),
                "job_id": row_optional_string(row, "job_id"),
                "level": row_string(row, "level"),
                "type": row_string(row, "type"),
                "message": row_string(row, "message"),
                "payload": payload,
                "created_at": row_string(row, "created_at"),
            }));
        }
        Ok(json!({ "items": items }))
    }

    // ------------------------------------------------------------------ batches
    fn job_public(&self, row: &Row<'_>, include_payload: bool) -> Value {
        let mut job = json!({
            "id": row_string(row, "id"),
            "batch_id": row_string(row, "batch_id"),
            "group_id": row_string(row, "group_id"),
            "group_name": row_string(row, "group_name"),
            "status": row_string(row, "status"),
            "position": row_i64(row, "position", 0),
            "scheduled_at": row_optional_string(row, "scheduled_at"),
            "started_at": row_optional_string(row, "started_at"),
            "finished_at": row_optional_string(row, "finished_at"),
            "agent_id": row_optional_string(row, "agent_id"),
            "attempts": row_i64(row, "attempts", 0),
            "error": row_optional_string(row, "error"),
            "created_at": row_string(row, "created_at"),
            "updated_at": row_string(row, "updated_at"),
        });
        if include_payload {
            job["payload"] = json_load(Some(&row_string(row, "payload_json")), json!({}));
        }
        job
    }

    fn batch_base(&self, connection: &rusqlite::Connection, batch_id: &str) -> GfResult<Option<Value>> {
        let row = connection
            .query_row("SELECT * FROM batches WHERE id = ?1", [batch_id], |row| {
                Ok((
                    row_string(row, "id"),
                    row_string(row, "draft_id"),
                    row_string(row, "title"),
                    row_string(row, "group_ids_json"),
                    row_string(row, "settings_json"),
                    row_string(row, "execution_mode"),
                    row_string(row, "status"),
                    row_string(row, "created_at"),
                    row_optional_string(row, "started_at"),
                    row_optional_string(row, "completed_at"),
                ))
            })
            .optional()
            .map_err(json_error)?;
        let Some((
            id,
            draft_id,
            title,
            group_ids_json,
            settings_json,
            execution_mode,
            status,
            created_at,
            started_at,
            completed_at,
        )) = row
        else {
            return Ok(None);
        };
        let mut counts = Map::new();
        let mut total = 0i64;
        {
            let mut statement = connection
                .prepare("SELECT status, COUNT(*) AS count FROM jobs WHERE batch_id = ?1 GROUP BY status")
                .map_err(json_error)?;
            let mut rows = statement.query([&id]).map_err(json_error)?;
            while let Some(row) = rows.next().map_err(json_error)? {
                let status = row_string(row, "status");
                let count = row_i64(row, "count", 0);
                total += count;
                counts.insert(status, json!(count));
            }
        }
        let sent = counts.get("sent").and_then(|value| value.as_i64()).unwrap_or(0);
        let next_send_at: Option<String> = connection
            .query_row(
                "SELECT MIN(scheduled_at) FROM jobs
                 WHERE batch_id = ?1 AND status IN ('scheduled', 'queued')",
                [&id],
                |row| row.get::<_, Option<String>>(0),
            )
            .map_err(json_error)?;
        let mut group_names = Vec::new();
        {
            let mut statement = connection
                .prepare("SELECT group_name FROM jobs WHERE batch_id = ?1 ORDER BY position")
                .map_err(json_error)?;
            let mut rows = statement.query([&id]).map_err(json_error)?;
            while let Some(row) = rows.next().map_err(json_error)? {
                group_names.push(row_string(row, "group_name"));
            }
        }
        let progress = if total > 0 {
            ((sent as f64 / total as f64) * 1000.0).round() / 10.0
        } else {
            0.0
        };
        Ok(Some(json!({
            "id": id,
            "draft_id": draft_id,
            "title": title,
            "group_ids": json_load(Some(&group_ids_json), json!([])),
            "group_names": group_names,
            "settings": json_load(Some(&settings_json), json!({
                "group_gap_ms": DEFAULT_BATCH_GAP,
                "text_delay_ms": DEFAULT_TEXT_DELAY,
                "item_delay_ms": DEFAULT_ITEM_DELAY,
            })),
            "execution_mode": execution_mode,
            "status": status,
            "created_at": created_at,
            "started_at": started_at,
            "completed_at": completed_at,
            "counts": counts,
            "total": total,
            "sent": sent,
            "progress": progress,
            "next_send_at": next_send_at,
        })))
    }

    fn sanitize_batch_settings(&self, value: Option<&Value>) -> Value {
        let Some(object) = value.and_then(|value| value.as_object()) else {
            return json!({
                "group_gap_ms": DEFAULT_BATCH_GAP,
                "text_delay_ms": DEFAULT_TEXT_DELAY,
                "item_delay_ms": DEFAULT_ITEM_DELAY,
            });
        };
        json!({
            "group_gap_ms": clamp_pair(object.get("group_gap_ms"), DEFAULT_BATCH_GAP, 300, 900_000),
            "text_delay_ms": clamp_pair(object.get("text_delay_ms"), DEFAULT_TEXT_DELAY, 100, 15_000),
            "item_delay_ms": clamp_pair(object.get("item_delay_ms"), DEFAULT_ITEM_DELAY, 100, 20_000),
        })
    }

    fn validate_mode(&self, mode: &str) -> GfResult<()> {
        if !matches!(mode, "simulated" | "live") {
            return Err("执行方式只能是 simulated 或 live".into());
        }
        if mode == "live" && !self.allow_live() {
            return Err("FORBIDDEN: 控制台未开启真实发送总开关".into());
        }
        Ok(())
    }

    pub fn get_batch(&self, batch_id: &str, include_jobs: bool) -> GfResult<Option<Value>> {
        let connection = self.conn()?;
        let Some(mut batch) = self.batch_base(&connection, batch_id)? else {
            return Ok(None);
        };
        if include_jobs {
            let mut statement = connection
                .prepare("SELECT * FROM jobs WHERE batch_id = ?1 ORDER BY position")
                .map_err(json_error)?;
            let mut rows = statement.query([batch_id]).map_err(json_error)?;
            let mut jobs = Vec::new();
            let mut content: Option<Value> = None;
            while let Some(row) = rows.next().map_err(json_error)? {
                if content.is_none() {
                    let payload = json_load(Some(&row_string(row, "payload_json")), json!({}));
                    let items = payload.get("items").cloned().unwrap_or_else(|| json!([]));
                    let mut rendered = Vec::new();
                    for item in items.as_array().cloned().unwrap_or_default() {
                        let mode = if item["mode"].as_str() == Some("single") {
                            "single"
                        } else {
                            "merge"
                        };
                        if item["type"].as_str() == Some("text") {
                            rendered.push(json!({"type": "text", "text": item["text"], "mode": mode}));
                        } else if item["type"].as_str() == Some("image") {
                            rendered.push(json!({"type": "image", "asset": item["asset"], "mode": mode}));
                        }
                    }
                    content = Some(Value::Array(rendered));
                }
                jobs.push(self.job_public(row, false));
            }
            batch["jobs"] = Value::Array(jobs);
            batch["content"] = content.unwrap_or_else(|| json!([]));
        }
        Ok(Some(batch))
    }

    pub fn list_batches(&self, limit: i64, include_jobs: bool) -> GfResult<Value> {
        let limit = limit.clamp(1, 200);
        let connection = self.conn()?;
        let mut statement = connection
            .prepare("SELECT id FROM batches ORDER BY created_at DESC LIMIT ?1")
            .map_err(json_error)?;
        let ids: Vec<String> = statement
            .query_map([limit], |row| row.get::<_, String>(0))
            .map_err(json_error)?
            .filter_map(Result::ok)
            .collect();
        let mut items = Vec::new();
        for id in ids {
            if let Some(batch) = self.get_batch(&id, include_jobs)? {
                items.push(batch);
            }
        }
        Ok(json!({ "items": items }))
    }

    pub fn create_batch(
        &self,
        draft_id: &str,
        group_ids: &[String],
        settings: Option<&Value>,
        execution_mode: &str,
    ) -> GfResult<Value> {
        let draft = self
            .get_draft(draft_id)?
            .ok_or_else(|| "编排不存在".to_string())?;
        let items = draft["items"].as_array().cloned().unwrap_or_default();
        if items.is_empty() {
            return Err("编排里还没有内容".into());
        }
        if group_ids.is_empty() {
            return Err("至少选择一个目标群".into());
        }
        self.validate_mode(execution_mode)?;

        let mut groups = Vec::new();
        for group_id in group_ids {
            let group = self
                .get_group(group_id)?
                .ok_or_else(|| "目标群不存在".to_string())?;
            if !group["enabled"].as_bool().unwrap_or(false) {
                return Err(format!(
                    "目标群「{}」尚未启用",
                    group["name"].as_str().unwrap_or_default()
                ));
            }
            groups.push(group);
        }

        let batch_id = new_id("batch");
        let now = now_iso();
        let clean_settings = self.sanitize_batch_settings(settings);
        let mut snapshot_items = Vec::new();
        for item in &items {
            let mode = if item["mode"].as_str() == Some("single") {
                "single"
            } else {
                "merge"
            };
            if item["type"].as_str() == Some("text") {
                snapshot_items.push(json!({
                    "type": "text",
                    "text": item["text"],
                    "mode": mode,
                }));
            } else if item["type"].as_str() == Some("image") {
                let asset = &item["asset"];
                snapshot_items.push(json!({
                    "type": "image",
                    "mode": mode,
                    "asset": {
                        "id": asset["id"],
                        "original_name": asset["original_name"],
                        "mime": asset["mime"],
                        "size": asset["size"],
                        "width": asset["width"],
                        "height": asset["height"],
                        "sha256": asset["sha256"],
                    },
                }));
            }
        }

        let mut connection = self.conn()?;
        let transaction = connection.transaction().map_err(json_error)?;
        transaction
            .execute(
                "INSERT INTO batches
                    (id, draft_id, title, group_ids_json, settings_json, execution_mode, status, created_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, 'ready', ?7)",
                params![
                    batch_id,
                    draft_id,
                    draft["title"].as_str().unwrap_or("未命名编排"),
                    json_dump(&json!(group_ids)),
                    json_dump(&clean_settings),
                    execution_mode,
                    now
                ],
            )
            .map_err(|error| format!("批次写入失败：{error}"))?;
        for (position, group) in groups.iter().enumerate() {
            let payload = json!({
                "title": draft["title"],
                "note": draft["note"],
                "items": snapshot_items.clone(),
                "settings": clean_settings.clone(),
                "group": {"id": group["id"], "name": group["name"]},
            });
            transaction
                .execute(
                    "INSERT INTO jobs
                        (id, batch_id, draft_id, group_id, group_name, payload_json, status,
                         position, created_at, updated_at)
                     VALUES (?1, ?2, ?3, ?4, ?5, ?6, 'draft', ?7, ?8, ?8)",
                    params![
                        new_id("job"),
                        batch_id,
                        draft_id,
                        group["id"].as_str().unwrap_or_default(),
                        group["name"].as_str().unwrap_or_default(),
                        json_dump(&payload),
                        position as i64,
                        now
                    ],
                )
                .map_err(|error| format!("任务写入失败：{error}"))?;
        }
        self.insert_event(
            &transaction,
            Some(&batch_id),
            None,
            "info",
            "batch.created",
            &format!(
                "{}批次已生成，共 {} 个目标群，等待确认",
                if execution_mode == "live" { "真实发送" } else { "模拟演练" },
                groups.len()
            ),
            &json!({}),
        )?;
        transaction.commit().map_err(json_error)?;
        self.get_batch(&batch_id, true)?
            .ok_or_else(|| "批次写入失败".to_string())
    }

    pub fn quick_send(&self, params_value: &Value) -> GfResult<Value> {
        let items = p_array(params_value, "items");
        if items.is_empty() {
            return Err("篮子还是空的".into());
        }
        let group_ids = p_strings(params_value, "group_ids");
        if group_ids.is_empty() {
            return Err("至少选择一个目标群".into());
        }
        let execution_mode = {
            let value = p_str(params_value, "execution_mode");
            if value.is_empty() { "simulated".to_string() } else { value }
        };
        self.validate_mode(&execution_mode)?;
        let scheduled_at = p_opt_str(params_value, "scheduled_at").filter(|value| !value.is_empty());
        if let Some(value) = &scheduled_at {
            if parse_iso(value).is_none() {
                return Err("发送时间格式不正确".into());
            }
        }
        let clean_title = {
            let title = clean_name(&p_str(params_value, "title"), MAX_TITLE);
            if !title.is_empty() {
                title
            } else {
                let first_text = items
                    .iter()
                    .find(|item| item["type"].as_str() == Some("text"))
                    .and_then(|item| item["text"].as_str())
                    .unwrap_or_default();
                let excerpt = text_excerpt(first_text, 24);
                if !excerpt.is_empty() {
                    excerpt
                } else {
                    let images = items
                        .iter()
                        .filter(|item| item["type"].as_str() == Some("image"))
                        .count();
                    if images > 0 {
                        format!("{images} 张图片")
                    } else {
                        "随手转发".to_string()
                    }
                }
            }
        };
        let settings = params_value.get("settings");
        let draft_settings = json!({
            "item_delay_ms": settings
                .and_then(|value| value.get("item_delay_ms"))
                .cloned()
                .unwrap_or_else(|| json!(DEFAULT_DRAFT_SETTINGS))
        });
        let draft = self.create_draft(&clean_title, "", &items, Some(&draft_settings))?;
        let draft_items = draft["items"].as_array().cloned().unwrap_or_default();
        if draft_items.is_empty() {
            self.delete_draft(draft["id"].as_str().unwrap_or_default())?;
            return Err("篮子里的内容已失效，请重新添加".into());
        }
        let batch = match self.create_batch(
            draft["id"].as_str().unwrap_or_default(),
            &group_ids,
            settings,
            &execution_mode,
        ) {
            Ok(batch) => batch,
            Err(error) => {
                // create_batch is transactional, so no batch row survives.
                let _ = self.delete_draft(draft["id"].as_str().unwrap_or_default());
                return Err(error);
            }
        };
        self.start_batch(batch["id"].as_str().unwrap_or_default(), scheduled_at.as_deref())
    }

    fn schedule_pending(
        &self,
        connection: &rusqlite::Connection,
        batch_id: &str,
        base: chrono::DateTime<Utc>,
        settings: &Value,
    ) -> GfResult<chrono::DateTime<Utc>> {
        let gap = settings
            .get("group_gap_ms")
            .and_then(|value| value.as_array())
            .map(|value| {
                (
                    value.first().and_then(|item| item.as_i64()).unwrap_or(DEFAULT_BATCH_GAP[0]),
                    value.get(1).and_then(|item| item.as_i64()).unwrap_or(DEFAULT_BATCH_GAP[1]),
                )
            })
            .unwrap_or((DEFAULT_BATCH_GAP[0], DEFAULT_BATCH_GAP[1]));
        let mut ids = Vec::new();
        {
            let mut statement = connection
                .prepare(
                    "SELECT id FROM jobs WHERE batch_id = ?1
                     AND status IN ('draft', 'scheduled', 'queued', 'paused')
                     ORDER BY position",
                )
                .map_err(json_error)?;
            let mut rows = statement.query([batch_id]).map_err(json_error)?;
            while let Some(row) = rows.next().map_err(json_error)? {
                ids.push(row_string(row, "id"));
            }
        }
        let mut current = base;
        for (index, id) in ids.iter().enumerate() {
            if index > 0 {
                current += ChronoDuration::milliseconds(rand_between(gap.0, gap.1));
            }
            connection
                .execute(
                    "UPDATE jobs SET status = 'scheduled', scheduled_at = ?1, updated_at = ?2
                     WHERE id = ?3",
                    params![to_iso(current), now_iso(), id],
                )
                .map_err(json_error)?;
        }
        Ok(current)
    }

    pub fn start_batch(&self, batch_id: &str, scheduled_at: Option<&str>) -> GfResult<Value> {
        let batch = self
            .get_batch(batch_id, false)?
            .ok_or_else(|| "批次不存在".to_string())?;
        if batch["status"].as_str() != Some("ready") {
            return Err("只有待发送的批次可以开始".into());
        }
        self.validate_mode(batch["execution_mode"].as_str().unwrap_or("simulated"))?;
        let now = Utc::now();
        let mut base = scheduled_at.and_then(parse_iso).unwrap_or(now);
        if scheduled_at.is_some() && parse_iso(scheduled_at.unwrap_or_default()).is_none() {
            return Err("发送时间格式不正确".into());
        }
        if base < now - ChronoDuration::seconds(5) {
            base = now;
        }
        let connection = self.conn()?;
        let settings = batch["settings"].clone();
        let last = self.schedule_pending(&connection, batch_id, base, &settings)?;
        let status = if base > now + ChronoDuration::seconds(2) {
            "scheduled"
        } else {
            "queued"
        };
        connection
            .execute(
                "UPDATE batches SET status = ?1, started_at = ?2 WHERE id = ?3",
                params![status, now_iso(), batch_id],
            )
            .map_err(json_error)?;
        self.insert_event(
            &connection,
            Some(batch_id),
            None,
            "info",
            "batch.started",
            &format!("批次已确认，计划从 {} 开始；最后一组约 {}", to_iso(base), to_iso(last)),
            &json!({}),
        )?;
        self.get_batch(batch_id, true)?
            .ok_or_else(|| "批次不存在".to_string())
    }

    pub fn pause_batch(&self, batch_id: &str) -> GfResult<Value> {
        let batch = self
            .get_batch(batch_id, false)?
            .ok_or_else(|| "批次不存在".to_string())?;
        if !matches!(
            batch["status"].as_str(),
            Some("ready" | "queued" | "scheduled" | "running")
        ) {
            return Err("当前状态不能暂停".into());
        }
        let connection = self.conn()?;
        let changed = connection
            .execute(
                "UPDATE jobs SET status = 'paused', updated_at = ?1
                 WHERE batch_id = ?2 AND status IN ('draft', 'scheduled', 'queued')",
                params![now_iso(), batch_id],
            )
            .map_err(json_error)?;
        connection
            .execute("UPDATE batches SET status = 'paused' WHERE id = ?1", [batch_id])
            .map_err(json_error)?;
        self.insert_event(
            &connection,
            Some(batch_id),
            None,
            "info",
            "batch.paused",
            &format!("已暂停，{changed} 个等待任务被挂起；正在发送的一组会照常完成"),
            &json!({}),
        )?;
        self.get_batch(batch_id, true)?
            .ok_or_else(|| "批次不存在".to_string())
    }

    pub fn resume_batch(&self, batch_id: &str) -> GfResult<Value> {
        let batch = self
            .get_batch(batch_id, false)?
            .ok_or_else(|| "批次不存在".to_string())?;
        if batch["status"].as_str() != Some("paused") {
            return Err("只有已暂停的批次可以继续".into());
        }
        let connection = self.conn()?;
        let base = Utc::now() + ChronoDuration::seconds(3);
        self.schedule_pending(&connection, batch_id, base, &batch["settings"])?;
        connection
            .execute("UPDATE batches SET status = 'queued' WHERE id = ?1", [batch_id])
            .map_err(json_error)?;
        self.insert_event(
            &connection,
            Some(batch_id),
            None,
            "info",
            "batch.resumed",
            "批次已继续",
            &json!({}),
        )?;
        self.get_batch(batch_id, true)?
            .ok_or_else(|| "批次不存在".to_string())
    }

    pub fn cancel_batch(&self, batch_id: &str) -> GfResult<Value> {
        let batch = self
            .get_batch(batch_id, false)?
            .ok_or_else(|| "批次不存在".to_string())?;
        if matches!(batch["status"].as_str(), Some("done" | "cancelled")) {
            return Err("批次已经结束".into());
        }
        let connection = self.conn()?;
        connection
            .execute(
                "UPDATE jobs SET status = 'cancelled', updated_at = ?1
                 WHERE batch_id = ?2 AND status NOT IN ('sent', 'sending')",
                params![now_iso(), batch_id],
            )
            .map_err(json_error)?;
        connection
            .execute(
                "UPDATE batches SET status = 'cancelled', completed_at = ?1 WHERE id = ?2",
                params![now_iso(), batch_id],
            )
            .map_err(json_error)?;
        self.insert_event(
            &connection,
            Some(batch_id),
            None,
            "warning",
            "batch.cancelled",
            "批次已取消",
            &json!({}),
        )?;
        self.get_batch(batch_id, true)?
            .ok_or_else(|| "批次不存在".to_string())
    }

    pub fn retry_failed(&self, batch_id: &str) -> GfResult<Value> {
        let batch = self
            .get_batch(batch_id, true)?
            .ok_or_else(|| "批次不存在".to_string())?;
        let failed: Vec<String> = batch["jobs"]
            .as_array()
            .cloned()
            .unwrap_or_default()
            .into_iter()
            .filter(|job| job["status"].as_str() == Some("failed"))
            .filter_map(|job| job["id"].as_str().map(|value| value.to_string()))
            .collect();
        if failed.is_empty() {
            return Err("没有失败任务需要重试".into());
        }
        let connection = self.conn()?;
        for job_id in &failed {
            connection
                .execute(
                    "UPDATE jobs SET status = 'scheduled', error = NULL, scheduled_at = ?1,
                        updated_at = ?1 WHERE id = ?2",
                    params![now_iso(), job_id],
                )
                .map_err(json_error)?;
        }
        connection
            .execute(
                "UPDATE batches SET status = 'queued', completed_at = NULL WHERE id = ?1",
                [batch_id],
            )
            .map_err(json_error)?;
        self.insert_event(
            &connection,
            Some(batch_id),
            None,
            "info",
            "batch.retried",
            &format!("已重新排队 {} 个失败任务", failed.len()),
            &json!({}),
        )?;
        self.get_batch(batch_id, true)?
            .ok_or_else(|| "批次不存在".to_string())
    }

    pub fn rebuild_batch(&self, batch_id: &str, mode: Option<&str>) -> GfResult<Value> {
        let override_mode = match mode.unwrap_or("").trim() {
            "" | "keep" => None,
            "merge" => Some("merge"),
            "single" => Some("single"),
            other => return Err(format!("未知的重建方式：{other}")),
        };
        let source = self
            .get_batch(batch_id, true)?
            .ok_or_else(|| "批次不存在".to_string())?;
        if matches!(
            source["status"].as_str(),
            Some("ready" | "scheduled" | "queued" | "running" | "paused")
        ) {
            return Err("这一趟还没结束，先取消或等它结束再重建".into());
        }
        let pending: Vec<Value> = source["jobs"]
            .as_array()
            .cloned()
            .unwrap_or_default()
            .into_iter()
            .filter(|job| job["status"].as_str() != Some("sent"))
            .collect();
        if pending.is_empty() {
            return Err("这一趟的群都已经发送成功，不需要重建".into());
        }
        let content = source["content"].as_array().cloned().unwrap_or_default();
        let items: Vec<Value> = content
            .into_iter()
            .filter_map(|item| {
                let item_mode = override_mode.unwrap_or_else(|| {
                    if item["mode"].as_str() == Some("single") {
                        "single"
                    } else {
                        "merge"
                    }
                });
                if item["type"].as_str() == Some("text") {
                    Some(json!({"type": "text", "text": item["text"], "mode": item_mode}))
                } else if item["type"].as_str() == Some("image") {
                    item["asset"]["id"]
                        .as_str()
                        .map(|id| json!({"type": "image", "asset_id": id, "mode": item_mode}))
                } else {
                    None
                }
            })
            .collect();
        if items.is_empty() {
            return Err("这一趟的内容快照已失效，只能重新选内容".into());
        }
        let suffix = match override_mode {
            Some("single") => " · 重建（单发）",
            Some("merge") => " · 重建（合并）",
            _ => " · 重建",
        };
        let base_title = source["title"]
            .as_str()
            .unwrap_or("发送")
            .trim_end_matches(" · 重建（单发）")
            .trim_end_matches(" · 重建（合并）")
            .trim_end_matches(" · 重建");
        let title = format!("{base_title}{suffix}");
        let draft = self.create_draft(
            &title,
            "",
            &items,
            Some(&json!({"item_delay_ms": source["settings"]["item_delay_ms"]})),
        )?;
        let group_ids: Vec<String> = pending
            .iter()
            .filter_map(|job| job["group_id"].as_str().map(|value| value.to_string()))
            .collect();
        let batch = self.create_batch(
            draft["id"].as_str().unwrap_or_default(),
            &group_ids,
            Some(&source["settings"]),
            source["execution_mode"].as_str().unwrap_or("simulated"),
        )?;
        self.event(
            batch["id"].as_str().unwrap_or_default(),
            "batch.rebuilt",
            &format!(
                "从「{}」重建（{}），等待确认后发送",
                source["title"].as_str().unwrap_or(batch_id),
                match override_mode {
                    Some("single") => "全部逐条单发",
                    Some("merge") => "全部合并转发",
                    _ => "沿用原来的合并/单发设置",
                }
            ),
        )?;
        Ok(batch)
    }

    pub fn pause_all(&self) -> GfResult<usize> {
        let connection = self.conn()?;
        let mut ids = Vec::new();
        {
            let mut statement = connection
                .prepare("SELECT id FROM batches WHERE status IN ('queued', 'scheduled', 'running')")
                .map_err(json_error)?;
            let mut rows = statement.query([]).map_err(json_error)?;
            while let Some(row) = rows.next().map_err(json_error)? {
                ids.push(row_string(row, "id"));
            }
        }
        for id in &ids {
            connection
                .execute(
                    "UPDATE jobs SET status = 'paused', updated_at = ?1
                     WHERE batch_id = ?2 AND status IN ('scheduled', 'queued')",
                    params![now_iso(), id],
                )
                .map_err(json_error)?;
            connection
                .execute("UPDATE batches SET status = 'paused' WHERE id = ?1", [id])
                .map_err(json_error)?;
        }
        self.insert_event(
            &connection,
            None,
            None,
            "warning",
            "system.pause_all",
            &format!("总暂停已触发，涉及 {} 个批次", ids.len()),
            &json!({}),
        )?;
        Ok(ids.len())
    }

    fn recalculate_batch(&self, connection: &rusqlite::Connection, batch_id: &str) -> GfResult<String> {
        let status: Option<String> = connection
            .query_row("SELECT status FROM batches WHERE id = ?1", [batch_id], |row| {
                row.get(0)
            })
            .optional()
            .map_err(json_error)?;
        let Some(status) = status else {
            return Ok("missing".into());
        };
        if status == "cancelled" {
            return Ok(status);
        }
        let mut counts: HashMap<String, i64> = HashMap::new();
        {
            let mut statement = connection
                .prepare("SELECT status, COUNT(*) AS count FROM jobs WHERE batch_id = ?1 GROUP BY status")
                .map_err(json_error)?;
            let mut rows = statement.query([batch_id]).map_err(json_error)?;
            while let Some(row) = rows.next().map_err(json_error)? {
                counts.insert(row_string(row, "status"), row_i64(row, "count", 0));
            }
        }
        let total: i64 = counts.values().sum();
        let sent = *counts.get("sent").unwrap_or(&0);
        let failed = *counts.get("failed").unwrap_or(&0);
        let pending = counts.get("scheduled").unwrap_or(&0)
            + counts.get("queued").unwrap_or(&0)
            + counts.get("draft").unwrap_or(&0);
        let next = if *counts.get("sending").unwrap_or(&0) > 0 {
            "running"
        } else if pending > 0 {
            let due: Option<i64> = connection
                .query_row(
                    "SELECT 1 FROM jobs WHERE batch_id = ?1 AND status IN ('scheduled', 'queued')
                     AND scheduled_at <= ?2 LIMIT 1",
                    params![batch_id, now_iso()],
                    |row| row.get(0),
                )
                .optional()
                .map_err(json_error)?;
            if due.is_some() { "queued" } else { "scheduled" }
        } else if *counts.get("paused").unwrap_or(&0) > 0 {
            "paused"
        } else if total > 0 && sent == total {
            "done"
        } else if failed > 0 {
            "partial"
        } else {
            "done"
        };
        let completed_at = if matches!(next, "done" | "partial") {
            Some(now_iso())
        } else {
            None
        };
        connection
            .execute(
                "UPDATE batches SET status = ?1, completed_at = ?2 WHERE id = ?3",
                params![next, completed_at, batch_id],
            )
            .map_err(json_error)?;
        Ok(next.into())
    }

    pub fn claim_job(&self, agent_id: &str, mode: &str) -> GfResult<Option<Value>> {
        self.validate_mode(mode)?;
        let mut connection = self.conn()?;
        let transaction = connection.transaction().map_err(json_error)?;
        let row = transaction
            .query_row(
                "SELECT j.* FROM jobs j JOIN batches b ON b.id = j.batch_id
                 WHERE j.status IN ('scheduled', 'queued')
                   AND j.scheduled_at IS NOT NULL AND j.scheduled_at <= ?1
                   AND b.status IN ('scheduled', 'queued', 'running')
                   AND b.execution_mode = ?2
                 ORDER BY j.scheduled_at ASC, j.position ASC LIMIT 1",
                params![now_iso(), mode],
                |row| {
                    Ok((
                        row_string(row, "id"),
                        row_string(row, "batch_id"),
                        row_string(row, "group_name"),
                    ))
                },
            )
            .optional()
            .map_err(json_error)?;
        let Some((job_id, batch_id, group_name)) = row else {
            return Ok(None);
        };
        let now = now_iso();
        transaction
            .execute(
                "UPDATE jobs SET status = 'sending', agent_id = ?1, started_at = ?2,
                    updated_at = ?2, attempts = attempts + 1 WHERE id = ?3",
                params![agent_id, now, job_id],
            )
            .map_err(json_error)?;
        transaction
            .execute("UPDATE batches SET status = 'running' WHERE id = ?1", [&batch_id])
            .map_err(json_error)?;
        self.insert_event(
            &transaction,
            Some(&batch_id),
            Some(&job_id),
            "info",
            "job.started",
            &format!(
                "{}执行端开始{}到「{}」",
                if mode == "live" { "真实" } else { "模拟" },
                if mode == "live" { "发送" } else { "演练" },
                group_name
            ),
            &json!({}),
        )?;
        let mut job = transaction
            .query_row("SELECT * FROM jobs WHERE id = ?1", [&job_id], |row| {
                Ok(self.job_public(row, true))
            })
            .map_err(json_error)?;
        transaction.commit().map_err(json_error)?;
        job["server_asset_url"] = json!("/api/runner/assets/{asset_id}");
        Ok(Some(job))
    }

    pub fn complete_job(
        &self,
        job_id: &str,
        status: &str,
        error: Option<&str>,
        detail: &Value,
    ) -> GfResult<Value> {
        if !matches!(status, "sent" | "failed") {
            return Err("状态只能是 sent 或 failed".into());
        }
        let connection = self.conn()?;
        let row = connection
            .query_row(
                "SELECT id, batch_id, group_name, status FROM jobs WHERE id = ?1",
                [job_id],
                |row| {
                    Ok((
                        row_string(row, "id"),
                        row_string(row, "batch_id"),
                        row_string(row, "group_name"),
                        row_string(row, "status"),
                    ))
                },
            )
            .optional()
            .map_err(json_error)?;
        let Some((_, batch_id, group_name, current_status)) = row else {
            return Err("任务不存在".into());
        };
        if current_status == status {
            return self
                .get_batch(&batch_id, true)?
                .ok_or_else(|| "批次不存在".to_string());
        }
        if !matches!(current_status.as_str(), "sending" | "paused") {
            return Err("任务不在发送中".into());
        }
        let now = now_iso();
        connection
            .execute(
                "UPDATE jobs SET status = ?1, error = ?2, finished_at = ?3, updated_at = ?3
                 WHERE id = ?4",
                params![status, error, now, job_id],
            )
            .map_err(json_error)?;
        let level = if status == "sent" { "info" } else { "error" };
        let message = if status == "sent" {
            format!("已发送到「{group_name}」")
        } else {
            format!(
                "发送到「{group_name}」失败：{}",
                error.unwrap_or("未知原因")
            )
        };
        self.insert_event(
            &connection,
            Some(&batch_id),
            Some(job_id),
            level,
            &format!("job.{status}"),
            &message,
            detail,
        )?;
        self.recalculate_batch(&connection, &batch_id)?;
        self.get_batch(&batch_id, true)?
            .ok_or_else(|| "批次不存在".to_string())
    }

    pub fn job_progress(&self, job_id: &str, message: &str, level: &str, payload: &Value) -> GfResult<()> {
        let connection = self.conn()?;
        let batch_id: Option<String> = connection
            .query_row("SELECT batch_id FROM jobs WHERE id = ?1", [job_id], |row| row.get(0))
            .optional()
            .map_err(json_error)?;
        let Some(batch_id) = batch_id else {
            return Err("任务不存在".into());
        };
        self.insert_event(
            &connection,
            Some(&batch_id),
            Some(job_id),
            level,
            "job.progress",
            message,
            payload,
        )
    }

    pub fn recover_stale_jobs(&self, minutes: i64) -> GfResult<usize> {
        let cutoff = to_iso(Utc::now() - ChronoDuration::minutes(minutes));
        let connection = self.conn()?;
        let mut ids = Vec::new();
        {
            let mut statement = connection
                .prepare("SELECT id, batch_id FROM jobs WHERE status = 'sending' AND started_at < ?1")
                .map_err(json_error)?;
            let mut rows = statement.query([cutoff]).map_err(json_error)?;
            while let Some(row) = rows.next().map_err(json_error)? {
                ids.push((row_string(row, "id"), row_string(row, "batch_id")));
            }
        }
        for (job_id, batch_id) in &ids {
            connection
                .execute(
                    "UPDATE jobs SET status = 'failed', error = '执行端超时，未收到完成回执',
                        finished_at = ?1, updated_at = ?1 WHERE id = ?2",
                    params![now_iso(), job_id],
                )
                .map_err(json_error)?;
            self.recalculate_batch(&connection, batch_id)?;
        }
        if !ids.is_empty() {
            self.insert_event(
                &connection,
                None,
                None,
                "warning",
                "system.recovered",
                &format!("恢复了 {} 个卡住的发送任务", ids.len()),
                &json!({}),
            )?;
        }
        Ok(ids.len())
    }

    /// Simulated sending was removed from the panel in GroupFerry 0.3.1.
    /// Finish its abandoned batches so upgrades do not leave a permanent queue.
    pub fn retire_legacy_simulated_batches(&self) -> GfResult<usize> {
        let mut connection = self.conn()?;
        let transaction = connection.transaction().map_err(json_error)?;
        let batches = {
            let mut statement = transaction
                .prepare(
                    "SELECT id FROM batches
                     WHERE execution_mode = 'simulated'
                       AND status NOT IN ('done', 'partial', 'cancelled')
                     ORDER BY created_at",
                )
                .map_err(json_error)?;
            let mut rows = statement.query([]).map_err(json_error)?;
            let mut ids = Vec::new();
            while let Some(row) = rows.next().map_err(json_error)? {
                ids.push(row_string(row, "id"));
            }
            ids
        };
        if batches.is_empty() {
            return Ok(0);
        }

        let now = now_iso();
        for batch_id in &batches {
            transaction
                .execute(
                    "UPDATE jobs
                     SET status = 'cancelled',
                         finished_at = ?1,
                         updated_at = ?1,
                         error = CASE
                             WHEN error IS NULL OR error = '' THEN '旧版演练任务已停用'
                             ELSE error
                         END
                     WHERE batch_id = ?2
                       AND status NOT IN ('sent', 'failed', 'cancelled')",
                    params![&now, batch_id],
                )
                .map_err(json_error)?;
            transaction
                .execute(
                    "UPDATE batches
                     SET status = 'cancelled', completed_at = ?1
                     WHERE id = ?2",
                    params![&now, batch_id],
                )
                .map_err(json_error)?;
            self.insert_event(
                &transaction,
                Some(batch_id),
                None,
                "warning",
                "batch.legacy_simulated_cancelled",
                "旧版演练任务已停用，未执行发送",
                &json!({ "reason": "simulated_mode_removed" }),
            )?;
        }
        transaction.commit().map_err(json_error)?;
        Ok(batches.len())
    }
}

impl Store {
    // ------------------------------------------------------------------ read models
    pub fn dashboard(&self) -> GfResult<Value> {
        let connection = self.conn()?;
        let count = |sql: &str| -> i64 {
            connection
                .query_row(sql, [], |row| row.get::<_, i64>(0))
                .unwrap_or(0)
        };
        let clips = count("SELECT COUNT(*) FROM clips");
        let drafts = count("SELECT COUNT(*) FROM drafts");
        let groups = count("SELECT COUNT(*) FROM target_groups WHERE enabled = 1");
        let pending = count(
            "SELECT COUNT(*) FROM batches WHERE status IN ('ready', 'queued', 'scheduled', 'running', 'paused')",
        );
        let week_cutoff = to_iso(Utc::now() - ChronoDuration::days(7));
        let sent = connection
            .query_row(
                "SELECT COUNT(*) FROM jobs WHERE status = 'sent' AND finished_at >= ?1",
                [week_cutoff],
                |row| row.get::<_, i64>(0),
            )
            .unwrap_or(0);
        let failed = connection
            .query_row(
                "SELECT COUNT(*) FROM jobs WHERE status = 'failed' AND finished_at >= ?1",
                [to_iso(Utc::now() - ChronoDuration::days(7))],
                |row| row.get::<_, i64>(0),
            )
            .unwrap_or(0);
        let harvest_new = count("SELECT COUNT(*) FROM harvested_images WHERE status = 'new'");
        let harvest_watching = count("SELECT COUNT(*) FROM watch_groups WHERE enabled = 1");
        let agents = self.list_agents()?;
        let online_agents: Vec<&Value> = agents
            .iter()
            .filter(|agent| agent["status"].as_str() == Some("online"))
            .collect();
        let recent_batches = self.list_batches(4, false)?;
        Ok(json!({
            "clips": clips,
            "drafts": drafts,
            "enabled_groups": groups,
            "pending_batches": pending,
            "sent_7d": sent,
            "failed_7d": failed,
            "online_agents": online_agents.len(),
            "online_simulated_agents": online_agents.iter().filter(|agent| agent["mode"].as_str() == Some("simulated")).count(),
            "online_live_agents": online_agents.iter().filter(|agent| agent["mode"].as_str() == Some("live")).count(),
            "harvest_new": harvest_new,
            "harvest_watching": harvest_watching,
            "recent_batches": recent_batches["items"],
            "agents": agents,
            "allow_live_send": self.allow_live(),
            "server_time": now_iso(),
        }))
    }

    pub fn system_status(&self, runner_url: &str, http_port: u16) -> GfResult<Value> {
        Ok(json!({
            "version": VERSION,
            "allow_live_send": self.allow_live(),
            "agent_token": "",
            "data_dir": "",
            "server_time": now_iso(),
            "runner_url": runner_url,
            "http_port": http_port,
            "safety": {
                "confirm_required": true,
                "live_requires_controller_switch": true,
                "live_requires_runner_flag": true,
                "target_must_be_enabled": true,
            },
            "wechat_local": {
                "enabled": false,
                "available": false,
                "state": "disabled",
                "last_error": "执行端群同步状态暂不可用；请刷新页面或检查宿主日志。",
            },
        }))
    }

    pub fn runner_info(&self, runner_url: &str, http_port: u16) -> GfResult<Value> {
        let agents = self.list_agents()?;
        let online_live = agents
            .iter()
            .filter(|agent| agent["status"].as_str() == Some("online") && agent["mode"].as_str() == Some("live"))
            .count();
        let relay_url = self.get_setting("relay.url")?;
        let relay_room = self.get_setting("relay.room")?;
        let relay_code = self.get_setting("relay.runner_code")?;
        let relay_enabled = self.get_setting("relay.enabled")? == "1";
        let remote_command = if relay_room.is_empty() || relay_code.is_empty() {
            String::new()
        } else {
            format!(
                ".\\scripts\\start-runner.ps1 -Relay \"{}\" -Room \"{}\" -Code \"{}\" -Mode live -ConfirmLive -VerboseOutput",
                relay_url, relay_room, relay_code
            )
        };
        Ok(json!({
            "url": runner_url,
            "port": http_port,
            "agent_token": self.agent_token(),
            "allow_live_send": self.allow_live(),
            "online_live_agents": online_live,
            "agents": agents,
            "command": format!(
                "$env:GROUPFERRY_AGENT_TOKEN=\"{}\"; .\\scripts\\start-runner.ps1 -Server {} -Mode live -ConfirmLive -VerboseOutput",
                self.agent_token(),
                runner_url
            ),
            "setup_command": ".\\scripts\\install-runner.ps1 -Live",
            "relay": {
                "enabled": relay_enabled,
                "url": relay_url,
                "room": relay_room,
                "runner_code": relay_code,
                "remote_command": remote_command,
            },
        }))
    }

    pub fn set_allow_live(&self, enabled: bool) -> GfResult<Value> {
        self.set_setting("allow_live_send", if enabled { "1" } else { "0" })?;
        Ok(json!({ "allow_live_send": enabled }))
    }

    pub fn regenerate_token(&self) -> GfResult<Value> {
        let token = new_token();
        self.set_setting("runner.token", &token)?;
        Ok(json!({ "agent_token": token }))
    }

    // ------------------------------------------------------------------ harvest
    pub fn harvest_enabled(&self) -> bool {
        self.get_setting("harvest.enabled")
            .map(|value| value != "0")
            .unwrap_or(true)
    }

    pub fn set_harvest_enabled(&self, enabled: bool) -> GfResult<Value> {
        self.set_setting("harvest.enabled", if enabled { "1" } else { "0" })?;
        Ok(json!({ "enabled": enabled }))
    }

    fn harvest_group_counts(&self) -> GfResult<HashMap<String, (i64, i64)>> {
        let connection = self.conn()?;
        let mut statement = connection
            .prepare("SELECT groups_json, status FROM harvested_images WHERE status != 'hidden'")
            .map_err(json_error)?;
        let mut rows = statement.query([]).map_err(json_error)?;
        let mut counts: HashMap<String, (i64, i64)> = HashMap::new();
        while let Some(row) = rows.next().map_err(json_error)? {
            let groups = json_load(Some(&row_string(row, "groups_json")), json!([]));
            for name in groups.as_array().cloned().unwrap_or_default() {
                let Some(name) = name.as_str() else {
                    continue;
                };
                let entry = counts.entry(name.to_string()).or_insert((0, 0));
                entry.1 += 1;
                if row_string(row, "status") == "new" {
                    entry.0 += 1;
                }
            }
        }
        Ok(counts)
    }

    fn watch_public(&self, row: &Row<'_>, counts: &HashMap<String, (i64, i64)>) -> Value {
        let name = row_string(row, "name");
        let (new_count, total_count) = counts.get(&name).copied().unwrap_or((0, 0));
        json!({
            "id": row_string(row, "id"),
            "name": name,
            "enabled": row_i64(row, "enabled", 1) != 0,
            "interval_minutes": row_i64(row, "interval_minutes", 8),
            "last_scan_at": row_optional_string(row, "last_scan_at"),
            "scan_requested_at": row_optional_string(row, "scan_requested_at"),
            "last_result": row_string(row, "last_result"),
            "last_error": row_string(row, "last_error"),
            "created_at": row_string(row, "created_at"),
            "new_count": new_count,
            "total_count": total_count,
        })
    }

    pub fn list_watch_groups(&self) -> GfResult<Vec<Value>> {
        let counts = self.harvest_group_counts()?;
        let connection = self.conn()?;
        let mut statement = connection
            .prepare("SELECT * FROM watch_groups ORDER BY created_at ASC")
            .map_err(json_error)?;
        let mut rows = statement.query([]).map_err(json_error)?;
        let mut items = Vec::new();
        while let Some(row) = rows.next().map_err(json_error)? {
            items.push(self.watch_public(row, &counts));
        }
        Ok(items)
    }

    pub fn add_watch_group(&self, name: &str, interval_minutes: i64) -> GfResult<Value> {
        let clean = clean_name(name, 80);
        if clean.is_empty() {
            return Err("群名不能为空".into());
        }
        let interval = interval_minutes.clamp(2, 240);
        let now = now_iso();
        let connection = self.conn()?;
        let existing: Option<String> = connection
            .query_row("SELECT id FROM watch_groups WHERE name = ?1", [&clean], |row| row.get(0))
            .optional()
            .map_err(json_error)?;
        let id = if let Some(id) = existing {
            connection
                .execute(
                    "UPDATE watch_groups SET enabled = 1, interval_minutes = ?1,
                        scan_requested_at = ?2 WHERE id = ?3",
                    params![interval, now, id],
                )
                .map_err(json_error)?;
            id
        } else {
            let id = new_id("watch");
            connection
                .execute(
                    "INSERT INTO watch_groups
                        (id, name, enabled, interval_minutes, last_scan_at, scan_requested_at,
                         last_result, last_error, created_at)
                     VALUES (?1, ?2, 1, ?3, NULL, ?4, '', '', ?5)",
                    params![id, clean, interval, now, now],
                )
                .map_err(json_error)?;
            id
        };
        let counts = self.harvest_group_counts()?;
        let mut statement = connection
            .prepare("SELECT * FROM watch_groups WHERE id = ?1")
            .map_err(json_error)?;
        let mut rows = statement.query([&id]).map_err(json_error)?;
        let Some(row) = rows.next().map_err(json_error)? else {
            return Err("巡群写入失败".into());
        };
        Ok(self.watch_public(row, &counts))
    }

    pub fn update_watch_group(&self, group_id: &str, params_value: &Value) -> GfResult<Value> {
        let connection = self.conn()?;
        let row = connection
            .query_row("SELECT * FROM watch_groups WHERE id = ?1", [group_id], |row| {
                Ok((
                    row_i64(row, "enabled", 1),
                    row_i64(row, "interval_minutes", 8),
                ))
            })
            .optional()
            .map_err(json_error)?;
        let Some((enabled, interval)) = row else {
            return Err("巡群不存在".into());
        };
        let next_enabled = params_value
            .get("enabled")
            .and_then(|value| value.as_bool())
            .map(i64::from)
            .unwrap_or(enabled);
        let next_interval = params_value
            .get("interval_minutes")
            .and_then(|value| value.as_i64())
            .unwrap_or(interval)
            .clamp(2, 240);
        connection
            .execute(
                "UPDATE watch_groups SET enabled = ?1, interval_minutes = ?2 WHERE id = ?3",
                params![next_enabled, next_interval, group_id],
            )
            .map_err(json_error)?;
        let counts = self.harvest_group_counts()?;
        let mut statement = connection
            .prepare("SELECT * FROM watch_groups WHERE id = ?1")
            .map_err(json_error)?;
        let mut rows = statement.query([group_id]).map_err(json_error)?;
        let Some(row) = rows.next().map_err(json_error)? else {
            return Err("巡群不存在".into());
        };
        Ok(self.watch_public(row, &counts))
    }

    pub fn delete_watch_group(&self, group_id: &str) -> GfResult<Value> {
        let connection = self.conn()?;
        connection
            .execute("DELETE FROM watch_groups WHERE id = ?1", [group_id])
            .map_err(json_error)?;
        Ok(json!({ "ok": true }))
    }

    pub fn scan_harvest(&self, group_id: Option<&str>) -> GfResult<Value> {
        let connection = self.conn()?;
        let changed = if let Some(group_id) = group_id {
            connection
                .execute(
                    "UPDATE watch_groups SET scan_requested_at = ?1 WHERE id = ?2",
                    params![now_iso(), group_id],
                )
                .map_err(json_error)?
        } else {
            connection
                .execute(
                    "UPDATE watch_groups SET scan_requested_at = ?1 WHERE enabled = 1",
                    [now_iso()],
                )
                .map_err(json_error)?
        };
        Ok(json!({ "ok": true, "queued": changed }))
    }

    pub fn due_watch_groups(&self) -> GfResult<Vec<Value>> {
        if !self.harvest_enabled() {
            return Ok(Vec::new());
        }
        let now = Utc::now();
        let connection = self.conn()?;
        let mut statement = connection
            .prepare("SELECT * FROM watch_groups WHERE enabled = 1 ORDER BY created_at ASC")
            .map_err(json_error)?;
        let mut rows = statement.query([]).map_err(json_error)?;
        let mut due = Vec::new();
        while let Some(row) = rows.next().map_err(json_error)? {
            let requested = row_string(row, "scan_requested_at");
            let last = parse_iso(&row_string(row, "last_scan_at"));
            let interval = row_i64(row, "interval_minutes", 8).max(2);
            let is_due = !requested.is_empty()
                || last.is_none()
                || last
                    .map(|time| now - time >= ChronoDuration::minutes(interval))
                    .unwrap_or(true);
            if is_due {
                due.push(json!({
                    "id": row_string(row, "id"),
                    "name": row_string(row, "name"),
                    "interval_minutes": interval,
                    "reason": if requested.is_empty() { "interval" } else { "manual" },
                }));
            }
        }
        Ok(due)
    }

    pub fn report_watch_scan(&self, group_id: &str, ok: bool, message: &str, found: i64) -> GfResult<Value> {
        let result = if ok && found > 0 {
            format!("收下 {found} 张")
        } else if ok {
            "巡完，没有新图".to_string()
        } else {
            String::new()
        };
        let connection = self.conn()?;
        connection
            .execute(
                "UPDATE watch_groups SET last_scan_at = ?1, scan_requested_at = NULL,
                    last_result = ?2, last_error = ?3 WHERE id = ?4",
                params![
                    now_iso(),
                    result,
                    if ok { "" } else { message }.chars().take(300).collect::<String>(),
                    group_id
                ],
            )
            .map_err(json_error)?;
        Ok(json!({ "ok": true }))
    }

    fn harvest_public(&self, row: &Row<'_>) -> GfResult<Value> {
        let asset_id = row_string(row, "asset_id");
        let asset = self.get_asset_row(&asset_id)?.unwrap_or(Value::Null);
        Ok(json!({
            "id": row_string(row, "id"),
            "group_name": row_string(row, "first_group"),
            "groups": json_load(Some(&row_string(row, "groups_json")), json!([])),
            "sender": row_string(row, "sender"),
            "seen_count": row_i64(row, "seen_count", 1),
            "content_hash": row_string(row, "content_hash"),
            "status": row_string(row, "status"),
            "captured_at": row_string(row, "captured_at"),
            "last_seen_at": row_string(row, "last_seen_at"),
            "forwarded_at": row_optional_string(row, "forwarded_at"),
            "asset": asset,
        }))
    }

    pub fn list_harvest_images(
        &self,
        group: Option<&str>,
        scope: &str,
        limit: i64,
    ) -> GfResult<Value> {
        let connection = self.conn()?;
        let mut statement = connection
            .prepare("SELECT * FROM harvested_images ORDER BY captured_at DESC LIMIT 500")
            .map_err(json_error)?;
        let mut rows = statement.query([]).map_err(json_error)?;
        let mut items = Vec::new();
        let limit = limit.clamp(1, 300) as usize;
        while let Some(row) = rows.next().map_err(json_error)? {
            let status = row_string(row, "status");
            if scope == "new" && status != "new" {
                continue;
            }
            if scope != "new" && status == "hidden" {
                continue;
            }
            if let Some(group) = group {
                let groups = json_load(Some(&row_string(row, "groups_json")), json!([]));
                let matches = groups
                    .as_array()
                    .map(|items| items.iter().any(|name| name.as_str() == Some(group)))
                    .unwrap_or(false);
                if !matches {
                    continue;
                }
            }
            items.push(self.harvest_public(row)?);
            if items.len() >= limit {
                break;
            }
        }
        Ok(json!({ "items": items }))
    }

    pub fn harvest_matches(&self, hash: &str, limit: i64) -> GfResult<Value> {
        if hash.is_empty() {
            return Ok(json!({ "items": [] }));
        }
        let connection = self.conn()?;
        let mut statement = connection
            .prepare("SELECT * FROM harvested_images ORDER BY captured_at DESC LIMIT 500")
            .map_err(json_error)?;
        let mut rows = statement.query([]).map_err(json_error)?;
        let mut matches: Vec<(u32, Value)> = Vec::new();
        while let Some(row) = rows.next().map_err(json_error)? {
            let distance = hash_distance(hash, &row_string(row, "content_hash"));
            if distance <= HARVEST_HASH_DISTANCE {
                matches.push((distance, self.harvest_public(row)?));
            }
        }
        matches.sort_by_key(|(distance, _)| *distance);
        Ok(json!({
            "items": matches
                .into_iter()
                .take(limit.clamp(1, 20) as usize)
                .map(|(_, image)| image)
                .collect::<Vec<_>>()
        }))
    }

    pub fn record_harvest(
        &self,
        asset_id: &str,
        group_name: &str,
        sender: &str,
        captured_at: Option<&str>,
    ) -> GfResult<Value> {
        let group = clean_name(group_name, 80);
        if group.is_empty() {
            return Err("缺少来源群名".into());
        }
        let asset = self
            .get_asset_row(asset_id)?
            .ok_or_else(|| "图片不存在".to_string())?;
        let content_hash = asset["content_hash"].as_str().unwrap_or_default().to_string();
        let now = captured_at
            .filter(|value| parse_iso(value).is_some())
            .map(|value| value.to_string())
            .unwrap_or_else(now_iso);
        let connection = self.conn()?;
        let mut best: Option<(u32, String, String, String)> = None;
        {
            let mut statement = connection
                .prepare("SELECT id, asset_id, content_hash, groups_json FROM harvested_images")
                .map_err(json_error)?;
            let mut rows = statement.query([]).map_err(json_error)?;
            while let Some(row) = rows.next().map_err(json_error)? {
                let row_asset = row_string(row, "asset_id");
                let distance = if row_asset == asset_id {
                    0
                } else {
                    hash_distance(&content_hash, &row_string(row, "content_hash"))
                };
                if distance <= HARVEST_HASH_DISTANCE
                    && best.as_ref().map(|item| distance < item.0).unwrap_or(true)
                {
                    best = Some((
                        distance,
                        row_string(row, "id"),
                        row_string(row, "groups_json"),
                        row_asset,
                    ));
                }
            }
        }
        if let Some((_, harvest_id, groups_json, _)) = best {
            let mut groups = json_load(Some(&groups_json), json!([]));
            if let Some(list) = groups.as_array_mut() {
                if !list.iter().any(|name| name.as_str() == Some(&group)) {
                    list.push(json!(group));
                }
            }
            connection
                .execute(
                    "UPDATE harvested_images SET seen_count = seen_count + 1, last_seen_at = ?1,
                        groups_json = ?2, sender = CASE WHEN sender = '' THEN ?3 ELSE sender END
                     WHERE id = ?4",
                    params![now, json_dump(&groups), clean_name(sender, 60), harvest_id],
                )
                .map_err(json_error)?;
            let image = connection
                .query_row("SELECT * FROM harvested_images WHERE id = ?1", [&harvest_id], |row| {
                    Ok(self.harvest_public(row))
                })
                .map_err(json_error)??;
            return Ok(json!({ "created": false, "image": image }));
        }

        let harvest_id = new_id("pic");
        connection
            .execute(
                "INSERT INTO harvested_images
                    (id, asset_id, content_hash, first_group, sender, groups_json, seen_count,
                     status, captured_at, last_seen_at, forwarded_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, 1, 'new', ?7, ?7, NULL)",
                params![
                    harvest_id,
                    asset_id,
                    content_hash,
                    group,
                    clean_name(sender, 60),
                    json_dump(&json!([group])),
                    now
                ],
            )
            .map_err(json_error)?;
        let image = connection
            .query_row("SELECT * FROM harvested_images WHERE id = ?1", [&harvest_id], |row| {
                Ok(self.harvest_public(row))
            })
            .map_err(json_error)??;
        Ok(json!({ "created": true, "image": image }))
    }

    pub fn update_harvest_status(&self, image_id: &str, status: &str) -> GfResult<Value> {
        if !matches!(status, "new" | "hidden" | "sent") {
            return Err("不支持的状态".into());
        }
        let connection = self.conn()?;
        connection
            .execute(
                "UPDATE harvested_images SET status = ?1 WHERE id = ?2",
                params![status, image_id],
            )
            .map_err(json_error)?;
        let image = connection
            .query_row("SELECT * FROM harvested_images WHERE id = ?1", [image_id], |row| {
                Ok(self.harvest_public(row))
            })
            .optional()
            .map_err(json_error)?;
        image
            .transpose()?
            .ok_or_else(|| "图片不存在".to_string())
    }

    pub fn harvest_to_draft(&self, image_ids: &[String], title: &str) -> GfResult<Value> {
        let mut ordered = Vec::new();
        for id in image_ids {
            if !id.is_empty() && !ordered.contains(id) {
                ordered.push(id.clone());
            }
        }
        if ordered.is_empty() {
            return Err("先挑几张图".into());
        }
        let connection = self.conn()?;
        let mut items = Vec::new();
        let mut groups: Vec<String> = Vec::new();
        for id in &ordered {
            let row = connection
                .query_row(
                    "SELECT asset_id, first_group FROM harvested_images WHERE id = ?1",
                    [id],
                    |row| Ok((row_string(row, "asset_id"), row_string(row, "first_group"))),
                )
                .optional()
                .map_err(json_error)?;
            let Some((asset_id, first_group)) = row else {
                continue;
            };
            items.push(json!({"id": new_id("item"), "type": "image", "asset_id": asset_id}));
            if !first_group.is_empty() && !groups.contains(&first_group) {
                groups.push(first_group);
            }
        }
        if items.is_empty() {
            return Err("这些图已经失效，重新收一次吧".into());
        }
        let clean_title = {
            let value = clean_name(title, MAX_TITLE);
            if !value.is_empty() {
                value
            } else if items.len() > 1 {
                format!("拾图 · {} 张", items.len())
            } else {
                format!("拾图 · {}", text_excerpt(groups.first().map(String::as_str).unwrap_or(""), 16))
            }
        };
        let note = if groups.is_empty() {
            String::new()
        } else {
            format!("从 {} 收来", groups.iter().take(3).cloned().collect::<Vec<_>>().join("、"))
        };
        let draft = self.create_draft(&clean_title, &note, &items, None)?;
        let now = now_iso();
        for id in &ordered {
            connection
                .execute(
                    "UPDATE harvested_images SET status = 'sent', forwarded_at = ?1 WHERE id = ?2",
                    params![now, id],
                )
                .map_err(json_error)?;
        }
        Ok(draft)
    }

    pub fn harvest_overview(&self, group: Option<&str>, scope: &str, limit: i64) -> GfResult<Value> {
        let images = self.list_harvest_images(group, scope, limit)?;
        let connection = self.conn()?;
        let new_count = connection
            .query_row("SELECT COUNT(*) FROM harvested_images WHERE status = 'new'", [], |row| row.get::<_, i64>(0))
            .unwrap_or(0);
        let total = connection
            .query_row("SELECT COUNT(*) FROM harvested_images WHERE status != 'hidden'", [], |row| row.get::<_, i64>(0))
            .unwrap_or(0);
        let watching = connection
            .query_row("SELECT COUNT(*) FROM watch_groups WHERE enabled = 1", [], |row| row.get::<_, i64>(0))
            .unwrap_or(0);
        let last_capture: Option<String> = connection
            .query_row("SELECT MAX(captured_at) FROM harvested_images", [], |row| {
                row.get::<_, Option<String>>(0)
            })
            .map_err(json_error)?;
        Ok(json!({
            "settings": { "enabled": self.harvest_enabled() },
            "stats": {
                "new": new_count,
                "total": total,
                "watching": watching,
                "last_capture_at": last_capture,
            },
            "groups": self.list_watch_groups()?,
            "images": images["items"],
        }))
    }
}

impl Store {
    /// The complete pane RPC surface. The host owns method names and argument
    /// shapes; the panel cannot name a Tauri command or a filesystem path.
    pub fn rpc(&self, method: &str, params: &Value) -> GfResult<Value> {
        match method {
            "dashboard" => self.dashboard(),
            "clips" => self.list_clips(p_i64(params, "limit", 100)),
            "addTextClip" => {
                let source = p_str(params, "source");
                self.add_text_clip(
                    &p_str(params, "text"),
                    if source.is_empty() { "manual" } else { source.as_str() },
                )
            }
            "addImageClip" => self.add_image_clip(params),
            "addImageClips" => self.add_image_clips(params),
            "deleteClip" => self.delete_clip(&p_str(params, "id")),
            "assetData" => self.asset_data(
                &p_str(params, "id"),
                if p_str(params, "variant") == "thumb" {
                    "thumb"
                } else {
                    "full"
                },
            ),
            "assetsData" => {
                let ids = p_strings(params, "ids");
                self.assets_data(
                    &ids,
                    if p_str(params, "variant") == "thumb" {
                        "thumb"
                    } else {
                        "full"
                    },
                )
            }
            "drafts" => self.list_drafts(p_i64(params, "limit", 100)),
            "draft" => self
                .get_draft(&p_str(params, "id"))?
                .ok_or_else(|| "编排不存在".to_string()),
            "createDraft" => {
                let items = params
                    .get("items")
                    .and_then(|value| value.as_array())
                    .cloned()
                    .unwrap_or_default();
                self.create_draft(
                    &p_str(params, "title"),
                    &p_str(params, "note"),
                    &items,
                    params.get("settings"),
                )
            }
            "draftFromClips" => self.create_draft_from_clips(
                &p_strings(params, "clip_ids"),
                &p_str(params, "title"),
                &p_str(params, "note"),
            ),
            "updateDraft" => self.update_draft(&p_str(params, "id"), params),
            "duplicateDraft" => self.duplicate_draft(&p_str(params, "id")),
            "deleteDraft" => self.delete_draft(&p_str(params, "id")),
            "groups" => self.list_groups(),
            "createGroup" => self.add_group(
                &p_str(params, "name"),
                &p_str(params, "note"),
                params.get("enabled").and_then(|value| value.as_bool()).unwrap_or(true),
            ),
            "updateGroup" => self.update_group(&p_str(params, "id"), params),
            "deleteGroup" => self.delete_group(&p_str(params, "id")),
            "avatarData" => self.avatar_data(&p_str(params, "id")),
            "avatarsData" => self.avatars_data(&p_strings(params, "ids")),
            "batches" => self.list_batches(
                p_i64(params, "limit", 50),
                params.get("include_jobs").and_then(|value| value.as_bool()).unwrap_or(false),
            ),
            "batch" => self
                .get_batch(&p_str(params, "id"), true)?
                .ok_or_else(|| "批次不存在".to_string()),
            "createBatch" => {
                let mode = p_str(params, "execution_mode");
                self.create_batch(
                    &p_str(params, "draft_id"),
                    &p_strings(params, "group_ids"),
                    params.get("settings"),
                    if mode.is_empty() { "simulated" } else { mode.as_str() },
                )
            }
            "send" => self.quick_send(params),
            "startBatch" => {
                if !params.get("confirm").and_then(|value| value.as_bool()).unwrap_or(false) {
                    return Err("发送前需要二次确认".into());
                }
                self.start_batch(
                    &p_str(params, "id"),
                    p_opt_str(params, "scheduled_at").as_deref().filter(|value| !value.is_empty()),
                )
            }
            "pauseBatch" => self.pause_batch(&p_str(params, "id")),
            "resumeBatch" => self.resume_batch(&p_str(params, "id")),
            "cancelBatch" => self.cancel_batch(&p_str(params, "id")),
            "retryBatch" => self.retry_failed(&p_str(params, "id")),
            "rebuildBatch" => self.rebuild_batch(
                &p_str(params, "id"),
                p_opt_str(params, "mode")
                    .as_deref()
                    .filter(|value| !value.is_empty()),
            ),
            "events" => self.list_events(p_i64(params, "limit", 100)),
            "batchEvents" => self.list_batch_events(
                &p_str(params, "id"),
                p_i64(params, "limit", 60),
            ),
            "agents" => Ok(json!({ "items": self.list_agents()? })),
            "harvest" => {
                let scope = p_str(params, "scope");
                let group = p_opt_str(params, "group");
                self.harvest_overview(
                    group.as_deref().filter(|value| !value.is_empty()),
                    if scope.is_empty() { "all" } else { scope.as_str() },
                    p_i64(params, "limit", 80),
                )
            }
            "addWatchGroup" => self.add_watch_group(
                &p_str(params, "name"),
                p_i64(params, "interval_minutes", 8),
            ),
            "updateWatchGroup" => self.update_watch_group(&p_str(params, "id"), params),
            "deleteWatchGroup" => self.delete_watch_group(&p_str(params, "id")),
            "setHarvestEnabled" => self.set_harvest_enabled(
                params.get("enabled").and_then(|value| value.as_bool()).unwrap_or(true),
            ),
            "scanHarvest" => self.scan_harvest(
                p_opt_str(params, "group_id").as_deref().filter(|value| !value.is_empty()),
            ),
            "hideHarvestImage" => self.update_harvest_status(&p_str(params, "id"), "hidden"),
            "keepHarvestImage" => self.update_harvest_status(&p_str(params, "id"), "new"),
            "harvestToDraft" => self.harvest_to_draft(
                &p_strings(params, "image_ids"),
                &p_str(params, "title"),
            ),
            "harvestMatches" => self.harvest_matches(&p_str(params, "hash"), p_i64(params, "limit", 8)),
            "pauseAll" => Ok(json!({ "ok": true, "paused_batches": self.pause_all()? })),
            "setAllowLive" => self.set_allow_live(
                params.get("enabled").and_then(|value| value.as_bool()).unwrap_or(false),
            ),
            "regenerateToken" => self.regenerate_token(),
            other => Err(format!("不支持的 groupferry 方法：{other}")),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::{ImageFormat, Rgb, RgbImage};
    use std::io::Cursor;

    fn test_store() -> (Store, PathBuf) {
        let root = std::env::temp_dir().join(format!("groupferry-test-{}", new_id("run")));
        let store = Store::open(root.clone()).expect("open temp store");
        (store, root)
    }

    #[test]
    fn group_avatar_is_stored_and_served_by_id() {
        let (store, root) = test_store();
        let group = store
            .rpc(
                "createGroup",
                &json!({ "name": "头像群", "note": "", "enabled": true }),
            )
            .expect("create group");
        let group_id = group["id"].as_str().expect("group id").to_string();
        assert_eq!(group["has_avatar"], json!(false));

        let image = RgbImage::from_fn(64, 64, |x, y| {
            if (x / 8 + y / 8) % 2 == 0 {
                Rgb([210, 80, 60])
            } else {
                Rgb([40, 120, 190])
            }
        });
        let mut png = Vec::new();
        image::DynamicImage::ImageRgb8(image)
            .write_to(&mut Cursor::new(&mut png), ImageFormat::Png)
            .expect("encode avatar png");

        assert!(store
            .save_group_avatar("头像群", &png)
            .expect("save avatar"));
        assert!(!store
            .save_group_avatar("不存在的群", &png)
            .expect("ignore unknown group"));

        let groups = store.rpc("groups", &json!({})).expect("groups");
        let saved = groups["items"]
            .as_array()
            .expect("group items")
            .iter()
            .find(|item| item["id"] == json!(group_id))
            .expect("avatar group");
        assert_eq!(saved["has_avatar"], json!(true));
        assert!(saved["avatar_updated_at"].is_string());

        let data = store
            .rpc("avatarsData", &json!({ "ids": [group_id] }))
            .expect("avatars");
        let encoded = data[&group_id]["base64"].as_str().expect("avatar bytes");
        let bytes = BASE64.decode(encoded).expect("base64 avatar");
        let restored = image::load_from_memory(&bytes).expect("decode stored avatar");
        assert_eq!(restored.width(), media::AVATAR_SIDE);
        assert_eq!(restored.height(), media::AVATAR_SIDE);

        let svg = b"<svg/>";
        assert!(store.save_group_avatar("头像群", svg).is_err());

        let avatar_path = root.join("avatars").join(format!("{group_id}.jpg"));
        assert!(avatar_path.exists());
        store
            .rpc("deleteGroup", &json!({ "id": group_id }))
            .expect("delete group");
        assert!(!avatar_path.exists());
        let after = store
            .rpc("avatarsData", &json!({ "ids": [group_id] }))
            .expect("avatars after delete");
        assert!(after[&group_id].is_null());

        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn text_batch_image_and_harvest_flow() {
        let (store, root) = test_store();
        let group = store
            .rpc(
                "createGroup",
                &json!({ "name": "测试群", "note": "本地测试", "enabled": true }),
            )
            .expect("create group");
        let group_id = group["id"].as_str().expect("group id").to_string();
        assert_eq!(group["enabled"], json!(true));

        let batch = store
            .rpc(
                "send",
                &json!({
                    "items": [{ "type": "text", "text": "群渡宿主链路测试", "mode": "merge" }],
                    "group_ids": [group_id],
                    "execution_mode": "simulated"
                }),
            )
            .expect("quick send");
        let batch_id = batch["id"].as_str().expect("batch id").to_string();
        assert_eq!(batch["total"].as_i64(), Some(1));
        assert!(matches!(
            batch["status"].as_str(),
            Some("queued") | Some("running") | Some("scheduled")
        ));
        let paused = store
            .rpc("pauseBatch", &json!({ "id": batch_id }))
            .expect("pause batch");
        assert_eq!(paused["status"].as_str(), Some("paused"));
        let resumed = store
            .rpc("resumeBatch", &json!({ "id": batch_id }))
            .expect("resume batch");
        assert!(matches!(
            resumed["status"].as_str(),
            Some("queued") | Some("running") | Some("scheduled")
        ));

        let image = RgbImage::from_fn(48, 32, |x, y| Rgb([x as u8, y as u8, 128]));
        let mut bytes = Vec::new();
        image
            .write_to(&mut Cursor::new(&mut bytes), ImageFormat::Png)
            .expect("encode png");
        let clip = store
            .rpc(
                "addImageClip",
                &json!({ "name": "sample.png", "data": BASE64.encode(&bytes) }),
            )
            .expect("add image clip");
        let asset_id = clip["asset"]["id"].as_str().expect("asset id").to_string();
        assert_eq!(clip["asset"]["mime"], json!("image/png"));
        let thumb = store
            .rpc("assetData", &json!({ "id": asset_id, "variant": "thumb" }))
            .expect("thumb");
        assert!(!thumb["base64"].as_str().unwrap_or_default().is_empty());

        let harvested = store
            .record_harvest(&asset_id, "拾图群", "群友", None)
            .expect("record harvest");
        let harvest_id = harvested["image"]["id"]
            .as_str()
            .expect("harvest id")
            .to_string();
        let overview = store
            .rpc("harvest", &json!({ "scope": "all", "limit": 20 }))
            .expect("harvest overview");
        assert_eq!(overview["stats"]["total"].as_i64(), Some(1));
        let draft = store
            .rpc(
                "harvestToDraft",
                &json!({ "image_ids": [harvest_id], "title": "拾图草稿" }),
            )
            .expect("harvest to draft");
        assert_eq!(draft["title"].as_str(), Some("拾图草稿"));
        assert_eq!(draft["items"].as_array().map(Vec::len), Some(1));

        let first_token = store.agent_token();
        let changed = store.rpc("regenerateToken", &json!({})).expect("token");
        assert_ne!(changed["agent_token"].as_str(), Some(first_token.as_str()));

        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn rebuild_batch_can_switch_between_merge_and_single() {
        let (store, root) = test_store();
        let first = store
            .rpc(
                "createGroup",
                &json!({ "name": "重建甲群", "note": "", "enabled": true }),
            )
            .expect("create first group");
        let second = store
            .rpc(
                "createGroup",
                &json!({ "name": "重建乙群", "note": "", "enabled": true }),
            )
            .expect("create second group");
        let group_ids = json!([
            first["id"].as_str().unwrap(),
            second["id"].as_str().unwrap()
        ]);
        let batch = store
            .rpc(
                "send",
                &json!({
                    "items": [
                        { "type": "text", "text": "第一条", "mode": "merge" },
                        { "type": "text", "text": "第二条", "mode": "merge" }
                    ],
                    "group_ids": group_ids,
                    "execution_mode": "simulated"
                }),
            )
            .expect("quick send");
        let batch_id = batch["id"].as_str().expect("batch id").to_string();
        store
            .rpc("cancelBatch", &json!({ "id": batch_id }))
            .expect("cancel batch");

        let single = store
            .rpc("rebuildBatch", &json!({ "id": batch_id, "mode": "single" }))
            .expect("rebuild as single");
        assert_eq!(single["status"], json!("ready"));
        assert!(single["title"].as_str().unwrap_or_default().ends_with("重建（单发）"));
        assert!(single["content"]
            .as_array()
            .expect("content")
            .iter()
            .all(|item| item["mode"] == json!("single")));

        let kept = store
            .rpc("rebuildBatch", &json!({ "id": batch_id, "mode": "keep" }))
            .expect("rebuild keeping mode");
        assert!(kept["content"]
            .as_array()
            .expect("content")
            .iter()
            .all(|item| item["mode"] == json!("merge")));
        assert!(!kept["title"].as_str().unwrap_or_default().contains("单发"));

        let rejected = store.rpc("rebuildBatch", &json!({ "id": batch_id, "mode": "bulk" }));
        assert!(rejected.is_err());

        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn reopening_store_cancels_legacy_simulated_batches_only() {
        let (store, root) = test_store();
        let group = store
            .rpc(
                "createGroup",
                &json!({ "name": "升级迁移群", "note": "", "enabled": true }),
            )
            .expect("create group");
        let group_id = group["id"].as_str().expect("group id").to_string();
        store
            .rpc("setAllowLive", &json!({ "enabled": true }))
            .expect("enable live switch");
        let old = store
            .rpc(
                "send",
                &json!({
                    "items": [{ "type": "text", "text": "旧版演练", "mode": "merge" }],
                    "group_ids": [group_id.clone()],
                    "execution_mode": "simulated"
                }),
            )
            .expect("create legacy simulated batch");
        let live = store
            .rpc(
                "send",
                &json!({
                    "items": [{ "type": "text", "text": "当前真实发送", "mode": "merge" }],
                    "group_ids": [group_id],
                    "execution_mode": "live"
                }),
            )
            .expect("create live batch");
        let old_id = old["id"].as_str().expect("old batch id").to_string();
        let live_id = live["id"].as_str().expect("live batch id").to_string();
        drop(store);

        let store = Store::open(root.clone()).expect("reopen store");
        let old = store
            .get_batch(&old_id, true)
            .expect("read old batch")
            .expect("old batch exists");
        assert_eq!(old["status"], json!("cancelled"));
        assert_eq!(old["jobs"][0]["status"], json!("cancelled"));
        let events = store
            .rpc("batchEvents", &json!({ "id": old_id, "limit": 20 }))
            .expect("old events");
        assert!(events["items"]
            .as_array()
            .expect("event items")
            .iter()
            .any(|item| item["type"] == json!("batch.legacy_simulated_cancelled")));

        let live = store
            .get_batch(&live_id, false)
            .expect("read live batch")
            .expect("live batch exists");
        assert!(matches!(
            live["status"].as_str(),
            Some("queued") | Some("scheduled")
        ));
        assert_eq!(
            store
                .retire_legacy_simulated_batches()
                .expect("repeat migration"),
            0
        );

        drop(store);
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn business_flow_group_to_sent_keeps_queue_mode_and_events() {
        let (store, root) = test_store();

        let group = store
            .rpc(
                "createGroup",
                &json!({ "name": "全流程测试群", "note": "", "enabled": true }),
            )
            .expect("create group");
        let group_id = group["id"].as_str().expect("group id").to_string();

        // Live sends stay closed until the controller switch is on.
        let blocked = store
            .rpc(
                "send",
                &json!({
                    "items": [{ "type": "text", "text": "全流程内容", "mode": "merge" }],
                    "group_ids": [group_id.clone()],
                    "execution_mode": "live"
                }),
            )
            .expect_err("live must be blocked");
        assert!(blocked.contains("FORBIDDEN"), "{blocked}");
        store
            .rpc("setAllowLive", &json!({ "enabled": true }))
            .expect("enable live switch");

        let batch = store
            .rpc(
                "send",
                &json!({
                    "items": [{ "type": "text", "text": "全流程内容", "mode": "merge" }],
                    "group_ids": [group_id],
                    "execution_mode": "simulated",
                    "settings": { "group_gap_ms": [300, 300] }
                }),
            )
            .expect("simulated quick send");
        let batch_id = batch["id"].as_str().expect("batch id").to_string();
        assert_eq!(batch["total"], json!(1));
        assert_eq!(batch["execution_mode"], json!("simulated"));

        // A live runner must never consume a simulated job.
        assert!(store
            .claim_job("agent-live-flow", "live")
            .expect("live claim")
            .is_none());

        // Heartbeat carries the group list that the runner scanned.
        let agent = store
            .heartbeat_agent(
                "agent-sim-flow",
                "演练执行端",
                "simulated",
                "0.3.0",
                &json!({ "text": true }),
                &["全流程测试群".to_string()],
            )
            .expect("heartbeat");
        assert_eq!(agent["status"], json!("online"));
        let groups = store.rpc("groups", &json!({})).expect("groups");
        assert!(groups["items"]
            .as_array()
            .expect("group items")
            .iter()
            .any(|item| item["name"] == json!("全流程测试群")));

        let job = store
            .claim_job("agent-sim-flow", "simulated")
            .expect("claim")
            .expect("job available");
        let job_id = job["id"].as_str().expect("job id").to_string();
        assert_eq!(job["group_name"], json!("全流程测试群"));
        assert_eq!(job["payload"]["items"][0]["text"], json!("全流程内容"));
        assert_eq!(job["server_asset_url"], json!("/api/runner/assets/{asset_id}"));

        let running = store
            .get_batch(&batch_id, true)
            .expect("batch")
            .expect("batch exists");
        assert_eq!(running["status"], json!("running"));

        store
            .job_progress(&job_id, "正在输入", "info", &json!({ "step": 1 }))
            .expect("progress");
        let done = store
            .complete_job(&job_id, "sent", None, &json!({ "items": 1 }))
            .expect("complete");
        assert_eq!(done["status"], json!("done"));
        assert_eq!(done["sent"], json!(1));
        assert_eq!(done["progress"], json!(100.0));

        // A repeated completion from the runner is idempotent.
        let again = store
            .complete_job(&job_id, "sent", None, &json!({}))
            .expect("repeat complete");
        assert_eq!(again["status"], json!("done"));

        let events = store
            .rpc("batchEvents", &json!({ "id": batch_id, "limit": 50 }))
            .expect("events");
        let kinds: Vec<String> = events["items"]
            .as_array()
            .expect("event items")
            .iter()
            .filter_map(|item| item["type"].as_str().map(str::to_string))
            .collect();
        for expected in [
            "batch.created",
            "batch.started",
            "job.started",
            "job.progress",
            "job.sent",
        ] {
            assert!(kinds.iter().any(|kind| kind == expected), "missing {expected}: {kinds:?}");
        }

        let dashboard = store.rpc("dashboard", &json!({})).expect("dashboard");
        assert!(dashboard["recent_batches"]
            .as_array()
            .expect("recent batches")
            .iter()
            .any(|item| item["id"] == json!(batch_id)));

        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn business_flow_failed_job_can_be_retried() {
        let (store, root) = test_store();
        let group = store
            .rpc(
                "createGroup",
                &json!({ "name": "失败重试群", "note": "", "enabled": true }),
            )
            .expect("create group");
        let batch = store
            .rpc(
                "send",
                &json!({
                    "items": [{ "type": "text", "text": "重试内容", "mode": "merge" }],
                    "group_ids": [group["id"].clone()],
                    "execution_mode": "simulated",
                    "settings": { "group_gap_ms": [300, 300] }
                }),
            )
            .expect("quick send");
        let batch_id = batch["id"].as_str().expect("batch id").to_string();

        let job = store
            .claim_job("agent-sim-retry", "simulated")
            .expect("claim")
            .expect("job available");
        let job_id = job["id"].as_str().expect("job id").to_string();
        let failed = store
            .complete_job(&job_id, "failed", Some("找不到群"), &json!({}))
            .expect("complete failed");
        assert_eq!(failed["status"], json!("partial"));
        assert_eq!(failed["counts"]["failed"], json!(1));

        let retried = store
            .rpc("retryBatch", &json!({ "id": batch_id }))
            .expect("retry batch");
        assert_eq!(retried["status"], json!("queued"));

        let again = store
            .claim_job("agent-sim-retry", "simulated")
            .expect("claim retry")
            .expect("retried job available");
        assert_eq!(again["attempts"], json!(2));
        let done = store
            .complete_job(&job_id, "sent", None, &json!({}))
            .expect("complete retried");
        assert_eq!(done["status"], json!("done"));
        assert_eq!(done["sent"], json!(1));

        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn complete_sync_prunes_stale_wechat_groups_but_keeps_manual_ones() {
        let (store, root) = test_store();
        store
            .rpc(
                "createGroup",
                &json!({ "name": "手动保留群", "note": "", "enabled": true }),
            )
            .expect("manual group");
        store
            .sync_groups(
                &["带过最差的一届".to_string(), "赛博斗群".to_string()],
                false,
            )
            .expect("seed sync");
        store
            .add_watch_group("带过最差的一届", 8)
            .expect("watch stale group");

        // A runner that only sees recent chats must not delete anything.
        store
            .sync_groups(&["赛博斗群".to_string()], false)
            .expect("partial sync");
        let names = |store: &Store| -> Vec<String> {
            let groups = store.rpc("groups", &json!({})).expect("groups");
            groups["items"]
                .as_array()
                .expect("items")
                .iter()
                .map(|item| item["name"].as_str().unwrap_or_default().to_string())
                .collect()
        };
        assert!(names(&store).contains(&"带过最差的一届".to_string()));

        // A full picker list is authoritative: stale WeChat groups go away,
        // manual groups and their watches stay.
        store
            .sync_groups(
                &["你们是我带过最差的一届".to_string(), "萍子GVG赛博斗蛐蛐群".to_string()],
                true,
            )
            .expect("complete sync");
        let after = names(&store);
        assert!(after.contains(&"你们是我带过最差的一届".to_string()));
        assert!(after.contains(&"萍子GVG赛博斗蛐蛐群".to_string()));
        assert!(after.contains(&"手动保留群".to_string()));
        assert!(!after.contains(&"带过最差的一届".to_string()));
        assert!(!after.contains(&"赛博斗群".to_string()));
        let harvest = store
            .rpc("harvest", &json!({ "scope": "all" }))
            .expect("harvest");
        assert!(harvest["groups"]
            .as_array()
            .expect("watch items")
            .iter()
            .all(|item| item["name"] != json!("带过最差的一届")));

        let _ = std::fs::remove_dir_all(root);
    }
}
