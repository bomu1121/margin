//! Token-protected loopback API for the existing GroupFerry runner.
//!
//! The panel never calls this server; it exists so the Python WeChat adapter
//! can keep claiming jobs without embedding Python in the host. Binding to
//! 127.0.0.1, and requiring the token on every endpoint, keeps the console's
//! "no public listener" rule intact.

use std::sync::Arc;

use axum::body::Body;
use axum::extract::{DefaultBodyLimit, Multipart, Path as AxumPath, State};
use axum::http::{
    HeaderMap, HeaderValue, StatusCode,
    header::{CACHE_CONTROL, CONTENT_TYPE},
};
use axum::response::{IntoResponse, Response};
use base64::{engine::general_purpose::STANDARD as BASE64, Engine as _};
use axum::routing::{get, post};
use axum::{Json, Router};
use serde::Deserialize;
use serde_json::{json, Value};

use super::*;

#[derive(Deserialize)]
struct HeartbeatBody {
    agent_id: String,
    name: String,
    mode: String,
    #[serde(default)]
    version: String,
    #[serde(default = "default_object")]
    capabilities: Value,
    #[serde(default)]
    groups: Vec<String>,
}

#[derive(Deserialize)]
struct ClaimBody {
    agent_id: String,
    #[allow(dead_code)]
    name: String,
    mode: String,
}

#[derive(Deserialize)]
struct ProgressBody {
    message: String,
    #[serde(default = "default_level")]
    level: String,
    #[serde(default = "default_object")]
    payload: Value,
}

#[derive(Deserialize)]
struct CompleteBody {
    status: String,
    #[serde(default)]
    error: Option<String>,
    #[serde(default = "default_object")]
    detail: Value,
}

#[derive(Deserialize)]
struct HarvestReportBody {
    group_id: String,
    #[serde(default = "default_true")]
    ok: bool,
    #[serde(default)]
    message: String,
    #[serde(default)]
    found: i64,
}

#[derive(Deserialize)]
struct LoginUpdateBody {
    session_id: String,
    status: String,
    #[serde(default)]
    message: String,
    #[serde(default)]
    image_base64: String,
    #[serde(default)]
    image_hash: String,
    #[serde(default)]
    width: i64,
    #[serde(default)]
    height: i64,
    #[serde(default)]
    agent_id: String,
}

#[derive(Deserialize)]
struct GroupAvatarBody {
    #[serde(default)]
    name: String,
    #[serde(default)]
    image_base64: String,
}

#[derive(Deserialize)]
struct GroupReportBody {
    #[serde(default)]
    names: Vec<String>,
    #[serde(default)]
    avatars: Vec<GroupAvatarBody>,
    #[serde(default)]
    agent_id: String,
    #[serde(default)]
    error: String,
    #[serde(default)]
    complete: bool,
}

// The runner scans at most 120 groups per sync, so accept one avatar each.
const MAX_GROUP_AVATARS: usize = 120;

fn default_level() -> String {
    "info".into()
}

fn default_true() -> bool {
    true
}

fn default_object() -> Value {
    json!({})
}

