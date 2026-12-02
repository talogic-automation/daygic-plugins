//! Checks a plugin package as daygic does before it installs it.

use std::path::Path;

use daygic_plugin_contract::manifest::validate_manifest;
use serde_json::Value;

use super::package_digest_algorithm::{is_component, package_message};
use crate::integrations::archive::read_entries;
use crate::integrations::signing::{sha256_hex, verify};

/// A package whose signature and manifest were checked.
#[derive(Debug, Clone, PartialEq)]
pub struct VerifiedPackage {
    /// Its `plugin.json`.
    pub manifest: Value,
    /// The SHA-256 of the package file, lowercase hex.
    pub sha256: String,
}

/// Checks a package: its three files, the signature against `public_key`, the manifest against
/// its schema, and that `plugin.wasm` is a component.
///
/// # Parameters
///
/// - `path`: the package file.
/// - `public_key`: the publisher's public key (`ed25519:...`).
///
/// # Returns
///
/// The manifest and the package's SHA-256.
///
/// # Errors
///
/// Returns the first check that fails.
pub fn verify_package(path: &Path, public_key: &str) -> Result<VerifiedPackage, String> {
    let entries = read_entries(path)?;
    let file = |name: &str| {
        entries
            .get(name)
            .ok_or_else(|| format!("{} has no {name}", path.display()))
    };
    let (manifest_bytes, wasm, signature) = (
        file("plugin.json")?,
        file("plugin.wasm")?,
        file("signature")?,
    );
    let signature = std::str::from_utf8(signature).map_err(|_| "the signature is not text")?;
    verify(
        public_key,
        &package_message(manifest_bytes, wasm),
        signature,
    )?;
    if !is_component(wasm) {
        return Err("plugin.wasm is not a WebAssembly component".into());
    }
    let manifest: Value =
        serde_json::from_slice(manifest_bytes).map_err(|error| format!("plugin.json: {error}"))?;
    validate_manifest(&manifest).map_err(|broken| broken.join("; "))?;
    let bytes = std::fs::read(path).map_err(|error| error.to_string())?;
    Ok(VerifiedPackage {
        manifest,
        sha256: sha256_hex(&bytes),
    })
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::features::packages::pack_plugin_use_case::pack_plugin;
    use crate::integrations::archive::write_entries;
    use crate::integrations::signing::{new_key_pair, signing_key_from};
    use serde_json::json;
    use std::fs;
    use std::path::PathBuf;

    /// A plugin folder with a valid manifest, and a fake component next to it.
    pub(crate) fn plugin_folder(dir: &Path) -> (PathBuf, PathBuf) {
        let plugin = dir.join("demo");
        fs::create_dir_all(&plugin).unwrap();
        fs::write(
            plugin.join("plugin.json"),
            json!({
                "id": "demo", "name": "Demo", "version": "0.0.0", "publisher": "talogic",
                "api": "daygic:plugin@0.1.0", "capabilities": ["tasks.create"],
                "auth": { "kind": "none" }, "network_hosts": []
            })
            .to_string(),
        )
        .unwrap();
        let wasm = dir.join("demo.wasm");
        fs::write(&wasm, [0x00, 0x61, 0x73, 0x6d, 0x0d, 0x00, 0x01, 0x00, 42]).unwrap();
        (plugin, wasm)
    }

    /// A signed package of the demo plugin at `version`, for the index tests.
    pub(crate) fn pack_plugin_for_tests(
        dir: &Path,
        version: &str,
        key: &ed25519_dalek::SigningKey,
    ) -> PathBuf {
        let (plugin, wasm) = plugin_folder(dir);
        pack_plugin(&plugin, Some(version), &wasm, &dir.join("out"), key)
            .unwrap()
            .path
    }

    #[test]
    fn a_package_round_trips_with_the_release_version() {
        let dir = tempfile::tempdir().unwrap();
        let (plugin, wasm) = plugin_folder(dir.path());
        let pair = new_key_pair().unwrap();
        let key = signing_key_from(&pair.private).unwrap();
        let out = dir.path().join("out");
        let packed = pack_plugin(&plugin, Some("0.1.0"), &wasm, &out, &key).unwrap();
        assert!(packed.path.ends_with("demo-0.1.0.daygic-plugin"));
        let checked = verify_package(&packed.path, &pair.public).unwrap();
        assert_eq!(checked.manifest["version"], json!("0.1.0"));
        assert_eq!(checked.sha256, packed.sha256);
        let other = new_key_pair().unwrap();
        assert_eq!(
            verify_package(&packed.path, &other.public).unwrap_err(),
            "the signature does not match"
        );
    }

    #[test]
    fn refuses_a_core_module_and_a_changed_file() {
        let dir = tempfile::tempdir().unwrap();
        let (plugin, wasm) = plugin_folder(dir.path());
        let pair = new_key_pair().unwrap();
        let key = signing_key_from(&pair.private).unwrap();
        fs::write(&wasm, [0x00, 0x61, 0x73, 0x6d, 0x01, 0x00, 0x00, 0x00]).unwrap();
        assert!(pack_plugin(&plugin, None, &wasm, dir.path(), &key)
            .unwrap_err()
            .contains("not a WebAssembly component"));

        let (plugin, wasm) = plugin_folder(dir.path());
        let packed = pack_plugin(&plugin, None, &wasm, dir.path(), &key).unwrap();
        let mut entries = read_entries(&packed.path).unwrap();
        entries.insert(
            "plugin.wasm".into(),
            vec![0x00, 0x61, 0x73, 0x6d, 0x0d, 0x00, 0x01, 0x00, 7],
        );
        let tampered: Vec<(&str, &[u8])> = entries
            .iter()
            .map(|(name, bytes)| (name.as_str(), bytes.as_slice()))
            .collect();
        write_entries(&packed.path, &tampered).unwrap();
        assert_eq!(
            verify_package(&packed.path, &pair.public).unwrap_err(),
            "the signature does not match"
        );
    }
}
