//! Command `keygen`: makes the channel's key pair.

use std::fs;
use std::path::Path;

use crate::integrations::signing::new_key_pair;

/// Makes a key pair and writes the private key to `private` and the public key to `public`.
/// The private key belongs only in a secret store (the `CHANNEL_SIGNING_KEY` secret); keep its
/// file outside every repository.
///
/// # Parameters
///
/// - `private`: where the private key goes. It must not exist yet.
/// - `public`: where the public key goes.
///
/// # Returns
///
/// The public key, for the output.
///
/// # Errors
///
/// Returns why a key could not be made or written.
pub fn run_keygen(private: &Path, public: &Path) -> Result<String, String> {
    if private.exists() {
        return Err(format!(
            "{} exists: keygen never overwrites a key",
            private.display()
        ));
    }
    let pair = new_key_pair()?;
    fs::write(private, format!("{}\n", pair.private))
        .map_err(|error| format!("{}: {error}", private.display()))?;
    fs::write(public, format!("{}\n", pair.public))
        .map_err(|error| format!("{}: {error}", public.display()))?;
    Ok(pair.public)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn writes_both_keys_and_never_overwrites() {
        let dir = tempfile::tempdir().unwrap();
        let (private, public) = (dir.path().join("key"), dir.path().join("key.pub"));
        let shown = run_keygen(&private, &public).unwrap();
        assert!(shown.starts_with("ed25519:"));
        assert_eq!(fs::read_to_string(&public).unwrap().trim(), shown);
        assert!(run_keygen(&private, &public)
            .unwrap_err()
            .contains("never overwrites"));
    }
}
