//! Command `pack`: packs a plugin app for its GitHub Release.

use std::fs;
use std::path::{Path, PathBuf};

use super::pack_plugin_use_case::{pack_plugin, PackedPlugin};
use crate::integrations::signing::signing_key_from;

/// Where cargo puts the release components (smith builds into `dist/cargo`).
const COMPONENTS: &str = "dist/cargo/wasm32-wasip2/release";

/// The component cargo builds for a plugin crate: its package name with `_` for `-`.
fn component_of(plugin_dir: &Path) -> Result<PathBuf, String> {
    let manifest = plugin_dir.join("Cargo.toml");
    let text = fs::read_to_string(&manifest)
        .map_err(|error| format!("{}: {error}", manifest.display()))?;
    let name = text
        .lines()
        .find_map(|line| line.trim().strip_prefix("name = \""))
        .and_then(|rest| rest.strip_suffix('"'))
        .ok_or_else(|| format!("{} has no package name", manifest.display()))?;
    Ok(Path::new(COMPONENTS).join(format!("{}.wasm", name.replace('-', "_"))))
}

/// Packs a plugin with the key in `CHANNEL_SIGNING_KEY` and the version in `SMITH_VERSION` (the
/// release version smith gives the assets build), else `plugin.json`'s own.
///
/// # Parameters
///
/// - `plugin_dir`: the plugin folder, with `plugin.json` and `Cargo.toml`.
/// - `wasm`: the component, else the one cargo built for the crate.
/// - `out_dir`: where the package goes.
///
/// # Returns
///
/// The package and its SHA-256.
///
/// # Errors
///
/// Returns why the key is missing or not valid, or why the package could not be made.
pub fn run_pack(
    plugin_dir: &Path,
    wasm: Option<&Path>,
    out_dir: &Path,
) -> Result<PackedPlugin, String> {
    let private = std::env::var("CHANNEL_SIGNING_KEY")
        .map_err(|_| "CHANNEL_SIGNING_KEY is not set".to_string())?;
    let key = signing_key_from(&private)?;
    let version = std::env::var("SMITH_VERSION")
        .ok()
        .filter(|version| !version.trim().is_empty());
    let wasm = match wasm {
        Some(path) => path.to_path_buf(),
        None => component_of(plugin_dir)?,
    };
    pack_plugin(plugin_dir, version.as_deref(), &wasm, out_dir, &key)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_the_component_of_a_crate() {
        let dir = tempfile::tempdir().unwrap();
        fs::write(
            dir.path().join("Cargo.toml"),
            "[package]\nname = \"daygic-google-tasks\"\nversion = \"0.0.0\"\n",
        )
        .unwrap();
        assert_eq!(
            component_of(dir.path()).unwrap(),
            Path::new(COMPONENTS).join("daygic_google_tasks.wasm")
        );
    }
}
