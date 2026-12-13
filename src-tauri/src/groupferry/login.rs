use std::sync::Mutex;

use chrono::{Duration as ChronoDuration, Utc};
use serde_json::{Value, json};

use super::{new_id, now_iso, parse_iso};

const QR_TTL_SECONDS: i64 = 150;
const WAITING_TTL_SECONDS: i64 = 600;
const MAX_IMAGE_BASE64: usize = 4 * 1024 * 1024;
const VALID_STATUS: [&str; 7] = [
    "waiting_agent",
    "starting_wechat",
    "qr_ready",
    "scanned",
    "logged_in",
    "expired",
    "failed",
];

#[derive(Default)]
pub struct LoginSession {
    inner: Mutex<LoginInner>,
}

#[derive(Default)]
struct LoginInner {
    session_id: String,
    status: String,
    message: String,
    image_base64: String,
    image_hash: String,
    width: i64,
    height: i64,
    agent_id: String,
    started_at: String,
    updated_at: String,
}

fn terminal(status: &str) -> bool {
    matches!(status, "logged_in" | "expired" | "failed" | "cancelled")
}

impl LoginSession {
    fn expire_if_needed(inner: &mut LoginInner) {
        if inner.status.is_empty() || terminal(&inner.status) {
            return;
        }
        let Some(updated) = parse_iso(&inner.updated_at) else {
            return;
        };
        let ttl = if inner.status == "waiting_agent" || inner.status == "starting_wechat" {
            WAITING_TTL_SECONDS
        } else {
            QR_TTL_SECONDS
        };
        if Utc::now() - updated > ChronoDuration::seconds(ttl) {
            inner.status = "expired".into();
            inner.message = if ttl == WAITING_TTL_SECONDS {
                "执行端一直没有响应；请确认执行端在线、桌面已解锁。".into()
            } else {
                "二维码已超时，请重新获取。".into()
            };
            inner.image_base64.clear();
            inner.updated_at = now_iso();
        }
    }

    fn snapshot(inner: &LoginInner) -> Value {
        let active = !inner.status.is_empty() && !terminal(&inner.status);
        json!({
            "session_id": inner.session_id,
            "status": if inner.status.is_empty() { "idle" } else { inner.status.as_str() },
            "message": inner.message,
            "active": active,
            "has_image": active && !inner.image_base64.is_empty(),
            "image_base64": if active { inner.image_base64.as_str() } else { "" },
            "image_hash": inner.image_hash,
            "width": inner.width,
            "height": inner.height,
            "agent_id": inner.agent_id,
            "started_at": inner.started_at,
            "updated_at": inner.updated_at,
            "expires_in_seconds": if active {
                let ttl = if inner.status == "waiting_agent" || inner.status == "starting_wechat" {
                    WAITING_TTL_SECONDS
                } else {
                    QR_TTL_SECONDS
                };
                parse_iso(&inner.updated_at)
                    .map(|time| (ttl - (Utc::now() - time).num_seconds()).max(0))
                    .unwrap_or(0)
            } else {
                0
            },
        })
    }

    pub fn status(&self) -> Value {
        let mut inner = self.inner.lock().unwrap_or_else(|error| error.into_inner());
        Self::expire_if_needed(&mut inner);
        Self::snapshot(&inner)
    }

    pub fn start(&self) -> Value {
        let mut inner = self.inner.lock().unwrap_or_else(|error| error.into_inner());
        Self::expire_if_needed(&mut inner);
        if !inner.status.is_empty() && !terminal(&inner.status) {
            return Self::snapshot(&inner);
        }
        *inner = LoginInner {
            session_id: new_id("login"),
            status: "waiting_agent".into(),
            message: "执行端正在读取微信登录窗口".into(),
            started_at: now_iso(),
            updated_at: now_iso(),
            ..Default::default()
        };
        Self::snapshot(&inner)
    }

