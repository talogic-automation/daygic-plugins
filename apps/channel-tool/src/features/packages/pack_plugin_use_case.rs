//! Makes a signed plugin package from a plugin folder and its component.

use std::fs;
use std::path::{Path, PathBuf};

use daygic_plugin_contract::manifest::{check_owners, validate_manifest};
use daygic_plugin_contract::signature::{is_component, package_message, sha256_hex};
use ed25519_dalek::SigningKey;
use serde_json::Value;

use crate::integrations::archive::write_entries;
use crate::integrations::signing::sign;

/// A package that was written.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PackedPlugin {
    /// The package file.
    pub path: PathBuf,
    /// Its SHA-256, lowercase hex.
    pub sha256: String,
}

/// Packs `plugin.json` (with `version` set, when given) and the component into
/// `<id>-<version>.daygic-plugin`, with a signature over both.
///
/// # Parameters
///
/// - `plugin_dir`: the plugin folder, with `plugin.json`.
/// - `version`: the release version, written into `plugin.json`; `None` keeps its own.
/// - `wasm`: the component.
/// - `out_dir`: where the package goes (made when missing).
/// - `key`: the publisher's signing key.
///
/// # Returns
///
/// The package and its SHA-256.
///
/// # Errors
///
/// Returns why the manifest is not valid, the file is not a component, or a file could not be
/// read or written.
pub fn pack_plugin(
    plugin_dir: &Path,
    version: Option<&str>,
    wasm: &Path,
    out_dir: &Path,
    key: &SigningKey,
) -> Result<PackedPlugin, String> {
    let manifest_path = plugin_dir.join("plugin.json");
    let text = fs::read_to_string(&manifest_path)
        .map_err(|error| format!("{}: {error}", manifest_path.display()))?;
    let mut manifest: Value = serde_json::from_str(&text)
        .map_err(|error| format!("{}: {error}", manifest_path.display()))?;
    if let Some(version) = version {
        manifest["version"] = Value::String(version.to_string());
    }
    let checked = validate_manifest(&manifest).map_err(|broken| broken.join("; "))?;
    check_owners(&manifest).map_err(|broken| broken.join("; "))?;
    let wasm_bytes = fs::read(wasm).map_err(|error| format!("{}: {error}", wasm.display()))?;
    if !is_component(&wasm_bytes) {
        return Err(format!("{} is not a WebAssembly component", wasm.display()));
    }
    let manifest_bytes = serde_json::to_vec_pretty(&manifest).map_err(|error| error.to_string())?;
    let signature = sign(key, &package_message(&manifest_bytes, &wasm_bytes));
    fs::create_dir_all(out_dir).map_err(|error| format!("{}: {error}", out_dir.display()))?;
    let path = out_dir.join(format!(
        "{}-{}.daygic-plugin",
        checked.id.as_str(),
        checked.version.as_str()
    ));
    write_entries(
        &path,
        &[
            ("plugin.json", &manifest_bytes),
            ("plugin.wasm", &wasm_bytes),
            ("signature", signature.as_bytes()),
        ],
    )?;
    let bytes = fs::read(&path).map_err(|error| error.to_string())?;
    Ok(PackedPlugin {
        sha256: sha256_hex(&bytes),
        path,
    })
}
