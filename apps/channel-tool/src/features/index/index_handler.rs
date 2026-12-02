//! Commands `set-package`, `sign-index` and `verify`.

use std::fs;
use std::path::Path;

use super::set_package_use_case::set_package;
use super::sign_index_use_case::sign_index;
use super::verify_index_use_case::verify_index;
use crate::features::packages::verify_package;
use crate::integrations::signing::signing_key_from;

fn public_key(path: &Path) -> Result<String, String> {
    fs::read_to_string(path)
        .map(|key| key.trim().to_string())
        .map_err(|error| format!("{}: {error}", path.display()))
}

/// Puts a released package into the index.
///
/// # Parameters
///
/// - `index`: the channel's `index.json`.
/// - `package`: the package file.
/// - `url`: where it is downloaded from.
/// - `public_key_path`: the publisher's public key file.
///
/// # Returns
///
/// A line for the output.
///
/// # Errors
///
/// Returns why the package or the index is not valid.
pub fn run_set_package(
    index: &Path,
    package: &Path,
    url: &str,
    public_key_path: &Path,
) -> Result<String, String> {
    let (id, version) = set_package(index, package, url, &public_key(public_key_path)?)?;
    Ok(format!("{id} {version} is in {}", index.display()))
}

/// Signs the index with the key in `CHANNEL_SIGNING_KEY`.
///
/// # Parameters
///
/// - `index`: the channel's `index.json`.
///
/// # Returns
///
/// A line for the output.
///
/// # Errors
///
/// Returns why the key is missing or not valid, or the index could not be signed.
pub fn run_sign_index(index: &Path) -> Result<String, String> {
    let private = std::env::var("CHANNEL_SIGNING_KEY")
        .map_err(|_| "CHANNEL_SIGNING_KEY is not set".to_string())?;
    let signature = sign_index(index, &signing_key_from(&private)?)?;
    Ok(format!("signed: {}", signature.display()))
}

/// Checks the signed index and, when given, packages.
///
/// # Parameters
///
/// - `index`: the channel's `index.json`, next to its `.sig`.
/// - `public_key_path`: the channel's public key file.
/// - `packages`: package files to check too.
///
/// # Returns
///
/// A line for the output.
///
/// # Errors
///
/// Returns the first check that fails.
pub fn run_verify(
    index: &Path,
    public_key_path: &Path,
    packages: &[&Path],
) -> Result<String, String> {
    let key = public_key(public_key_path)?;
    let plugins = verify_index(index, &key)?;
    for package in packages {
        verify_package(package, &key).map_err(|why| format!("{}: {why}", package.display()))?;
    }
    Ok(format!(
        "the index ({plugins} plugins) and {} packages are valid",
        packages.len()
    ))
}
