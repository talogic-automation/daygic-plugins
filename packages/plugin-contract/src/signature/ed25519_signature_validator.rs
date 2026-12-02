//! Checks an Ed25519 signature given as base64 text against a public key given as text.

use base64::engine::general_purpose::STANDARD;
use base64::Engine;
use ed25519_dalek::{Signature, VerifyingKey};

/// The prefix of a public key in text.
const PUBLIC_PREFIX: &str = "ed25519:";

/// Checks a signature.
///
/// # Parameters
///
/// - `public_key`: the public key as text: `ed25519:` and base64 of its 32 bytes.
/// - `message`: the bytes that were signed.
/// - `signature`: the signature, base64 of its 64 bytes.
///
/// # Errors
///
/// Returns why the key or the signature is not valid, or that the signature does not match.
pub fn verify_signature(public_key: &str, message: &[u8], signature: &str) -> Result<(), String> {
    let key_text = public_key
        .trim()
        .strip_prefix(PUBLIC_PREFIX)
        .ok_or("the public key is not ed25519:...")?;
    let key_bytes: [u8; 32] = STANDARD
        .decode(key_text)
        .map_err(|_| "the public key is not base64".to_string())?
        .try_into()
        .map_err(|_| "the public key is not 32 bytes".to_string())?;
    let key = VerifyingKey::from_bytes(&key_bytes).map_err(|error| error.to_string())?;
    let signature_bytes: [u8; 64] = STANDARD
        .decode(signature.trim())
        .map_err(|_| "the signature is not base64".to_string())?
        .try_into()
        .map_err(|_| "the signature is not 64 bytes".to_string())?;
    key.verify_strict(message, &Signature::from_bytes(&signature_bytes))
        .map_err(|_| "the signature does not match".to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use ed25519_dalek::{Signer, SigningKey};

    fn key_pair() -> (SigningKey, String) {
        let key = SigningKey::from_bytes(&[7u8; 32]);
        let public = format!(
            "ed25519:{}",
            STANDARD.encode(key.verifying_key().to_bytes())
        );
        (key, public)
    }

    #[test]
    fn accepts_its_signature_and_refuses_a_change() {
        let (key, public) = key_pair();
        let signature = STANDARD.encode(key.sign(b"index").to_bytes());
        assert_eq!(verify_signature(&public, b"index", &signature), Ok(()));
        assert_eq!(
            verify_signature(&public, b"other", &signature),
            Err("the signature does not match".into())
        );
        assert!(verify_signature("rsa:abc", b"index", &signature).is_err());
        assert!(verify_signature(&public, b"index", "not base64!").is_err());
    }
}
