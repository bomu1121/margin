//! Wire types and the transport used by the sync engine.
//!
//! The server treats `payload` as opaque bytes: today it is JSON, later it can
//! be ciphertext without touching the server.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::HashSet;

pub const OP_UPSERT: &str = "upsert";
pub const OP_DELETE: &str = "delete";

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Op {
    pub op_id: String,
    pub entity: String,
    pub pk: String,
    pub kind: String,
    pub hlc: String,
    pub device_id: String,
    #[serde(default = "json_codec")]
    pub codec: String,
    #[serde(default)]
    pub payload: Value,
}

fn json_codec() -> String {
    "json".to_string()
}

impl Op {
    pub fn is_delete(&self) -> bool {
        self.kind == OP_DELETE
    }
}

#[derive(Clone, Debug)]
pub struct RemoteOp {
    #[allow(dead_code)]
    pub seq: i64,
    pub op: Op,
}

#[derive(Clone, Debug)]
pub struct PullBatch {
    pub ops: Vec<RemoteOp>,
    pub cursor: i64,
    pub has_more: bool,
}

pub trait Transport {
    fn push_ops(&self, vault_id: &str, ops: &[Op]) -> Result<(), String>;
    fn pull_ops(&self, vault_id: &str, cursor: i64, limit: usize) -> Result<PullBatch, String>;
    fn put_blob(&self, vault_id: &str, hash: &str, bytes: &[u8]) -> Result<(), String>;
    fn get_blob(&self, vault_id: &str, hash: &str) -> Result<Vec<u8>, String>;
}

/// HTTP client for `sync-server`. Blocking on purpose: the caller runs it on a
/// background thread, never on the UI thread.
pub struct HttpTransport {
    client: reqwest::blocking::Client,
    base: String,
    token: String,
}

const MAX_REQUEST_ATTEMPTS: usize = 4;
const RETRY_BASE_DELAY_MS: u64 = 500;

impl HttpTransport {
    pub fn new(base: &str, token: &str) -> Result<Self, String> {
        let client = reqwest::blocking::Client::builder()
            .timeout(std::time::Duration::from_secs(60))
            .build()
            .map_err(|error| error.to_string())?;
        Ok(Self {
            client,
            base: base.trim_end_matches('/').to_string(),
            token: token.to_string(),
        })
    }

    fn url(&self, vault: &str, tail: &str) -> String {
        format!("{}/v1/vaults/{}/{}", self.base, urlencode(vault), tail)
    }

    fn auth(
        &self,
        request: reqwest::blocking::RequestBuilder,
    ) -> reqwest::blocking::RequestBuilder {
        request.bearer_auth(&self.token)
    }
}

pub(super) fn send_with_retry(
    operation: &str,
    request: reqwest::blocking::RequestBuilder,
) -> Result<reqwest::blocking::Response, String> {
    for attempt in 0..MAX_REQUEST_ATTEMPTS {
        let Some(current) = request.try_clone() else {
            return request.send().map_err(|error| error.to_string());
        };
        match current.send() {
            Ok(response)
                if is_gateway_failure(response.status()) && attempt + 1 < MAX_REQUEST_ATTEMPTS =>
            {
                log::warn!(
                    "sync {operation} returned HTTP {}; retrying ({}/{})",
                    response.status(),
                    attempt + 1,
                    MAX_REQUEST_ATTEMPTS - 1
                );
            }
            Ok(response) => return Ok(response),
            Err(error)
                if retryable_transport_error(&error) && attempt + 1 < MAX_REQUEST_ATTEMPTS =>
            {
                log::warn!(
                    "sync {operation} failed: {error}; retrying ({}/{})",
                    attempt + 1,
                    MAX_REQUEST_ATTEMPTS - 1
                );
            }
            Err(error) => return Err(error.to_string()),
        }
        std::thread::sleep(std::time::Duration::from_millis(
            RETRY_BASE_DELAY_MS * (1u64 << attempt),
        ));
    }
    unreachable!("the final request attempt always returns")
}

fn is_gateway_failure(status: reqwest::StatusCode) -> bool {
    matches!(status.as_u16(), 502 | 503 | 504)
}

fn retryable_transport_error(error: &reqwest::Error) -> bool {
    // A timeout has already consumed the full 60s request budget; retrying it
    // would stall manual sync for minutes. Connection and request failures
    // happen immediately when the relay is restarting and are safe to retry.
    error.is_connect() || error.is_request()
}

fn urlencode(value: &str) -> String {
    let mut out = String::new();
    for byte in value.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(byte as char)
            }
            _ => out.push_str(&format!("%{byte:02X}")),
        }
    }
    out
}

