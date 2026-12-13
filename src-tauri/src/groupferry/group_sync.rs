use std::sync::Mutex;

use serde_json::{json, Value};

use super::{now_iso, parse_iso};

const MAX_GROUPS: usize = 500;
const MAX_GROUP_NAME: usize = 80;
const PENDING_TIMEOUT_SECS: i64 = 180;
const TIMEOUT_ERROR: &str = "执行端超过 3 分钟没有回应；请确认执行端在线后重试";

#[derive(Default)]
pub struct GroupSync {
    inner: Mutex<Inner>,
}

#[derive(Default)]
struct Inner {
    requested_at: String,
    reported_at: String,
    error: String,
    names: Vec<String>,
    agent_id: String,
    complete: bool,
}

impl Inner {
    fn pending(&self) -> bool {
        if self.requested_at.is_empty() {
            return false;
        }
        match (parse_iso(&self.requested_at), parse_iso(&self.reported_at)) {
            (Some(requested), Some(reported)) => reported < requested,
            (Some(_), None) => true,
            _ => false,
        }
    }

    fn timed_out(&self) -> bool {
        if !self.pending() {
            return false;
        }
        parse_iso(&self.requested_at)
            .map(|requested| (chrono::Utc::now() - requested).num_seconds() > PENDING_TIMEOUT_SECS)
            .unwrap_or(false)
    }

    fn state(&self) -> &'static str {
        if self.timed_out() {
            "error"
        } else if self.pending() {
            "requested"
        } else if !self.error.is_empty() {
            "error"
        } else if !self.reported_at.is_empty() {
            "done"
        } else {
            "idle"
        }
    }

    fn last_error(&self) -> String {
        if self.timed_out() {
            TIMEOUT_ERROR.to_string()
        } else {
            self.error.clone()
        }
    }

    fn snapshot(&self) -> Value {
        json!({
            "enabled": true,
            "available": true,
            "state": self.state(),
            "running": self.pending() && !self.timed_out(),
            "group_count": self.names.len(),
            "names": self.names,
            "requested_at": self.requested_at,
            "last_sync": if self.reported_at.is_empty() { Value::Null } else { Value::String(self.reported_at.clone()) },
            "last_error": self.last_error(),
            "agent_id": self.agent_id,
            "complete": self.complete,
        })
    }
}

impl GroupSync {
    pub fn request(&self) -> Value {
        let mut inner = self.inner.lock().unwrap_or_else(|error| error.into_inner());
        inner.requested_at = now_iso();
        inner.error.clear();
        inner.complete = false;
        inner.snapshot()
    }

    pub fn agent_request(&self) -> Value {
        let inner = self.inner.lock().unwrap_or_else(|error| error.into_inner());
        json!({
            "requested": inner.pending(),
            "requested_at": inner.requested_at,
        })
    }

    pub fn report(
        &self,
        names: &[String],
        agent_id: &str,
        error: &str,
        complete: bool,
    ) -> Value {
        let mut inner = self.inner.lock().unwrap_or_else(|error| error.into_inner());
        inner.reported_at = now_iso();
        inner.agent_id = agent_id.chars().take(100).collect();
        inner.error = error.chars().take(300).collect();
        inner.complete = error.is_empty() && complete;
        inner.names = names
            .iter()
            .map(|name| name.trim().chars().take(MAX_GROUP_NAME).collect::<String>())
            .filter(|name| !name.is_empty())
            .take(MAX_GROUPS)
            .collect();
        inner.snapshot()
    }

    pub fn status(&self) -> Value {
        let inner = self.inner.lock().unwrap_or_else(|error| error.into_inner());
        inner.snapshot()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::groupferry::to_iso;

    #[test]
    fn request_is_pending_until_a_report_arrives() {
        let sync = GroupSync::default();
        assert_eq!(sync.agent_request()["requested"], json!(false));
        let requested = sync.request();
        assert_eq!(requested["state"], json!("requested"));
        assert_eq!(sync.agent_request()["requested"], json!(true));

        let reported = sync.report(
            &["群一".into(), "  ".into()],
            "agent-1",
            "",
            true,
        );
        assert_eq!(reported["state"], json!("done"));
        assert_eq!(reported["group_count"], json!(1));
        assert_eq!(reported["complete"], json!(true));
        assert_eq!(sync.agent_request()["requested"], json!(false));
    }

    #[test]
    fn report_keeps_the_last_error() {
        let sync = GroupSync::default();
        sync.request();
        let reported = sync.report(&[], "agent-1", "微信未登录", false);
        assert_eq!(reported["state"], json!("error"));
        assert_eq!(reported["last_error"], json!("微信未登录"));
        assert_eq!(reported["complete"], json!(false));
    }

    #[test]
    fn stale_request_stops_running_and_reports_timeout() {
        let sync = GroupSync::default();
        {
            let mut inner = sync.inner.lock().unwrap();
            inner.requested_at =
                to_iso(chrono::Utc::now() - chrono::Duration::seconds(PENDING_TIMEOUT_SECS + 5));
        }
        let status = sync.status();
        assert_eq!(status["state"], json!("error"));
        assert_eq!(status["running"], json!(false));
        assert_eq!(status["last_error"], json!(TIMEOUT_ERROR));
        // A late runner may still complete the request; the next report wins.
        assert_eq!(sync.agent_request()["requested"], json!(true));
        let reported = sync.report(&["群一".into()], "agent-1", "", true);
        assert_eq!(reported["state"], json!("done"));
        assert_eq!(reported["running"], json!(false));
        assert_eq!(reported["last_error"], json!(""));
    }

    #[test]
    fn recent_request_stays_running() {
        let sync = GroupSync::default();
        sync.request();
        let status = sync.status();
        assert_eq!(status["state"], json!("requested"));
        assert_eq!(status["running"], json!(true));
        assert_eq!(status["last_error"], json!(""));
    }
}
