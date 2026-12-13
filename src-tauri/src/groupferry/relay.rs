use std::sync::atomic::Ordering;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use base64::{engine::general_purpose::STANDARD as BASE64, Engine as _};
use serde_json::{json, Value};

use super::*;

const RELAY_POLL_SECONDS: u64 = 35;
const RELAY_REPLY_BYTES: usize = 12 * 1024 * 1024;

#[derive(Default)]
pub struct RelayRuntime {
    started: std::sync::atomic::AtomicBool,
    last_error: Mutex<String>,
    last_ok_at: Mutex<String>,
    agent_seen_at: Mutex<String>,
    agent_name: Mutex<String>,
    agent_mode: Mutex<String>,
    agent_login: Mutex<bool>,
}

struct RelayConfig {
    enabled: bool,
    url: String,
    room: String,
    host_token: String,
    runner_code: String,
}

fn config(store: &Store) -> RelayConfig {
    RelayConfig {
        enabled: store
            .get_setting("relay.enabled")
            .map(|value| value == "1")
            .unwrap_or(false),
        url: store.get_setting("relay.url").unwrap_or_default(),
        room: store.get_setting("relay.room").unwrap_or_default(),
        host_token: store.get_setting("relay.host_token").unwrap_or_default(),
        runner_code: store.get_setting("relay.runner_code").unwrap_or_default(),
    }
}

fn endpoint(url: &str, tail: &str) -> String {
    format!(
        "{}/{}",
        url.trim_end_matches('/'),
        tail.trim_start_matches('/')
    )
}

impl GroupFerryService {
    pub fn relay_info(&self) -> Value {
        let config = config(&self.store);
        let last_ok = self
            .relay_runtime
            .last_ok_at
            .lock()
            .unwrap_or_else(|error| error.into_inner())
            .clone();
        let connected = config.enabled
            && parse_iso(&last_ok)
                .map(|time| (Utc::now() - time).num_seconds() <= 70)
                .unwrap_or(false);
        let last_error = self
            .relay_runtime
            .last_error
            .lock()
            .unwrap_or_else(|error| error.into_inner())
            .clone();
        let agent_last_seen_at = self
            .relay_runtime
            .agent_seen_at
            .lock()
            .unwrap_or_else(|error| error.into_inner())
            .clone();
        let agent_name = self
            .relay_runtime
            .agent_name
            .lock()
            .unwrap_or_else(|error| error.into_inner())
            .clone();
        let agent_mode = self
            .relay_runtime
            .agent_mode
            .lock()
            .unwrap_or_else(|error| error.into_inner())
            .clone();
        let agent_login = *self
            .relay_runtime
            .agent_login
            .lock()
            .unwrap_or_else(|error| error.into_inner());
        let agent_online = config.enabled
            && parse_iso(&agent_last_seen_at)
                .map(|time| (Utc::now() - time).num_seconds() <= AGENT_OFFLINE_SECONDS)
                .unwrap_or(false);
        let expires_at = self
            .store
            .get_setting("relay.expires_at")
            .unwrap_or_default();
        let expires_in_seconds = parse_iso(&expires_at)
            .map(|time| (time - Utc::now()).num_seconds().max(0))
            .unwrap_or(0);
        let remote_command = if config.room.is_empty() || config.runner_code.is_empty() {
            String::new()
        } else {
            format!(
                ".\\scripts\\start-runner.ps1 -Relay \"{}\" -Room \"{}\" -Code \"{}\" -Mode live -ConfirmLive -VerboseOutput",
                config.url, config.room, config.runner_code
            )
        };
        json!({
            "enabled": config.enabled,
            "url": config.url,
            "room": config.room,
            "runner_code": config.runner_code,
            "connected": connected,
            "last_ok_at": last_ok,
            "last_error": last_error,
            "expires_at": expires_at,
            "expires_in_seconds": expires_in_seconds,
            "agent_online": agent_online,
            "agent_last_seen_at": agent_last_seen_at,
            "agent_name": agent_name,
            "agent_mode": agent_mode,
            "agent_login": agent_login,
            "remote_command": remote_command,
        })
    }