impl Transport for HttpTransport {
    fn push_ops(&self, vault_id: &str, ops: &[Op]) -> Result<(), String> {
        if ops.is_empty() {
            return Ok(());
        }
        let request = self
            .auth(self.client.post(self.url(vault_id, "ops")))
            .json(&serde_json::json!({ "ops": ops }));
        let response = send_with_retry("push", request)?;
        if !response.status().is_success() {
            return Err(format!("push failed: HTTP {}", response.status()));
        }
        // A 2xx only means the relay answered. The batch is durable only when
        // every op id we sent is listed in `accepted`; otherwise we must keep
        // the local shadows and retry instead of pretending the push landed.
        let body: Value = response
            .json()
            .map_err(|error| format!("push response is not valid JSON: {error}"))?;
        let accepted = body
            .get("accepted")
            .and_then(Value::as_array)
            .ok_or_else(|| "push response has no accepted list".to_string())?;
        let mut accepted_ids = HashSet::with_capacity(accepted.len());
        for entry in accepted {
            let id = entry
                .as_str()
                .ok_or_else(|| "push response accepted list contains a non-string".to_string())?;
            accepted_ids.insert(id);
        }
        let missing: Vec<&str> = ops
            .iter()
            .map(|op| op.op_id.as_str())
            .filter(|id| !accepted_ids.contains(id))
            .collect();
        if let Some(first) = missing.first() {
            return Err(format!(
                "push response did not accept {} of {} ops (first missing: {first})",
                missing.len(),
                ops.len()
            ));
        }
        Ok(())
    }

    fn pull_ops(&self, vault_id: &str, cursor: i64, limit: usize) -> Result<PullBatch, String> {
        let request = self
            .auth(self.client.get(self.url(vault_id, "ops")))
            .query(&[("cursor", cursor.to_string()), ("limit", limit.to_string())]);
        let response = send_with_retry("pull", request)?;
        if !response.status().is_success() {
            return Err(format!("pull failed: HTTP {}", response.status()));
        }
        let body: serde_json::Value = response.json().map_err(|error| error.to_string())?;
        let ops = body
            .get("ops")
            .and_then(Value::as_array)
            .ok_or_else(|| "pull response has no ops".to_string())?
            .iter()
            .map(|entry| {
                let seq = entry.get("seq").and_then(Value::as_i64).unwrap_or(0);
                let op: Op =
                    serde_json::from_value(entry.get("op").cloned().unwrap_or(Value::Null))
                        .map_err(|error| format!("bad remote op: {error}"))?;
                Ok(RemoteOp { seq, op })
            })
            .collect::<Result<Vec<_>, String>>()?;
        let next = body.get("cursor").and_then(Value::as_i64).unwrap_or(cursor);
        let has_more = body
            .get("has_more")
            .and_then(Value::as_bool)
            .unwrap_or(false);
        Ok(PullBatch {
            ops,
            cursor: next,
            has_more,
        })
    }

    fn put_blob(&self, vault_id: &str, hash: &str, bytes: &[u8]) -> Result<(), String> {
        let request = self
            .auth(
                self.client
                    .put(self.url(vault_id, &format!("blobs/{hash}"))),
            )
            .header("content-type", "application/octet-stream")
            .body(bytes.to_vec());
        let response = send_with_retry("blob upload", request)?;
        if !response.status().is_success() {
            return Err(format!("blob upload failed: HTTP {}", response.status()));
        }
        Ok(())
    }

    fn get_blob(&self, vault_id: &str, hash: &str) -> Result<Vec<u8>, String> {
        let request = self.auth(
            self.client
                .get(self.url(vault_id, &format!("blobs/{hash}"))),
        );
        let response = send_with_retry("blob download", request)?;
        if !response.status().is_success() {
            return Err(format!("blob download failed: HTTP {}", response.status()));
        }
        response
            .bytes()
            .map(|bytes| bytes.to_vec())
            .map_err(|error| error.to_string())
    }
}

/// In-process implementation used by the convergence tests. It mirrors the
/// server contract: monotonic sequence, op-id dedupe, content-addressed blobs.
#[cfg(test)]
pub struct MemoryTransport {
    state: std::sync::Mutex<MemoryState>,
}

#[cfg(test)]
#[derive(Default)]
struct MemoryState {
    next_seq: i64,
    ops: Vec<RemoteOp>,
    seen: std::collections::HashSet<String>,
    blobs: std::collections::HashMap<String, Vec<u8>>,
}

#[cfg(test)]
impl MemoryTransport {
    pub fn new() -> Self {
        Self {
            state: std::sync::Mutex::new(MemoryState {
                next_seq: 1,
                ..Default::default()
            }),
        }
    }
}

