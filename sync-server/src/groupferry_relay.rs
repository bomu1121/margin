//! Short-lived request mailbox used by GroupFerry's remote runner.
//!
//! A desktop host polls one side; a remote runner posts to the other. The
//! relay never interprets a request beyond a path allowlist, never persists
//! bodies, and never sees the host's local agent token.

use std::collections::{HashMap, VecDeque};
use std::sync::Arc;
use std::time::{Duration, Instant};

use axum::Json;
use axum::extract::{Path as AxumPath, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use base64::{Engine as _, engine::general_purpose::STANDARD as BASE64};
use rand::Rng;
use serde::Deserialize;
use serde_json::{Value, json};
use tokio::sync::{Mutex, Notify, oneshot};

use crate::AppState;

const ROOM_TTL: Duration = Duration::from_secs(12 * 60 * 60);
const HOST_WAIT: Duration = Duration::from_secs(25);
const RUNNER_WAIT: Duration = Duration::from_secs(45);
const MAX_BODY: usize = 12 * 1024 * 1024;

#[derive(Default)]
pub struct GroupFerryRelay {
    rooms: Mutex<HashMap<String, Room>>,
}

struct Room {
    host_token: String,
    runner_code: String,
    created_at: Instant,
    queue: VecDeque<Pending>,
    inflight: HashMap<String, oneshot::Sender<RelayReply>>,
    notify: Arc<Notify>,
}

struct Pending {
    id: String,
    method: String,
    path: String,
    content_type: String,
    body: Vec<u8>,
    responder: oneshot::Sender<RelayReply>,
}

struct RelayReply {
    status: u16,
    content_type: String,
    body: Vec<u8>,
}

#[derive(Deserialize)]
pub struct CreateRoomBody {
    #[serde(default)]
    name: String,
}

#[derive(Deserialize)]
pub struct HostPollBody {
    host_token: String,
}

#[derive(Deserialize)]
pub struct ReplyBody {
    host_token: String,
    request_id: String,
    status: u16,
    #[serde(default)]
    content_type: String,
    #[serde(default)]
    body_base64: String,
}

#[derive(Deserialize)]
pub struct CallBody {
    code: String,
    method: String,
    path: String,
    #[serde(default)]
    content_type: String,
    #[serde(default)]
    body_base64: String,
}

fn error(status: StatusCode, message: &str) -> Response {
    (status, Json(json!({ "detail": message }))).into_response()
}

fn clean_room(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 32
        && value
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-' || byte == b'_')
}

fn allowed_path(path: &str) -> bool {
    path.starts_with("/api/runner/")
        && path.len() > "/api/runner/".len()
        && path.len() <= 512
        && !path.contains("://")
        && !path.contains("..")
}

pub async fn create_room(
    State(state): State<AppState>,
    Json(body): Json<CreateRoomBody>,
) -> Response {
    let mut rooms = state.relay.rooms.lock().await;
    rooms.retain(|_, room| room.created_at.elapsed() < ROOM_TTL);
    if rooms.len() >= 64 {
        return error(StatusCode::TOO_MANY_REQUESTS, "中继房间已满，请稍后再试");
    }
    let room_id = uuid::Uuid::new_v4().simple().to_string()[..12].to_string();
    let host_token = hex::encode(uuid::Uuid::new_v4().as_bytes());
    let runner_code = format!("{:06}", rand::thread_rng().gen_range(0..1_000_000));
    rooms.insert(
        room_id.clone(),
        Room {
            host_token: host_token.clone(),
            runner_code: runner_code.clone(),
            created_at: Instant::now(),
            queue: VecDeque::new(),
            inflight: HashMap::new(),
            notify: Arc::new(Notify::new()),
        },
    );
    let label = body.name.trim().chars().take(60).collect::<String>();
    Json(json!({
        "ok": true,
        "room": room_id,
        "host_token": host_token,
        "runner_code": runner_code,
        "name": label,
        "ttl_seconds": ROOM_TTL.as_secs(),
    }))
    .into_response()
}

pub async fn host_poll(
    State(state): State<AppState>,
    AxumPath(room_id): AxumPath<String>,
    Json(body): Json<HostPollBody>,
) -> Response {
    if !clean_room(&room_id) {
        return error(StatusCode::BAD_REQUEST, "房间号不合法");
    }
    let deadline = Instant::now() + HOST_WAIT;
    loop {
        let maybe = {
            let mut rooms = state.relay.rooms.lock().await;
            let Some(room) = rooms.get_mut(&room_id) else {
                return error(StatusCode::NOT_FOUND, "房间不存在或已过期");
            };
            if room.created_at.elapsed() >= ROOM_TTL {
                rooms.remove(&room_id);
                return error(StatusCode::NOT_FOUND, "房间已过期");
            }
            if room.host_token != body.host_token {
                return error(StatusCode::UNAUTHORIZED, "宿主配对凭证无效");
            }
            if let Some(pending) = room.queue.pop_front() {
                let id = pending.id.clone();
                let request = json!({
                    "id": pending.id,
                    "method": pending.method,
                    "path": pending.path,
                    "content_type": pending.content_type,
                    "body_base64": BASE64.encode(&pending.body),
                });
                room.inflight.insert(id, pending.responder);
                Some((request, room.notify.clone()))
            } else {
                Some((Value::Null, room.notify.clone()))
            }
        };
        let Some((request, notify)) = maybe else {
            return error(StatusCode::INTERNAL_SERVER_ERROR, "中继房间不可用");
        };
        if !request.is_null() {
            return Json(json!({ "request": request })).into_response();
        }
        if Instant::now() >= deadline {
            return (StatusCode::NO_CONTENT, "").into_response();
        }
        let _ = tokio::time::timeout_at(deadline.into(), notify.notified()).await;
    }
}

pub async fn host_reply(
    State(state): State<AppState>,
    AxumPath(room_id): AxumPath<String>,
    Json(body): Json<ReplyBody>,
) -> Response {
    if !clean_room(&room_id) {
        return error(StatusCode::BAD_REQUEST, "房间号不合法");
    }
    let body_bytes = match BASE64.decode(body.body_base64.as_bytes()) {
        Ok(bytes) if bytes.len() <= MAX_BODY => bytes,
        Ok(_) => return error(StatusCode::PAYLOAD_TOO_LARGE, "响应体超过中继上限"),
        Err(_) => return error(StatusCode::BAD_REQUEST, "响应体不是有效 base64"),
    };
    let responder = {
        let mut rooms = state.relay.rooms.lock().await;
        let Some(room) = rooms.get_mut(&room_id) else {
            return error(StatusCode::NOT_FOUND, "房间不存在或已过期");
        };
        if room.host_token != body.host_token {
            return error(StatusCode::UNAUTHORIZED, "宿主配对凭证无效");
        }
        room.inflight.remove(&body.request_id)
    };
    match responder {
        Some(sender) => {
            let _ = sender.send(RelayReply {
                status: body.status.clamp(100, 599),
                content_type: body.content_type,
                body: body_bytes,
            });
            Json(json!({ "ok": true })).into_response()
        }
        None => error(StatusCode::GONE, "请求已超时或已回复"),
    }
}

pub async fn runner_call(
    State(state): State<AppState>,
    AxumPath(room_id): AxumPath<String>,
    Json(body): Json<CallBody>,
) -> Response {
    if !clean_room(&room_id) {
        return error(StatusCode::BAD_REQUEST, "房间号不合法");
    }
    if !allowed_path(&body.path) {
        return error(StatusCode::FORBIDDEN, "中继只允许 /api/runner/ 路径");
    }
    let method = body.method.to_ascii_uppercase();
    if !matches!(method.as_str(), "GET" | "POST") {
        return error(StatusCode::METHOD_NOT_ALLOWED, "中继只允许 GET/POST");
    }
    let body_bytes = match BASE64.decode(body.body_base64.as_bytes()) {
        Ok(bytes) if bytes.len() <= MAX_BODY => bytes,
        Ok(_) => return error(StatusCode::PAYLOAD_TOO_LARGE, "请求体超过中继上限"),
        Err(_) => return error(StatusCode::BAD_REQUEST, "请求体不是有效 base64"),
    };

    let (rx, notify) = {
        let mut rooms = state.relay.rooms.lock().await;
        let Some(room) = rooms.get_mut(&room_id) else {
            return error(StatusCode::NOT_FOUND, "房间不存在或已过期");
        };
        if room.created_at.elapsed() >= ROOM_TTL {
            rooms.remove(&room_id);
            return error(StatusCode::NOT_FOUND, "房间已过期");
        }
        if room.runner_code != body.code {
            return error(StatusCode::UNAUTHORIZED, "执行端配对码无效");
        }
        if room.queue.len() >= 8 || room.inflight.len() >= 8 {
            return error(StatusCode::TOO_MANY_REQUESTS, "宿主尚未处理上一条请求");
        }
        let (tx, rx) = oneshot::channel();
        room.queue.push_back(Pending {
            id: uuid::Uuid::new_v4().simple().to_string()[..16].to_string(),
            method,
            path: body.path,
            content_type: body.content_type,
            body: body_bytes,
            responder: tx,
        });
        (rx, room.notify.clone())
    };
    notify.notify_waiters();

    match tokio::time::timeout(RUNNER_WAIT, rx).await {
        Ok(Ok(reply)) => Json(json!({
            "status": reply.status,
            "content_type": reply.content_type,
            "body_base64": BASE64.encode(reply.body),
        }))
        .into_response(),
        Ok(Err(_)) => error(StatusCode::BAD_GATEWAY, "宿主已断开"),
        Err(_) => error(StatusCode::GATEWAY_TIMEOUT, "宿主没有在 45 秒内响应"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn relay_only_accepts_runner_paths() {
        assert!(allowed_path("/api/runner/login"));
        assert!(allowed_path("/api/runner/heartbeat"));
        assert!(!allowed_path("/v1/vaults/default/ops"));
        assert!(!allowed_path("/api/runner/../admin"));
        assert!(!allowed_path("http://127.0.0.1:8788/api/runner/login"));
        assert!(!allowed_path("/api/runner/"));
    }

    #[test]
    fn room_ids_are_bounded_and_alphanumeric() {
        assert!(clean_room("abc123"));
        assert!(clean_room("room-01_x"));
        assert!(!clean_room(""));
        assert!(!clean_room("../escape"));
        assert!(!clean_room(&"a".repeat(33)));
    }
}
