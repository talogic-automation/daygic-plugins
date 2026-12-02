//! Signs the channel index.

use std::fs;
use std::path::{Path, PathBuf};

use daygic_plugin_contract::channel::validate_channel_index;
use ed25519_dalek::SigningKey;

use crate::integrations::signing::sign;

/// Checks the index against its schema, then writes `index.json.sig` next to it: the base64
/// Ed25519 signature over the exact bytes of the file.
///
/// # Parameters
///
/// - `index_path`: the channel's `index.json`.
/// - `key`: the channel's signing key.
///
/// # Returns
///
/// The signature file.
///
/// # Errors
///
/// Returns why the index is not valid or a file could not be read or written.
pub fn sign_index(index_path: &Path, key: &SigningKey) -> Result<PathBuf, String> {
    let bytes =
        fs::read(index_path).map_err(|error| format!("{}: {error}", index_path.display()))?;
    let index = serde_json::from_slice(&bytes).map_err(|error| error.to_string())?;
    validate_channel_index(&index).map_err(|broken| broken.join("; "))?;
    let path = PathBuf::from(format!("{}.sig", index_path.display()));
    fs::write(&path, format!("{}\n", sign(key, &bytes)))
        .map_err(|error| format!("{}: {error}", path.display()))?;
    Ok(path)
}
