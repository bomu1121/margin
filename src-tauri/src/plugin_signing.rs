use base64::{Engine as _, engine::general_purpose::STANDARD};
use ed25519_dalek::{Signature, VerifyingKey};

use crate::plugins::PluginSignature;

const RELEASE_DOMAIN: &[u8] = b"wensu-plugin-v1\0";

struct TrustedKey {
    key_id: &'static str,
    public_key_base64: &'static str,
    revoked: bool,
}

/// Only public keys belong here. Release private keys live outside the
/// repository (password manager / CI secret) and are never bundled.
static PRODUCTION_KEYS: [TrustedKey; 2] = [
    // Rotated in P455 because the 2026 private key was generated on another
    // machine and is not available here. The old key stays trusted so every
    // release already published with it still verifies.
    TrustedKey {
        key_id: "wensu-plugins-2027",
        public_key_base64: "ma5GurhQKgbB2wg3+ccxnqixipiDlPVZ/7SjxWeIL6o=",
        revoked: false,
    },
    TrustedKey {
        key_id: "wensu-plugins-2026",
        public_key_base64: "wilcW20891IsAmBi7R19zQwTzh4FoaL3T1VIy6MEUK8=",
        revoked: false,
    },
];

#[cfg(test)]
static TEST_KEYS: [TrustedKey; 4] = [
    TrustedKey {
        key_id: "test-rfc8032",
        public_key_base64: "11qYAYKxCrfVS/7TyWQHOg7hcvPapiMlrwIaaPcHURo=",
        revoked: false,
    },
    TrustedKey {
        key_id: "test-revoked",
        public_key_base64: "11qYAYKxCrfVS/7TyWQHOg7hcvPapiMlrwIaaPcHURo=",
        revoked: true,
    },
    TrustedKey {
        key_id: "wensu-plugins-2027",
        public_key_base64: "ma5GurhQKgbB2wg3+ccxnqixipiDlPVZ/7SjxWeIL6o=",
        revoked: false,
    },
    TrustedKey {
        key_id: "wensu-plugins-2026",
        public_key_base64: "wilcW20891IsAmBi7R19zQwTzh4FoaL3T1VIy6MEUK8=",
        revoked: false,
    },
];

fn trusted_keys() -> &'static [TrustedKey] {
    #[cfg(test)]
    {
        &TEST_KEYS
    }
    #[cfg(not(test))]
    {
        &PRODUCTION_KEYS
    }
}

pub(crate) fn release_payload(
    id: &str,
    version: &str,
    sha256: &str,
    min_app_version: &str,
) -> Vec<u8> {
    let mut payload = Vec::with_capacity(
        RELEASE_DOMAIN.len() + id.len() + version.len() + sha256.len() + min_app_version.len() + 3,
    );
    payload.extend_from_slice(RELEASE_DOMAIN);
    payload.extend_from_slice(id.as_bytes());
    payload.push(0);
    payload.extend_from_slice(version.as_bytes());
    payload.push(0);
    payload.extend_from_slice(sha256.to_ascii_lowercase().as_bytes());
    payload.push(0);
    payload.extend_from_slice(min_app_version.as_bytes());
    payload
}

pub(crate) fn verify_release_signature(
    id: &str,
    version: &str,
    sha256: &str,
    min_app_version: &str,
    signature: Option<&PluginSignature>,
) -> Result<(), String> {
    let signature = signature.ok_or_else(|| "插件包缺少发布者签名，市场安装已拒绝".to_string())?;
    let payload = release_payload(id, version, sha256, min_app_version);
    verify_payload(&payload, signature, trusted_keys(), "插件包")
}

pub(crate) fn verify_catalog_signature(
    catalog_bytes: &[u8],
    signature: &PluginSignature,
) -> Result<(), String> {
    verify_payload(catalog_bytes, signature, trusted_keys(), "插件索引")
}

fn verify_payload(
    payload: &[u8],
    signature: &PluginSignature,
    keys: &[TrustedKey],
    subject: &str,
) -> Result<(), String> {
    let key = keys
        .iter()
        .find(|key| key.key_id == signature.key_id)
        .ok_or_else(|| format!("{subject}签名使用了未知密钥：{}", signature.key_id))?;
    if key.revoked {
        return Err(format!("{subject}签名密钥已撤销：{}", signature.key_id));
    }

    let public_bytes = STANDARD
        .decode(key.public_key_base64)
        .map_err(|_| format!("{subject}内置公钥格式错误"))?;
    let public_bytes: [u8; 32] = public_bytes
        .try_into()
        .map_err(|_| format!("{subject}内置公钥长度不是 32 字节"))?;
    let verifying_key = VerifyingKey::from_bytes(&public_bytes)
        .map_err(|_| format!("{subject}内置公钥不是有效 Ed25519 公钥"))?;

    let signature_bytes = STANDARD
        .decode(&signature.value)
        .map_err(|_| format!("{subject}签名不是标准 Base64"))?;
    if signature_bytes.len() != 64 {
        return Err(format!("{subject}签名长度不是 64 字节"));
    }
    let signature =
        Signature::from_slice(&signature_bytes).map_err(|_| format!("{subject}签名格式错误"))?;
    verifying_key
        .verify_strict(payload, &signature)
        .map_err(|_| format!("{subject}签名无效或密钥不受信任"))
}