#[cfg(test)]
impl Transport for MemoryTransport {
    fn push_ops(&self, _vault_id: &str, ops: &[Op]) -> Result<(), String> {
        let mut state = self.state.lock().map_err(|error| error.to_string())?;
        for op in ops {
            if state.seen.insert(op.op_id.clone()) {
                let seq = state.next_seq;
                state.ops.push(RemoteOp {
                    seq,
                    op: op.clone(),
                });
                state.next_seq += 1;
            }
        }
        Ok(())
    }

    fn pull_ops(&self, _vault_id: &str, cursor: i64, limit: usize) -> Result<PullBatch, String> {
        let state = self.state.lock().map_err(|error| error.to_string())?;
        let mut selected: Vec<RemoteOp> = state
            .ops
            .iter()
            .filter(|entry| entry.seq > cursor)
            .cloned()
            .collect();
        selected.sort_by_key(|entry| entry.seq);
        let has_more = selected.len() > limit;
        selected.truncate(limit);
        let next = selected.last().map(|entry| entry.seq).unwrap_or(cursor);
        Ok(PullBatch {
            ops: selected,
            cursor: next,
            has_more,
        })
    }

    fn put_blob(&self, _vault_id: &str, hash: &str, bytes: &[u8]) -> Result<(), String> {
        let mut state = self.state.lock().map_err(|error| error.to_string())?;
        state.blobs.insert(hash.to_string(), bytes.to_vec());
        Ok(())
    }

    fn get_blob(&self, _vault_id: &str, hash: &str) -> Result<Vec<u8>, String> {
        let state = self.state.lock().map_err(|error| error.to_string())?;
        state
            .blobs
            .get(hash)
            .cloned()
            .ok_or_else(|| format!("blob {hash} not found"))
    }
}

#[cfg(test)]
mod http_tests {
    use std::io::{Read, Write};
    use std::net::{TcpListener, TcpStream};
    use std::time::{Duration, Instant};

    use super::*;

    type Reply = (u16, &'static str, &'static str);

    fn fake_server(replies: Vec<Reply>) -> (String, std::thread::JoinHandle<usize>) {
        let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
        listener.set_nonblocking(true).expect("nonblocking");
        let address = listener.local_addr().expect("address");
        let handle = std::thread::spawn(move || {
            let deadline = Instant::now() + Duration::from_secs(10);
            let mut served = 0;
            for (status, reason, body) in replies {
                let (mut stream, _) = loop {
                    match listener.accept() {
                        Ok(pair) => break pair,
                        Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {
                            if Instant::now() >= deadline {
                                return served;
                            }
                            std::thread::sleep(Duration::from_millis(10));
                        }
                        Err(error) => panic!("accept failed: {error}"),
                    }
                };
                read_request(&mut stream);
                write!(
                    stream,
                    "HTTP/1.1 {status} {reason}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                    body.len()
                )
                .expect("write response");
                stream.flush().expect("flush response");
                served += 1;
            }
            served
        });
        (format!("http://{address}"), handle)
    }

    fn read_request(stream: &mut TcpStream) {
        stream
            .set_read_timeout(Some(Duration::from_secs(5)))
            .expect("read timeout");
        let deadline = Instant::now() + Duration::from_secs(10);
        let mut data = Vec::new();
        let mut chunk = [0u8; 4096];
        let mut expected = None;
        loop {
            match stream.read(&mut chunk) {
                Ok(0) => break,
                Ok(count) => {
                    data.extend_from_slice(&chunk[..count]);
                    if expected.is_none() {
                        if let Some(header_end) =
                            data.windows(4).position(|window| window == b"\r\n\r\n")
                        {
                            let headers =
                                String::from_utf8_lossy(&data[..header_end]).to_ascii_lowercase();
                            let content_length = headers
                                .lines()
                                .find_map(|line| {
                                    line.strip_prefix("content-length:")
                                        .and_then(|value| value.trim().parse::<usize>().ok())
                                })
                                .unwrap_or(0);
                            expected = Some(header_end + 4 + content_length);
                        }
                    }
                    if expected.is_some_and(|total| data.len() >= total) {
                        break;
                    }
                }
                Err(error)
                    if matches!(
                        error.kind(),
                        std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut
                    ) =>
                {
                    // Under a loaded test runner the client can be scheduled
                    // slowly; keep waiting instead of answering an incomplete
                    // request (closing with unread bytes resets the response).
                    if Instant::now() >= deadline {
                        break;
                    }
                }
                Err(_) => break,
            }
        }
    }

    #[test]
    fn put_blob_retries_gateway_failures() {
        let (base, server) = fake_server(vec![
            (502, "Bad Gateway", ""),
            (503, "Service Unavailable", ""),
            (200, "OK", "{\"ok\":true}"),
        ]);
        let transport = HttpTransport::new(&base, "token").expect("transport");
        transport
            .put_blob("vault", &"a".repeat(64), b"hello")
            .expect("upload after retry");
        assert_eq!(server.join().expect("server"), 3);
    }

