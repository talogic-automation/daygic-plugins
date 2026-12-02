//! Checks a channel index as daygic does: its signature first, then its schema.

use super::ed25519_signature_validator::verify_signature;
use crate::channel::{validate_channel_index, ChannelIndex};

/// Checks `index.json` against its signature (`index.json.sig`) and the channel's public key,
/// then against the index schema.
///
/// # Parameters
///
/// - `index`: the exact bytes of `index.json`.
/// - `signature`: the text of `index.json.sig`.
/// - `public_key`: the channel's public key (`ed25519:...`).
///
/// # Returns
///
/// The index.
///
/// # Errors
///
/// Returns the first check that fails.
pub fn verify_signed_index(
    index: &[u8],
    signature: &str,
    public_key: &str,
) -> Result<ChannelIndex, String> {
    verify_signature(public_key, index, signature)?;
    let json = serde_json::from_slice(index).map_err(|error| format!("index.json: {error}"))?;
    validate_channel_index(&json).map_err(|broken| broken.join("; "))
}

#[cfg(test)]
mod tests {
    use super::*;
    use base64::engine::general_purpose::STANDARD;
    use base64::Engine;
    use ed25519_dalek::{Signer, SigningKey};

    #[test]
    fn a_signed_index_is_read_and_a_changed_one_refused() {
        let key = SigningKey::from_bytes(&[9u8; 32]);
        let public = format!(
            "ed25519:{}",
            STANDARD.encode(key.verifying_key().to_bytes())
        );
        let index = br#"{"format":1,"channel":"talogic","name":"talogic","plugins":[]}"#;
        let signature = STANDARD.encode(key.sign(index).to_bytes());
        let read = verify_signed_index(index, &signature, &public).unwrap();
        assert_eq!(read.channel.as_str(), "talogic");
        let changed = br#"{"format":1,"channel":"evil","name":"talogic","plugins":[]}"#;
        assert_eq!(
            verify_signed_index(changed, &signature, &public).unwrap_err(),
            "the signature does not match"
        );
    }
}