pub fn start(service: Arc<GroupFerryService>) {
    tauri::async_runtime::spawn(async move {
        let listener = match tokio::net::TcpListener::bind(("127.0.0.1", 8788)).await {
            Ok(listener) => listener,
            Err(error) => {
                log::warn!("GroupFerry runner port 8788 unavailable, falling back: {error}");
                match tokio::net::TcpListener::bind(("127.0.0.1", 0)).await {
                    Ok(listener) => listener,
                    Err(error) => {
                        log::error!("GroupFerry runner listener unavailable: {error}");
                        return;
                    }
                }
            }
        };
        let port = listener
            .local_addr()
            .map(|address| address.port())
            .unwrap_or_default();
        service.set_http_port(port);
        log::info!("GroupFerry runner listening on 127.0.0.1:{port}");
        service.start_relay();

        let app = Router::new()
            .route("/api/health", get(health))
            .route("/api/runner/heartbeat", post(heartbeat))
            .route("/api/runner/claim", post(claim))
            .route("/api/runner/assets/{asset_id}", get(asset))
            .route("/api/runner/jobs/{job_id}/progress", post(progress))
            .route("/api/runner/jobs/{job_id}/complete", post(complete))
            .route("/api/runner/harvest/pending", get(harvest_pending))
            .route("/api/runner/harvest/report", post(harvest_report))
            .route("/api/runner/harvest/collect", post(harvest_collect))
            .route("/api/runner/login", get(login_pending))
            .route("/api/runner/login/update", post(login_update))
            .route("/api/runner/groups", get(groups_pending))
            .route("/api/runner/groups/report", post(groups_report))
            .layer(DefaultBodyLimit::max(
                MAX_UPLOAD_BYTES + 2 * 1024 * 1024,
            ))
            .with_state(service);

        if let Err(error) = axum::serve(listener, app).await {
            log::error!("GroupFerry runner server stopped: {error}");
        }
    });
}

fn authorized(service: &GroupFerryService, headers: &HeaderMap) -> Result<(), Response> {
    let supplied = headers
        .get("x-agent-token")
        .and_then(|value| value.to_str().ok())
        .unwrap_or_default();
    let expected = service.store.agent_token();
    if expected.is_empty() || supplied != expected {
        return Err(error_response(
            StatusCode::UNAUTHORIZED,
            "执行端令牌无效；请在群渡插件里复制新的启动命令",
        ));
    }
    Ok(())
}

fn ok(value: Value) -> Response {
    Json(value).into_response()
}

fn secure_ok(value: Value) -> Response {
    (
        [(CACHE_CONTROL, "no-store, max-age=0")],
        Json(value),
    )
        .into_response()
}

fn error_response(status: StatusCode, message: impl Into<String>) -> Response {
    (status, Json(json!({ "detail": message.into() }))).into_response()
}

fn map_error(error: String) -> Response {
    if let Some(message) = error.strip_prefix("FORBIDDEN:") {
        error_response(StatusCode::FORBIDDEN, message.trim())
    } else if error.contains("不存在") {
        error_response(StatusCode::NOT_FOUND, error)
    } else {
        error_response(StatusCode::BAD_REQUEST, error)
    }
}

async fn health() -> Response {
    ok(json!({ "ok": true, "name": "群渡 GroupFerry", "version": VERSION }))
}

async fn heartbeat(
    State(service): State<Arc<GroupFerryService>>,
    headers: HeaderMap,
    Json(body): Json<HeartbeatBody>,
) -> Response {
    if let Err(response) = authorized(&service, &headers) {
        return response;
    }
    if body.agent_id.len() < 3 || body.agent_id.len() > 100 || body.name.trim().is_empty() {
        return error_response(StatusCode::BAD_REQUEST, "执行端 id 或名称不合法");
    }
    match service.store.heartbeat_agent(
        &body.agent_id,
        &body.name,
        &body.mode,
        if body.version.is_empty() { "0.3.0" } else { &body.version },
        &body.capabilities,
        &body.groups,
    ) {
        Ok(agent) => ok(json!({ "ok": true, "agent": agent })),
        Err(error) => map_error(error),
    }
}

async fn claim(
    State(service): State<Arc<GroupFerryService>>,
    headers: HeaderMap,
    Json(body): Json<ClaimBody>,
) -> Response {
    if let Err(response) = authorized(&service, &headers) {
        return response;
    }
    match service.store.claim_job(&body.agent_id, &body.mode) {
        Ok(job) => ok(json!({ "job": job })),
        Err(error) => map_error(error),
    }
}

