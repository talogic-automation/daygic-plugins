//! Ed25519 keys and signatures, as base64 text.

use base64::engine::general_purpose::STANDARD;
use base64::Engine;
use ed25519_dalek::{Signer, SigningKey, VerifyingKey};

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

#[cfg(test)]
mod tests {
    use super::*;
    use daygic_plugin_contract::signature::verify_signature as verify;

    #[test]
    fn signs_and_verifies_and_refuses_a_change() {
        let pair = new_key_pair().unwrap();
        let key = signing_key_from(&pair.private).unwrap();
        assert_eq!(public_key_of(&key), pair.public);
        let signature = sign(&key, b"index");
        assert_eq!(verify(&pair.public, b"index", &signature), Ok(()));
        assert!(verify(&pair.public, b"other", &signature).is_err());
        assert!(signing_key_from("not base64!").is_err());
    }
}