#[cfg(test)]
pub(crate) const TEST_SEED: [u8; 32] = [
    0x9d, 0x61, 0xb1, 0x9d, 0xef, 0xfd, 0x5a, 0x60, 0xba, 0x84, 0x4a, 0xf4, 0x92, 0xec, 0x2c, 0xc4,
    0x44, 0x49, 0xc5, 0x69, 0x7b, 0x32, 0x69, 0x19, 0x70, 0x3b, 0xac, 0x03, 0x1c, 0xae, 0x7f, 0x60,
];

#[cfg(test)]
pub(crate) fn test_signature_with_seed(
    seed: [u8; 32],
    key_id: &str,
    payload: &[u8],
) -> PluginSignature {
    use ed25519_dalek::{Signer, SigningKey};

    let signing_key = SigningKey::from_bytes(&seed);
    let signature = signing_key.sign(payload);
    PluginSignature {
        key_id: key_id.to_string(),
        value: STANDARD.encode(signature.to_bytes()),
    }
}

#[cfg(test)]
pub(crate) fn test_release_signature(
    id: &str,
    version: &str,
    sha256: &str,
    min_app_version: &str,
) -> PluginSignature {
    let payload = release_payload(id, version, sha256, min_app_version);
    test_signature_with_seed(TEST_SEED, "test-rfc8032", &payload)
}

#[cfg(test)]
pub(crate) fn test_catalog_signature(catalog_bytes: &[u8]) -> PluginSignature {
    test_signature_with_seed(TEST_SEED, "test-rfc8032", catalog_bytes)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn payload() -> Vec<u8> {
        release_payload("gitpane.workbench", "0.2.1", &"A".repeat(64), "")
    }

    fn verify(signature: &PluginSignature) -> Result<(), String> {
        verify_payload(&payload(), signature, &TEST_KEYS, "插件包")
    }

    #[test]
    fn release_payload_matches_the_domain_separated_contract() {
        assert_eq!(
            payload(),
            format!(
                "wensu-plugin-v1\0gitpane.workbench\00.2.1\0{}\0",
                "a".repeat(64)
            )
            .into_bytes()
        );
    }

    #[test]
    fn accepts_a_trusted_ed25519_signature() {
        verify(&test_signature_with_seed(
            TEST_SEED,
            "test-rfc8032",
            &payload(),
        ))
        .unwrap();
    }

    #[test]
    fn rejects_tampered_payload_and_replayed_metadata() {
        let signature = test_signature_with_seed(TEST_SEED, "test-rfc8032", &payload());
        let tampered = release_payload("gitpane.workbench", "0.2.1", &"b".repeat(64), "");
        assert!(
            verify_payload(&tampered, &signature, &TEST_KEYS, "插件包")
                .unwrap_err()
                .contains("签名无效")
        );

        for replayed in [
            release_payload("other.workbench", "0.2.1", &"a".repeat(64), ""),
            release_payload("gitpane.workbench", "0.2.2", &"a".repeat(64), ""),
            release_payload("gitpane.workbench", "0.2.1", &"a".repeat(64), "9.9.9"),
        ] {
            assert!(
                verify_payload(&replayed, &signature, &TEST_KEYS, "插件包")
                    .unwrap_err()
                    .contains("签名无效")
            );
        }
    }

    #[test]
    fn rejects_wrong_unknown_and_revoked_keys() {
        let wrong_seed = [7u8; 32];
        let wrong = test_signature_with_seed(wrong_seed, "test-rfc8032", &payload());
        assert!(verify(&wrong).unwrap_err().contains("签名无效"));

        let mut unknown = test_signature_with_seed(TEST_SEED, "not-trusted", &payload());
        assert!(verify(&unknown).unwrap_err().contains("未知密钥"));

        unknown.key_id = "test-revoked".into();
        assert!(verify(&unknown).unwrap_err().contains("已撤销"));
    }

    #[test]
    fn rejects_missing_malformed_and_wrong_length_signatures() {
        let missing =
            verify_release_signature("gitpane.workbench", "0.2.1", &"a".repeat(64), "", None)
                .unwrap_err();
        assert!(missing.contains("缺少发布者签名"));

        let mut malformed = test_signature_with_seed(TEST_SEED, "test-rfc8032", &payload());
        malformed.value = "not-base64".into();
        assert!(verify(&malformed).unwrap_err().contains("Base64"));

        let mut short = test_signature_with_seed(TEST_SEED, "test-rfc8032", &payload());
        short.value = STANDARD.encode([0u8; 63]);
        assert!(verify(&short).unwrap_err().contains("长度"));
    }

    #[test]
    fn production_ring_trusts_both_release_keys() {
        // A rotation must never leave the ring without the key that signed the
        // live index, and every trusted entry must decode to a real 32-byte key.
        let ids: Vec<&str> = PRODUCTION_KEYS.iter().map(|key| key.key_id).collect();
        assert_eq!(ids, vec!["wensu-plugins-2027", "wensu-plugins-2026"]);
        for key in PRODUCTION_KEYS.iter() {
            assert!(!key.revoked, "{} must stay usable", key.key_id);
            let bytes = STANDARD.decode(key.public_key_base64).expect("base64 key");
            assert_eq!(bytes.len(), 32, "{} must be 32 bytes", key.key_id);
        }
    }

    #[test]
    fn catalog_signature_covers_raw_bytes() {
        let bytes = br#"{"schemaVersion":1}"#;
        let signature = test_catalog_signature(bytes);
        verify_catalog_signature(bytes, &signature).unwrap();

        let mut changed = bytes.to_vec();
        changed.push(b' ');
        assert!(
            verify_catalog_signature(&changed, &signature)
                .unwrap_err()
                .contains("签名无效")
        );
    }
}
