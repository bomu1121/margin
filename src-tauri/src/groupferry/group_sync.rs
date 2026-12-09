use std::sync::Mutex;

use serde_json::{Value, json};

use super::{now_iso, parse_iso};

const MAX_GROUPS: usize = 500;
const MAX_GROUP_NAME: usize = 80;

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

    fn state(&self) -> &'static str {
        if self.pending() {
            "requested"
        } else if !self.error.is_empty() {
            "error"
        } else if !self.reported_at.is_empty() {
            "done"
        } else {
            "idle"
        }
    }

    fn snapshot(&self) -> Value {
        json!({
            "enabled": true,
            "available": true,
            "state": self.state(),
            "running": self.pending(),
            "group_count": self.names.len(),
            "names": self.names,
            "requested_at": self.requested_at,
            "last_sync": if self.reported_at.is_empty() { Value::Null } else { Value::String(self.reported_at.clone()) },
            "last_error": self.error,
            "agent_id": self.agent_id,
        })
    }
}

impl GroupSync {
    pub fn request(&self) -> Value {
        let mut inner = self.inner.lock().unwrap_or_else(|error| error.into_inner());
        inner.requested_at = now_iso();
        inner.error.clear();
        inner.snapshot()
    }

    pub fn agent_request(&self) -> Value {
        let inner = self.inner.lock().unwrap_or_else(|error| error.into_inner());
        json!({
            "requested": inner.pending(),
            "requested_at": inner.requested_at,
        })
    }

    pub fn report(&self, names: &[String], agent_id: &str, error: &str) -> Value {
        let mut inner = self.inner.lock().unwrap_or_else(|error| error.into_inner());
        inner.reported_at = now_iso();
        inner.agent_id = agent_id.chars().take(100).collect();
        inner.error = error.chars().take(300).collect();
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

    #[test]
    fn request_is_pending_until_a_report_arrives() {
        let sync = GroupSync::default();
        assert_eq!(sync.agent_request()["requested"], json!(false));
        let requested = sync.request();
        assert_eq!(requested["state"], json!("requested"));
        assert_eq!(sync.agent_request()["requested"], json!(true));

        let reported = sync.report(&["群一".into(), "  ".into()], "agent-1", "");
        assert_eq!(reported["state"], json!("done"));
        assert_eq!(reported["group_count"], json!(1));
        assert_eq!(sync.agent_request()["requested"], json!(false));
    }

    #[test]
    fn report_keeps_the_last_error() {
        let sync = GroupSync::default();
        sync.request();
        let reported = sync.report(&[], "agent-1", "微信未登录");
        assert_eq!(reported["state"], json!("error"));
        assert_eq!(reported["last_error"], json!("微信未登录"));
    }
}