    pub fn configure_relay(&self, url: &str, enabled: bool) -> Result<Value, String> {
        let clean = url.trim().trim_end_matches('/');
        if enabled && !(clean.starts_with("http://") || clean.starts_with("https://")) {
            return Err("中继地址必须以 http:// 或 https:// 开头".into());
        }
        if clean.len() > 300 {
            return Err("中继地址过长".into());
        }
        if clean
            .chars()
            .any(|value| value.is_whitespace() || matches!(value, '"' | '\'' | '`' | '\\'))
        {
            return Err("中继地址不能包含空格、引号或反斜杠".into());
        }
        let previous = self.store.get_setting("relay.url").unwrap_or_default();
        self.store.set_setting("relay.url", clean)?;
        self.store
            .set_setting("relay.enabled", if enabled { "1" } else { "0" })?;
        if previous.trim_end_matches('/') != clean {
            self.store.set_setting("relay.room", "")?;
            self.store.set_setting("relay.host_token", "")?;
            self.store.set_setting("relay.runner_code", "")?;
            self.store.set_setting("relay.expires_at", "")?;
        }
        Ok(self.relay_info())
    }

    pub fn create_pairing(&self, name: &str) -> Result<Value, String> {
        let config = config(&self.store);
        if config.url.is_empty() {
            return Err("请先填写中继地址，例如 http://10.88.0.1:8787".into());
        }
        let client = reqwest::blocking::Client::builder()
            .timeout(Duration::from_secs(10))
            .build()
            .map_err(|error| error.to_string())?;
        let request_url = endpoint(&config.url, "/v1/groupferry/rooms");
        let request_body = json!({ "name": name.chars().take(60).collect::<String>() });
        let mut last_error = String::new();
        let mut response = None;

        // The sync server watchdog can take up to a minute to recover a dead
        // listener. Retry transient transport and gateway failures in-place so
        // a normal pairing click heals without another manual attempt.
        for attempt in 0..4 {
            match client.post(&request_url).json(&request_body).send() {
                Ok(next) if next.status().is_success() => {
                    response = Some(next);
                    break;
                }
                Ok(next) if matches!(next.status().as_u16(), 502 | 503 | 504) && attempt < 3 => {
                    last_error = format!("中继暂时不可用：HTTP {}", next.status());
                }
                Ok(next) => {
                    response = Some(next);
                    break;
                }
                Err(error) if attempt < 3 => {
                    last_error = format!("连接中继失败：{error}");
                }
                Err(error) => {
                    last_error = format!("连接中继失败：{error}");
                }
            }
            std::thread::sleep(Duration::from_millis(500 * (1 << attempt)));
        }
        let response = response
            .ok_or_else(|| format!("{last_error}；已自动重试 3 次，服务器可能仍在恢复或未启动"))?;
        if !response.status().is_success() {
            if response.status().as_u16() == 404 {
                return Err(
                    "同步服务器没有群渡中继路由（HTTP 404）；请把同步服务器升级到包含 /v1/groupferry/* 的新版本"
                        .into(),
                );
            }
            return Err(format!(
                "中继拒绝创建房间：HTTP {}{}",
                response.status(),
                if last_error.is_empty() {
                    String::new()
                } else {
                    format!("（{last_error}）")
                }
            ));
        }
        let body: Value = response.json().map_err(|error| error.to_string())?;
        let room = body
            .get("room")
            .and_then(Value::as_str)
            .ok_or_else(|| "中继响应缺少房间号".to_string())?;
        let host_token = body
            .get("host_token")
            .and_then(Value::as_str)
            .ok_or_else(|| "中继响应缺少宿主凭证".to_string())?;
        let runner_code = body
            .get("runner_code")
            .and_then(Value::as_str)
            .ok_or_else(|| "中继响应缺少配对码".to_string())?;
        let ttl_seconds = body
            .get("ttl_seconds")
            .and_then(Value::as_i64)
            .unwrap_or(12 * 60 * 60)
            .clamp(60, 30 * 24 * 60 * 60);
        self.store.set_setting("relay.room", room)?;
        self.store.set_setting("relay.host_token", host_token)?;
        self.store.set_setting("relay.runner_code", runner_code)?;
        self.store.set_setting(
            "relay.expires_at",
            &(Utc::now() + chrono::Duration::seconds(ttl_seconds))
                .to_rfc3339_opts(chrono::SecondsFormat::Millis, true),
        )?;
        self.store.set_setting("relay.enabled", "1")?;
        Ok(self.relay_info())
    }

