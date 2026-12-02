//! Ed25519 keys and signatures, as base64 text, and SHA-256 digests.

use base64::engine::general_purpose::STANDARD;
use base64::Engine;
use ed25519_dalek::{Signature, Signer, SigningKey, VerifyingKey};
use sha2::{Digest, Sha256};

/// The prefix of a public key in text.
const PUBLIC_PREFIX: &str = "ed25519:";

/// A new key pair, as text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KeyPair {
    /// The private key: base64 of the 32-byte seed. It belongs only in a secret store.
    pub private: String,
    /// The public key: `ed25519:` and base64 of its 32 bytes.
    pub public: String,
}

/// Makes a key pair from the system's random source.
///
/// # Returns
///
/// The key pair.
///
/// # Errors
///
/// Returns why the system gave no random bytes.
pub fn new_key_pair() -> Result<KeyPair, String> {
    let mut seed = [0u8; 32];
    getrandom::fill(&mut seed).map_err(|error| format!("no random bytes: {error}"))?;
    let key = SigningKey::from_bytes(&seed);
    Ok(KeyPair {
        private: STANDARD.encode(seed),
        public: public_text(&key.verifying_key()),
    })
}

fn public_text(key: &VerifyingKey) -> String {
    format!("{PUBLIC_PREFIX}{}", STANDARD.encode(key.to_bytes()))
}

/// The signing key of a private key in text.
///
/// # Parameters
///
/// - `private`: base64 of the 32-byte seed.
///
/// # Returns
///
/// The key.
///
/// # Errors
///
/// Returns why the text is not a private key. The message never repeats the text.
pub fn signing_key_from(private: &str) -> Result<SigningKey, String> {
    let bytes = STANDARD
        .decode(private.trim())
        .map_err(|_| "the private key is not base64".to_string())?;
    let seed: [u8; 32] = bytes
        .try_into()
        .map_err(|_| "the private key is not 32 bytes".to_string())?;
    Ok(SigningKey::from_bytes(&seed))
}

/// The public key of a signing key, as text.
///
/// # Parameters
///
/// - `key`: the signing key.
///
/// # Returns
///
/// `ed25519:` and base64 of the public key.
#[cfg(test)]
pub fn public_key_of(key: &SigningKey) -> String {
    public_text(&key.verifying_key())
}

/// Signs `message`.
///
/// # Parameters
///
/// - `key`: the signing key.
/// - `message`: the bytes to sign.
///
/// # Returns
///
/// The signature, base64.
pub fn sign(key: &SigningKey, message: &[u8]) -> String {
    STANDARD.encode(key.sign(message).to_bytes())
}

/// Checks a signature.
///
/// # Parameters
///
/// - `public`: the public key as text (`ed25519:...`).
/// - `message`: the bytes that were signed.
/// - `signature`: the signature, base64.
///
/// # Errors
///
/// Returns why the key or the signature is not valid, or that the signature does not match.
pub fn verify(public: &str, message: &[u8], signature: &str) -> Result<(), String> {
    let key_bytes = STANDARD
        .decode(
            public
                .trim()
                .strip_prefix(PUBLIC_PREFIX)
                .ok_or("the public key is not ed25519:...")?,
        )
        .map_err(|_| "the public key is not base64".to_string())?;
    let key_bytes: [u8; 32] = key_bytes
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

/// The SHA-256 of `bytes`.
///
/// # Parameters
///
/// - `bytes`: the bytes.
///
/// # Returns
///
/// The 32-byte digest.
pub fn sha256(bytes: &[u8]) -> [u8; 32] {
    Sha256::digest(bytes).into()
}

/// The SHA-256 of `bytes`, as lowercase hex.
///
/// # Parameters
///
/// - `bytes`: the bytes.
///
/// # Returns
///
/// 64 hex characters.
pub fn sha256_hex(bytes: &[u8]) -> String {
    sha256(bytes)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn signs_and_verifies_and_refuses_a_change() {
        let pair = new_key_pair().unwrap();
        let key = signing_key_from(&pair.private).unwrap();
        assert_eq!(public_key_of(&key), pair.public);
        let signature = sign(&key, b"index");
        assert_eq!(verify(&pair.public, b"index", &signature), Ok(()));
        assert!(verify(&pair.public, b"other", &signature).is_err());
        assert!(signing_key_from("not base64!").is_err());
        assert_eq!(sha256_hex(b"").len(), 64);
    }
}
