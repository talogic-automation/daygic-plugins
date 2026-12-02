//! Checks a channel index as daygic does: its signature, then its schema.

use std::fs;
use std::path::Path;

use daygic_plugin_contract::channel::validate_channel_index;

use crate::integrations::signing::verify;

/// Checks `index.json` against `index.json.sig` and the channel's public key, then against the
/// index schema.
///
/// # Parameters
///
/// - `index_path`: the channel's `index.json`.
/// - `public_key`: the channel's public key (`ed25519:...`).
///
/// # Returns
///
/// How many plugins the index lists.
///
/// # Errors
///
/// Returns the first check that fails.
pub fn verify_index(index_path: &Path, public_key: &str) -> Result<usize, String> {
    let bytes =
        fs::read(index_path).map_err(|error| format!("{}: {error}", index_path.display()))?;
    let signature_path = format!("{}.sig", index_path.display());
    let signature = fs::read_to_string(&signature_path)
        .map_err(|error| format!("{signature_path}: {error}"))?;
    verify(public_key, &bytes, &signature)?;
    let index = serde_json::from_slice(&bytes).map_err(|error| error.to_string())?;
    let checked = validate_channel_index(&index).map_err(|broken| broken.join("; "))?;
    Ok(checked.plugins.len())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::features::index::set_package_use_case::set_package;
    use crate::features::index::sign_index_use_case::sign_index;
    use crate::features::packages::pack_plugin_for_tests;
    use crate::integrations::signing::{new_key_pair, signing_key_from};
    use serde_json::{json, Value};

    fn index_with_demo(dir: &Path) -> std::path::PathBuf {
        let path = dir.join("index.json");
        let index = json!({
            "format": 1, "channel": "talogic", "name": "talogic",
            "plugins": [{
                "id": "demo", "name": "Demo", "publisher": "talogic", "description": "d",
                "versions": [{
                    "version": "0.0.0", "api": "daygic:plugin@0.1.0", "capabilities": ["tasks.create"],
                    "network_hosts": [], "sockets": [], "auth_kind": "none", "scopes": [],
                    "expose_credential": false, "package": null
                }]
            }]
        });
        fs::write(&path, index.to_string()).unwrap();
        path
    }

    #[test]
    fn a_released_package_goes_into_the_signed_index() {
        let dir = tempfile::tempdir().unwrap();
        let pair = new_key_pair().unwrap();
        let key = signing_key_from(&pair.private).unwrap();
        let package = pack_plugin_for_tests(dir.path(), "0.1.0", &key);
        let index = index_with_demo(dir.path());
        let url = "https://github.com/talogic-automation/daygic-plugins/releases/download/demo@0.1.0/demo-0.1.0.daygic-plugin";
        assert_eq!(
            set_package(&index, &package, url, &pair.public).unwrap(),
            ("demo".to_string(), "0.1.0".to_string())
        );
        let written: Value = serde_json::from_str(&fs::read_to_string(&index).unwrap()).unwrap();
        let versions = written["plugins"][0]["versions"].as_array().unwrap();
        assert_eq!(versions[0]["version"], json!("0.1.0"), "newest first");
        assert_eq!(versions[0]["package"]["url"], json!(url));
        assert_eq!(versions[1]["version"], json!("0.0.0"));

        sign_index(&index, &key).unwrap();
        assert_eq!(verify_index(&index, &pair.public), Ok(1));
        fs::write(
            &index,
            fs::read_to_string(&index).unwrap().replace("Demo", "Fake"),
        )
        .unwrap();
        assert_eq!(
            verify_index(&index, &pair.public).unwrap_err(),
            "the signature does not match"
        );
    }
}