    pub fn cancel(&self) -> Value {
        let mut inner = self.inner.lock().unwrap_or_else(|error| error.into_inner());
        inner.status = "cancelled".into();
        inner.message = "已取消登录".into();
        inner.image_base64.clear();
        inner.image_hash.clear();
        inner.updated_at = now_iso();
        Self::snapshot(&inner)
    }

    pub fn agent_request(&self) -> Value {
        let mut inner = self.inner.lock().unwrap_or_else(|error| error.into_inner());
        Self::expire_if_needed(&mut inner);
        let active = !inner.status.is_empty() && !terminal(&inner.status);
        json!({
            "requested": active,
            "session_id": inner.session_id,
            "status": inner.status,
            "image_hash": inner.image_hash,
        })
    }

    pub fn update(
        &self,
        session_id: &str,
        status: &str,
        message: &str,
        image_base64: &str,
        image_hash: &str,
        width: i64,
        height: i64,
        agent_id: &str,
    ) -> Result<Value, String> {
        if !VALID_STATUS.contains(&status) {
            return Err("登录状态不合法".into());
        }
        if image_base64.len() > MAX_IMAGE_BASE64 {
            return Err("登录截图超过大小限制".into());
        }
        let mut inner = self.inner.lock().unwrap_or_else(|error| error.into_inner());
        if inner.session_id != session_id || terminal(&inner.status) {
            return Ok(Self::snapshot(&inner));
        }
        inner.status = status.to_string();
        inner.message = message.chars().take(300).collect();
        inner.updated_at = now_iso();
        inner.agent_id = agent_id.chars().take(100).collect();
        if !image_base64.is_empty() {
            inner.image_base64 = image_base64.to_string();
            inner.image_hash = image_hash.chars().take(80).collect();
            inner.width = width.clamp(0, 4096);
            inner.height = height.clamp(0, 4096);
        }
        if status == "scanned" || terminal(status) {
            inner.image_base64.clear();
            inner.image_hash.clear();
        }
        Ok(Self::snapshot(&inner))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn login_session_moves_from_waiting_to_logged_in_and_clears_qr() {
        let session = LoginSession::default();
        let started = session.start();
        let id = started["session_id"].as_str().unwrap().to_string();
        assert_eq!(started["status"], "waiting_agent");
        assert_eq!(started["active"], true);

        let qr = session
            .update(
                &id, "qr_ready", "扫码", "aGVsbG8=", "hash-1", 420, 640, "agent-1",
            )
            .unwrap();
        assert!(qr["has_image"].as_bool().unwrap());
        assert_eq!(qr["width"], 420);

        let done = session
            .update(&id, "logged_in", "已登录", "", "", 0, 0, "agent-1")
            .unwrap();
        assert_eq!(done["active"], false);
        assert_eq!(done["image_base64"], "");
    }

    #[test]
    fn scanned_state_drops_qr_but_keeps_session_active() {
        let session = LoginSession::default();
        let started = session.start();
        let id = started["session_id"].as_str().unwrap().to_string();
        session
            .update(&id, "qr_ready", "扫码", "aGVsbG8=", "hash-1", 420, 640, "agent-1")
            .unwrap();
        let scanned = session
            .update(&id, "scanned", "手机上确认", "aGVsbG8=", "hash-1", 420, 640, "agent-1")
            .unwrap();
        assert_eq!(scanned["status"], "scanned");
        assert_eq!(scanned["active"], true);
        assert_eq!(scanned["has_image"], false);
        assert_eq!(scanned["image_base64"], "");
    }

    #[test]
    fn cancel_clears_login_and_rejects_late_update() {
        let session = LoginSession::default();
        let started = session.start();
        let id = started["session_id"].as_str().unwrap().to_string();
        session.cancel();
        let late = session
            .update(&id, "qr_ready", "late", "aGVsbG8=", "h", 1, 1, "a")
            .unwrap();
        assert_eq!(late["status"], "cancelled");
        assert_eq!(late["image_base64"], "");
    }
}