    #[test]
    fn pull_ops_retries_gateway_failures() {
        let (base, server) = fake_server(vec![
            (504, "Gateway Timeout", ""),
            (200, "OK", "{\"ops\":[],\"cursor\":7,\"has_more\":false}"),
        ]);
        let transport = HttpTransport::new(&base, "token").expect("transport");
        let batch = transport
            .pull_ops("vault", 3, 200)
            .expect("pull after retry");
        assert_eq!(batch.cursor, 7);
        assert!(batch.ops.is_empty());
        assert!(!batch.has_more);
        assert_eq!(server.join().expect("server"), 2);
    }

    #[test]
    fn push_ops_and_blob_download_retry_gateway_failures() {
        let op = Op {
            op_id: "op-1".to_string(),
            entity: "table:annotations".to_string(),
            pk: "annotation-1".to_string(),
            kind: OP_UPSERT.to_string(),
            hlc: "1".to_string(),
            device_id: "device-1".to_string(),
            codec: "json".to_string(),
            payload: serde_json::json!({}),
        };
        let (base, server) = fake_server(vec![
            (503, "Service Unavailable", ""),
            (200, "OK", "{\"accepted\":[\"op-1\"]}"),
        ]);
        let transport = HttpTransport::new(&base, "token").expect("transport");
        transport
            .push_ops("vault", &[op])
            .expect("push after retry");
        assert_eq!(server.join().expect("server"), 2);

        let (base, server) = fake_server(vec![(502, "Bad Gateway", ""), (200, "OK", "payload")]);
        let transport = HttpTransport::new(&base, "token").expect("transport");
        let bytes = transport
            .get_blob("vault", &"a".repeat(64))
            .expect("download after retry");
        assert_eq!(bytes, b"payload");
        assert_eq!(server.join().expect("server"), 2);
    }

    #[test]
    fn non_transient_status_is_not_retried() {
        let (base, server) = fake_server(vec![(401, "Unauthorized", "")]);
        let transport = HttpTransport::new(&base, "token").expect("transport");
        let error = transport
            .put_blob("vault", &"a".repeat(64), b"hello")
            .expect_err("rejected upload");
        assert_eq!(error, "blob upload failed: HTTP 401 Unauthorized");
        assert_eq!(server.join().expect("server"), 1);
    }

    fn sample_op(id: &str) -> Op {
        Op {
            op_id: id.to_string(),
            entity: "file".to_string(),
            pk: "notes/a.md".to_string(),
            kind: OP_UPSERT.to_string(),
            hlc: "1".to_string(),
            device_id: "device-1".to_string(),
            codec: "json".to_string(),
            payload: serde_json::json!({ "path": "notes/a.md" }),
        }
    }

    #[test]
    fn push_rejects_a_response_without_the_accepted_list() {
        let (base, server) = fake_server(vec![(200, "OK", "{\"ok\":true}")]);
        let transport = HttpTransport::new(&base, "token").expect("transport");
        let error = transport
            .push_ops("vault", &[sample_op("op-1")])
            .expect_err("missing accepted list must fail");
        assert!(error.contains("accepted"), "unexpected error: {error}");
        assert_eq!(server.join().expect("server"), 1);
    }

    #[test]
    fn push_rejects_a_response_that_omits_sent_ops() {
        let (base, server) = fake_server(vec![(200, "OK", "{\"accepted\":[\"op-1\"]}")]);
        let transport = HttpTransport::new(&base, "token").expect("transport");
        let error = transport
            .push_ops("vault", &[sample_op("op-1"), sample_op("op-2")])
            .expect_err("partial acceptance must fail");
        assert!(error.contains("op-2"), "unexpected error: {error}");
        assert_eq!(server.join().expect("server"), 1);
    }

    #[test]
    fn push_rejects_a_non_array_accepted_field() {
        let (base, server) = fake_server(vec![(200, "OK", "{\"accepted\":\"op-1\"}")]);
        let transport = HttpTransport::new(&base, "token").expect("transport");
        let error = transport
            .push_ops("vault", &[sample_op("op-1")])
            .expect_err("non-array accepted must fail");
        assert!(error.contains("accepted"), "unexpected error: {error}");
        assert_eq!(server.join().expect("server"), 1);
    }

    #[test]
    fn push_rejects_non_string_entries_in_accepted() {
        let (base, server) = fake_server(vec![(200, "OK", "{\"accepted\":[1]}")]);
        let transport = HttpTransport::new(&base, "token").expect("transport");
        let error = transport
            .push_ops("vault", &[sample_op("op-1")])
            .expect_err("non-string accepted entry must fail");
        assert!(error.contains("non-string"), "unexpected error: {error}");
        assert_eq!(server.join().expect("server"), 1);
    }
}