    pub fn start_relay(self: &Arc<Self>) {
        if self.relay_runtime.started.swap(true, Ordering::SeqCst) {
            return;
        }
        let service = self.clone();
        let _ = std::thread::Builder::new()
            .name("groupferry-relay".into())
            .spawn(move || service.relay_loop());
    }

    fn set_relay_error(&self, message: impl Into<String>) {
        *self
            .relay_runtime
            .last_error
            .lock()
            .unwrap_or_else(|error| error.into_inner()) = message.into();
    }

    fn set_relay_ok(&self) {
        *self
            .relay_runtime
            .last_ok_at
            .lock()
            .unwrap_or_else(|error| error.into_inner()) = now_iso();
        self.set_relay_error("");
    }

    fn record_agent(&self, body: &[u8]) {
        if let Ok(value) = serde_json::from_slice::<Value>(body) {
            let name = value
                .get("name")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .chars()
                .take(80)
                .collect::<String>();
            let mode = value
                .get("mode")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .chars()
                .take(20)
                .collect::<String>();
            if !name.is_empty() {
                *self
                    .relay_runtime
                    .agent_name
                    .lock()
                    .unwrap_or_else(|error| error.into_inner()) = name;
            }
            if !mode.is_empty() {
                *self
                    .relay_runtime
                    .agent_mode
                    .lock()
                    .unwrap_or_else(|error| error.into_inner()) = mode;
            }
            let login = value
                .get("capabilities")
                .and_then(|capabilities| capabilities.get("login"))
                .and_then(Value::as_bool)
                .unwrap_or(false);
            *self
                .relay_runtime
                .agent_login
                .lock()
                .unwrap_or_else(|error| error.into_inner()) = login;
        }
        *self
            .relay_runtime
            .agent_seen_at
            .lock()
            .unwrap_or_else(|error| error.into_inner()) = now_iso();
    }

