//! Desktop-side helpers for one-time mobile pairing and device management.
//!
//! The desktop authenticates with the vault credential. The public server URL
//! comes from the sync server's `SYNC_PUBLIC_URL` setting, so the pairing
//! payload never needs to embed the long-lived vault token.

use std::time::Duration;

use serde::{Deserialize, Serialize};

use super::transport::send_with_retry;

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PairingSession {
    pub code: String,
    pub expires_at: i64,
    pub server_url: String,
    pub payload: String,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PairingDevice {
    pub id: String,
    pub name: String,
    pub created_at: i64,
    pub last_seen_at: i64,
}

#[derive(Deserialize)]
struct PairingResponse {
    code: String,
    expires_at: i64,
    server_url: String,
    payload: String,
}

#[derive(Deserialize)]
struct DeviceListResponse {
    devices: Vec<DeviceInfoResponse>,
}

#[derive(Deserialize)]
struct DeviceInfoResponse {
    id: String,
    name: String,
    created_at: i64,
    last_seen_at: i64,
}

fn client() -> Result<reqwest::blocking::Client, String> {
    reqwest::blocking::Client::builder()
        .timeout(Duration::from_secs(12))
        .build()
        .map_err(|error| error.to_string())
}

fn vault_url(base: &str, vault_id: &str, tail: &str) -> String {
    format!(
        "{}/v1/vaults/{}/{}",
        base.trim().trim_end_matches('/'),
        urlencode(vault_id),
        tail
    )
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

fn response_error(prefix: &str, response: reqwest::blocking::Response) -> String {
    let status = response.status();
    let body = response.text().unwrap_or_default();
    let body = body.trim();
    if body.is_empty() {
        format!("{prefix}: HTTP {status}")
    } else {
        format!("{prefix}: HTTP {status} ({body})")
    }
}

pub fn create_pairing_code(
    server_url: &str,
    vault_id: &str,
    owner_token: &str,
    ttl_seconds: Option<i64>,
) -> Result<PairingSession, String> {
    let request = client()?
        .post(vault_url(server_url, vault_id, "pairing-codes"))
        .bearer_auth(owner_token)
        .json(&serde_json::json!({
            "ttl_seconds": ttl_seconds.unwrap_or(300),
        }));
    let response = send_with_retry("create pairing code", request)
        .map_err(|error| format!("创建连接码失败: {error}"))?;
    if !response.status().is_success() {
        return Err(response_error("创建连接码失败", response));
    }
    let result: PairingResponse = response
        .json()
        .map_err(|error| format!("连接码响应无法解析: {error}"))?;
    if result.server_url.trim().is_empty() {
        return Err("同步服务尚未配置公网 HTTPS 地址（SYNC_PUBLIC_URL）".to_string());
    }
    Ok(PairingSession {
        code: result.code,
        expires_at: result.expires_at,
        server_url: result.server_url,
        payload: result.payload,
    })
}

pub fn list_devices(
    server_url: &str,
    vault_id: &str,
    owner_token: &str,
) -> Result<Vec<PairingDevice>, String> {
    let request = client()?
        .get(vault_url(server_url, vault_id, "devices"))
        .bearer_auth(owner_token);
    let response = send_with_retry("list devices", request)
        .map_err(|error| format!("读取已连接设备失败: {error}"))?;
    if !response.status().is_success() {
        return Err(response_error("读取已连接设备失败", response));
    }
    let result: DeviceListResponse = response
        .json()
        .map_err(|error| format!("设备列表响应无法解析: {error}"))?;
    Ok(result
        .devices
        .into_iter()
        .map(|device| PairingDevice {
            id: device.id,
            name: device.name,
            created_at: device.created_at,
            last_seen_at: device.last_seen_at,
        })
        .collect())
}

pub fn revoke_device(
    server_url: &str,
    vault_id: &str,
    owner_token: &str,
    device_id: &str,
) -> Result<(), String> {
    let request = client()?
        .delete(vault_url(
            server_url,
            vault_id,
            &format!("devices/{}", urlencode(device_id)),
        ))
        .bearer_auth(owner_token);
    let response = send_with_retry("revoke device", request)
        .map_err(|error| format!("撤销设备失败: {error}"))?;
    if !response.status().is_success() {
        return Err(response_error("撤销设备失败", response));
    }
    Ok(())
}
