//! Puts a released package into the channel index.

use std::fs;
use std::path::Path;

use daygic_plugin_contract::channel::validate_channel_index;
use serde_json::Value;

use super::version_entry_mapper::version_entry;
use crate::features::packages::verify_package;

/// Checks a package, then makes its version the newest entry of its plugin in the index (an
/// entry of the same version is replaced). The index is checked against its schema before it
/// is written.
///
/// # Parameters
///
/// - `index_path`: the channel's `index.json`.
/// - `package`: the released package file.
/// - `url`: the HTTPS address it is downloaded from.
/// - `public_key`: the publisher's public key (`ed25519:...`).
///
/// # Returns
///
/// The plugin id and version that were set.
///
/// # Errors
///
/// Returns why the package or the new index is not valid, or the index lists no such plugin.
pub fn set_package(
    index_path: &Path,
    package: &Path,
    url: &str,
    public_key: &str,
) -> Result<(String, String), String> {
    let checked = verify_package(package, public_key)?;
    let text = fs::read_to_string(index_path)
        .map_err(|error| format!("{}: {error}", index_path.display()))?;
    let mut index: Value = serde_json::from_str(&text).map_err(|error| error.to_string())?;
    let id = checked.manifest["id"]
        .as_str()
        .unwrap_or_default()
        .to_string();
    let version = checked.manifest["version"]
        .as_str()
        .unwrap_or_default()
        .to_string();
    let plugin = index["plugins"]
        .as_array_mut()
        .and_then(|plugins| {
            plugins
                .iter_mut()
                .find(|plugin| plugin["id"] == id.as_str())
        })
        .ok_or_else(|| format!("the index lists no plugin {id}"))?;
    let versions = plugin["versions"]
        .as_array_mut()
        .ok_or("the plugin has no versions")?;
    versions.retain(|entry| entry["version"] != version.as_str());
    versions.insert(0, version_entry(&checked.manifest, url, &checked.sha256));
    validate_channel_index(&index).map_err(|broken| broken.join("; "))?;
    let written = serde_json::to_string_pretty(&index).map_err(|error| error.to_string())?;
    fs::write(index_path, format!("{written}\n"))
        .map_err(|error| format!("{}: {error}", index_path.display()))?;
    Ok((id, version))
}