    fn relay_loop(&self) {
        let client = match reqwest::blocking::Client::builder()
            .timeout(Duration::from_secs(RELAY_POLL_SECONDS + 10))
            .build()
        {
            Ok(client) => client,
            Err(error) => {
                self.set_relay_error(error.to_string());
                return;
            }
        };
        loop {
            let config = config(&self.store);
            if !config.enabled
                || config.url.is_empty()
                || config.room.is_empty()
                || config.host_token.is_empty()
            {
                self.set_relay_error("");
                std::thread::sleep(Duration::from_secs(2));
                continue;
            }
            let poll_url = endpoint(
                &config.url,
                &format!("/v1/groupferry/rooms/{}/poll", config.room),
            );
            let response = client
                .post(poll_url)
                .json(&json!({ "host_token": config.host_token }))
                .send();
            let response = match response {
                Ok(response) => response,
                Err(error) => {
                    self.set_relay_error(format!("中继轮询失败：{error}"));
                    std::thread::sleep(Duration::from_secs(3));
                    continue;
                }
            };
            if response.status().as_u16() == 204 {
                self.set_relay_ok();
                continue;
            }
            if !response.status().is_success() {
                self.set_relay_error(if response.status().as_u16() == 404 {
                    "中继轮询被拒绝：HTTP 404；同步服务器还是旧版本，缺少 /v1/groupferry/*".into()
                } else {
                    format!("中继轮询被拒绝：HTTP {}", response.status())
                });
                std::thread::sleep(Duration::from_secs(5));
                continue;
            }
            let body: Value = match response.json() {
                Ok(value) => value,
                Err(error) => {
                    self.set_relay_error(format!("中继响应不可读：{error}"));
                    std::thread::sleep(Duration::from_secs(3));
                    continue;
                }
            };
            let Some(request) = body.get("request") else {
                std::thread::sleep(Duration::from_millis(300));
                continue;
            };
            let reply = self.forward_relay_request(request);
            let request_id = request
                .get("id")
                .and_then(Value::as_str)
                .unwrap_or_default();
            let reply_url = endpoint(
                &config.url,
                &format!("/v1/groupferry/rooms/{}/reply", config.room),
            );
            let sent = client
                .post(reply_url)
                .json(&json!({
                    "host_token": config.host_token,
                    "request_id": request_id,
                    "status": reply.0,
                    "content_type": reply.1,
                    "body_base64": BASE64.encode(&reply.2),
                }))
                .send();
            match sent {
                Ok(response) if response.status().is_success() => self.set_relay_ok(),
                Ok(response) => {
                    self.set_relay_error(format!("中继回传被拒绝：HTTP {}", response.status()))
                }
                Err(error) => self.set_relay_error(format!("中继回传失败：{error}")),
            }
        }
    }

    fn forward_relay_request(&self, request: &Value) -> (u16, String, Vec<u8>) {
        let path = request
            .get("path")
            .and_then(Value::as_str)
            .unwrap_or_default();
        if !path.starts_with("/api/runner/") {
            return (
                403,
                "application/json".into(),
                r#"{"detail":"路径不在白名单"}"#.as_bytes().to_vec(),
            );
        }
        let method = request
            .get("method")
            .and_then(Value::as_str)
            .unwrap_or("POST")
            .to_ascii_uppercase();
        let content_type = request
            .get("content_type")
            .and_then(Value::as_str)
            .unwrap_or("application/json");
        let bytes = request
            .get("body_base64")
            .and_then(Value::as_str)
            .and_then(|value| BASE64.decode(value.as_bytes()).ok())
            .unwrap_or_default();
        let agent_body = if path == "/api/runner/heartbeat" {
            bytes.clone()
        } else {
            Vec::new()
        };
        if bytes.len() > RELAY_REPLY_BYTES {
            return (
                413,
                "application/json".into(),
                r#"{"detail":"请求体过大"}"#.as_bytes().to_vec(),
            );
        }
        let url = format!("{}{}", self.runner_url(), path);
        let client = match reqwest::blocking::Client::builder()
            .timeout(Duration::from_secs(40))
            .build()
        {
            Ok(client) => client,
            Err(error) => {
                return (
                    500,
                    "application/json".into(),
                    json!({ "detail": error.to_string() })
                        .to_string()
                        .into_bytes(),
                );
            }
        };
        let mut builder = if method == "GET" {
            client.get(url)
        } else {
            client.post(url).body(bytes)
        };
        builder = builder
            .header("x-agent-token", self.store.agent_token())
            .header("content-type", content_type);
        match builder.send() {
            Ok(response) => {
                let status = response.status().as_u16();
                if status < 300 && path == "/api/runner/heartbeat" {
                    self.record_agent(&agent_body);
                }
                let content_type = response
                    .headers()
                    .get("content-type")
                    .and_then(|value| value.to_str().ok())
                    .unwrap_or("application/json")
                    .to_string();
                let bytes = response
                    .bytes()
                    .map(|bytes| bytes.to_vec())
                    .unwrap_or_default();
                (status, content_type, bytes)
            }
            Err(error) => (
                502,
                "application/json".into(),
                json!({ "detail": format!("宿主转发失败：{error}") })
                    .to_string()
                    .into_bytes(),
            ),
        }
    }
}