async fn asset(
    State(service): State<Arc<GroupFerryService>>,
    headers: HeaderMap,
    AxumPath(asset_id): AxumPath<String>,
) -> Response {
    if let Err(response) = authorized(&service, &headers) {
        return response;
    }
    let Ok(connection) = service.store.conn() else {
        return error_response(StatusCode::INTERNAL_SERVER_ERROR, "数据库不可用");
    };
    let row: Option<(String, String)> = connection
        .query_row(
            "SELECT filename, mime FROM assets WHERE id = ?1",
            [&asset_id],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .optional()
        .ok()
        .flatten();
    let Some((filename, mime)) = row else {
        return error_response(StatusCode::NOT_FOUND, "图片不存在");
    };
    let Ok(bytes) = std::fs::read(service.store.asset_dir.join(filename)) else {
        return error_response(StatusCode::NOT_FOUND, "图片文件已丢失");
    };
    let mut response = Response::new(Body::from(bytes));
    response.headers_mut().insert(
        CONTENT_TYPE,
        HeaderValue::from_str(&mime).unwrap_or_else(|_| HeaderValue::from_static("application/octet-stream")),
    );
    response
}

async fn progress(
    State(service): State<Arc<GroupFerryService>>,
    headers: HeaderMap,
    AxumPath(job_id): AxumPath<String>,
    Json(body): Json<ProgressBody>,
) -> Response {
    if let Err(response) = authorized(&service, &headers) {
        return response;
    }
    if body.message.trim().is_empty() {
        return error_response(StatusCode::BAD_REQUEST, "进度消息不能为空");
    }
    match service
        .store
        .job_progress(&job_id, &body.message, &body.level, &body.payload)
    {
        Ok(()) => ok(json!({ "ok": true })),
        Err(error) => map_error(error),
    }
}

async fn complete(
    State(service): State<Arc<GroupFerryService>>,
    headers: HeaderMap,
    AxumPath(job_id): AxumPath<String>,
    Json(body): Json<CompleteBody>,
) -> Response {
    if let Err(response) = authorized(&service, &headers) {
        return response;
    }
    match service.store.complete_job(
        &job_id,
        &body.status,
        body.error.as_deref(),
        &body.detail,
    ) {
        Ok(batch) => ok(json!({ "ok": true, "batch": batch })),
        Err(error) => map_error(error),
    }
}

async fn harvest_pending(
    State(service): State<Arc<GroupFerryService>>,
    headers: HeaderMap,
) -> Response {
    if let Err(response) = authorized(&service, &headers) {
        return response;
    }
    match service.store.due_watch_groups() {
        Ok(due) => ok(json!({
            "enabled": service.store.harvest_enabled(),
            "groups": due.into_iter().take(3).collect::<Vec<_>>(),
        })),
        Err(error) => map_error(error),
    }
}

async fn harvest_report(
    State(service): State<Arc<GroupFerryService>>,
    headers: HeaderMap,
    Json(body): Json<HarvestReportBody>,
) -> Response {
    if let Err(response) = authorized(&service, &headers) {
        return response;
    }
    if body.group_id.len() < 3 || body.group_id.len() > 100 {
        return error_response(StatusCode::BAD_REQUEST, "巡群 id 不合法");
    }
    match service
        .store
        .report_watch_scan(&body.group_id, body.ok, &body.message, body.found)
    {
        Ok(result) => ok(result),
        Err(error) => map_error(error),
    }
}

async fn harvest_collect(
    State(service): State<Arc<GroupFerryService>>,
    headers: HeaderMap,
    mut multipart: Multipart,
) -> Response {
    if let Err(response) = authorized(&service, &headers) {
        return response;
    }
    let mut file: Option<(String, Vec<u8>)> = None;
    let mut group_name = String::new();
    let mut sender = String::new();
    let mut captured_at = String::new();
    loop {
        match multipart.next_field().await {
            Ok(Some(field)) => {
                let name = field.name().unwrap_or_default().to_string();
                match name.as_str() {
                    "file" => {
                        let filename = field.file_name().unwrap_or("wx.png").to_string();
                        match field.bytes().await {
                            Ok(bytes) => {
                                if bytes.len() > MAX_UPLOAD_BYTES {
                                    return error_response(
                                        StatusCode::BAD_REQUEST,
                                        "图片超过单张大小限制",
                                    );
                                }
                                file = Some((filename, bytes.to_vec()));
                            }
                            Err(error) => {
                                return error_response(
                                    StatusCode::BAD_REQUEST,
                                    format!("读取图片失败：{error}"),
                                )
                            }
                        }
                    }
                    "group_name" => group_name = field.text().await.unwrap_or_default(),
                    "sender" => sender = field.text().await.unwrap_or_default(),
                    "captured_at" => captured_at = field.text().await.unwrap_or_default(),
                    _ => {
                        let _ = field.bytes().await;
                    }
                }
            }
            Ok(None) => break,
            Err(error) => {
                return error_response(StatusCode::BAD_REQUEST, format!("上传格式不正确：{error}"))
            }
        }
    }
    let Some((filename, bytes)) = file else {
        return error_response(StatusCode::BAD_REQUEST, "没有收到图片");
    };
    let asset = match service.store.store_uploaded_image(&bytes, &filename) {
        Ok(asset) => asset,
        Err(error) => return map_error(error),
    };
    let asset_id = asset["id"].as_str().unwrap_or_default();
    let result = match service.store.record_harvest(
        asset_id,
        &group_name,
        &sender,
        if captured_at.is_empty() { None } else { Some(&captured_at) },
    ) {
        Ok(result) => result,
        Err(error) => return map_error(error),
    };
    ok(json!({ "ok": true, "asset": asset, "created": result["created"], "image": result["image"] }))
}

async fn login_pending(
    State(service): State<Arc<GroupFerryService>>,
    headers: HeaderMap,
) -> Response {
    if let Err(response) = authorized(&service, &headers) {
        return response;
    }
    secure_ok(service.login.agent_request())
}

async fn login_update(
    State(service): State<Arc<GroupFerryService>>,
    headers: HeaderMap,
    Json(body): Json<LoginUpdateBody>,
) -> Response {
    if let Err(response) = authorized(&service, &headers) {
        return response;
    }
    if body.session_id.len() < 3 || body.session_id.len() > 80 {
        return error_response(StatusCode::BAD_REQUEST, "登录会话 id 不合法");
    }
    match service.login.update(
        &body.session_id,
        &body.status,
        &body.message,
        &body.image_base64,
        &body.image_hash,
        body.width,
        body.height,
        &body.agent_id,
    ) {
        Ok(snapshot) => secure_ok(json!({ "ok": true, "login": snapshot })),
        Err(error) => map_error(error),
    }
}

async fn groups_pending(
    State(service): State<Arc<GroupFerryService>>,
    headers: HeaderMap,
) -> Response {
    if let Err(response) = authorized(&service, &headers) {
        return response;
    }
    secure_ok(service.groups_sync.agent_request())
}

async fn groups_report(
    State(service): State<Arc<GroupFerryService>>,
    headers: HeaderMap,
    Json(body): Json<GroupReportBody>,
) -> Response {
    if let Err(response) = authorized(&service, &headers) {
        return response;
    }
    if body.names.len() > 500 {
        return error_response(StatusCode::BAD_REQUEST, "群列表超过上限");
    }
    if body.error.is_empty() {
        if let Err(error) = service.store.sync_groups(&body.names, body.complete) {
            return map_error(error);
        }
        // Avatars are best-effort: one bad crop must not fail the group list.
        let mut saved = 0usize;
        for avatar in body.avatars.iter().take(MAX_GROUP_AVATARS) {
            if avatar.name.trim().is_empty() || avatar.image_base64.is_empty() {
                continue;
            }
            if avatar.image_base64.len() > 4 * 1024 * 1024 {
                continue;
            }
            let Ok(bytes) = BASE64.decode(avatar.image_base64.as_bytes()) else {
                continue;
            };
            if let Ok(true) = service.store.save_group_avatar(&avatar.name, &bytes) {
                saved += 1;
            }
        }
        let _ = saved;
    }
    let snapshot = service
        .groups_sync
        .report(
            &body.names,
            &body.agent_id,
            &body.error,
            body.complete,
        );
    ok(json!({ "ok": true, "sync": snapshot }))
}

use rusqlite::OptionalExtension;
