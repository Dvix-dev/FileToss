//! Offline Ed25519 license verification.
//!
//! Keys have the form `FILETOSS-<payload>.<signature>`, where both parts are
//! base64url. The payload is JSON signed with the private key; the app only
//! embeds the public half, so it never phones home.

use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use base64::Engine;
use ed25519_dalek::{Signature, VerifyingKey};

use serde_json::Value;

/// Public half of the FileToss license signing key.
pub const PUBLIC_KEY: &str = "nJfko8xDrRT0FRultKX3wUOz5TNL5GhXUW2fFNfcxGg";
pub const PREFIX: &str = "FILETOSS-";

fn decode_b64(s: &str) -> Option<Vec<u8>> {
    let s = s.trim().trim_end_matches('=');
    URL_SAFE_NO_PAD.decode(s).ok()
}

/// Remove all whitespace (copied keys often contain line breaks).
pub fn clean_key(key: &str) -> String {
    key.chars().filter(|c| !c.is_whitespace()).collect()
}

/// Return the payload if the signature is valid, otherwise `None`.
pub fn verify_key(key: &str) -> Option<Value> {
    verify_key_with(key, PUBLIC_KEY)
}

pub fn verify_key_with(key: &str, public_b64: &str) -> Option<Value> {
    let clean = clean_key(key);
    let head = clean.get(..PREFIX.len())?;
    if !head.eq_ignore_ascii_case(PREFIX) {
        return None;
    }
    let body = &clean[PREFIX.len()..];
    let (payload_b64, sig_b64) = body.split_once('.')?;

    let public_bytes: [u8; 32] = decode_b64(public_b64)?.try_into().ok()?;
    let payload_bytes = decode_b64(payload_b64)?;
    let sig_bytes = decode_b64(sig_b64)?;
    let sig_array: [u8; 64] = sig_bytes.try_into().ok()?;

    let verifying_key = VerifyingKey::from_bytes(&public_bytes).ok()?;
    let signature = Signature::from_bytes(&sig_array);
    verifying_key
        .verify_strict(&payload_bytes, &signature)
        .ok()?;

    let payload: Value = serde_json::from_slice(&payload_bytes).ok()?;
    let obj = payload.as_object()?;
    if obj.get("v")?.as_i64()? != 1 {
        return None;
    }
    Some(payload)
}

#[cfg(test)]
mod tests {
    use super::*;
    use ed25519_dalek::{Signer, SigningKey};

    fn make_key(seed: u8, payload: &[u8]) -> (String, String) {
        let signing = SigningKey::from_bytes(&[seed; 32]);
        let verifying = signing.verifying_key();
        let public = URL_SAFE_NO_PAD.encode(verifying.to_bytes());
        let sig = signing.sign(payload);
        let key = format!(
            "FILETOSS-{}.{}",
            URL_SAFE_NO_PAD.encode(payload),
            URL_SAFE_NO_PAD.encode(sig.to_bytes())
        );
        (key, public)
    }

    #[test]
    fn accepts_valid_signature() {
        let payload = br#"{"v":1,"id":"chk_12345678","email":"a@b.c","iat":1700000000}"#;
        let (key, public) = make_key(7, payload);
        let parsed = verify_key_with(&key, &public).expect("valid key");
        assert_eq!(parsed["email"], "a@b.c");
    }

    #[test]
    fn rejects_tampering_and_wrong_version() {
        let payload = br#"{"v":1,"id":"chk_12345678","email":"a@b.c"}"#;
        let (key, public) = make_key(9, payload);
        let tampered = key.replace("FILETOSS-", "FILETOSS-x");
        assert!(verify_key_with(&tampered, &public).is_none());

        let payload_v2 = br#"{"v":2,"id":"chk_12345678"}"#;
        let (key2, public2) = make_key(9, payload_v2);
        assert!(verify_key_with(&key2, &public2).is_none());
        assert!(verify_key_with("not-a-key", &public).is_none());
    }

    #[test]
    fn ignores_whitespace_wrapped_keys() {
        let payload = br#"{"v":1,"email":"x@y.z"}"#;
        let (key, public) = make_key(3, payload);
        let wrapped = format!("  {}\n ", key);
        assert!(verify_key_with(&wrapped, &public).is_some());
    }
}
