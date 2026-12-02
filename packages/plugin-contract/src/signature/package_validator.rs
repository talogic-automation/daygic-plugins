//! Checks a plugin package (`<id>-<version>.daygic-plugin`) as daygic does before it installs.

use std::collections::BTreeMap;
use std::io::{Cursor, Read};

use serde_json::Value;
use zip::ZipArchive;

use super::ed25519_signature_validator::verify_signature;
use super::package_message_algorithm::{is_component, package_message, sha256_hex};
use crate::manifest::validate_manifest;

/// A package whose signature, component and manifest were checked.
#[derive(Debug, Clone, PartialEq)]
pub struct VerifiedPackage {
    /// Its `plugin.json`.
    pub manifest: Value,
    /// Its `plugin.wasm`.
    pub wasm: Vec<u8>,
    /// The SHA-256 of the whole package, lowercase hex.
    pub sha256: String,
}

fn entries_of(package: &[u8]) -> Result<BTreeMap<String, Vec<u8>>, String> {
    let mut zip = ZipArchive::new(Cursor::new(package))
        .map_err(|error| format!("the package is not a zip: {error}"))?;
    let mut entries = BTreeMap::new();
    for index in 0..zip.len() {
        let mut entry = zip.by_index(index).map_err(|error| error.to_string())?;
        let name = entry.name().map_err(|error| error.to_string())?.to_string();
        let mut bytes = Vec::new();
        entry
            .read_to_end(&mut bytes)
            .map_err(|error| error.to_string())?;
        entries.insert(name, bytes);
    }
    Ok(entries)
}

/// Checks a package: its `plugin.json`, `plugin.wasm` and `signature`, the signature against
/// the publisher's key, that `plugin.wasm` is a component, and the manifest against its schema.
///
/// # Parameters
///
/// - `package`: the package file's bytes.
/// - `public_key`: the publisher's public key (`ed25519:...`).
///
/// # Returns
///
/// The manifest, the component and the package's SHA-256.
///
/// # Errors
///
/// Returns the first check that fails.
pub fn verify_package(package: &[u8], public_key: &str) -> Result<VerifiedPackage, String> {
    let mut entries = entries_of(package)?;
    let mut take = |name: &str| {
        entries
            .remove(name)
            .ok_or_else(|| format!("the package has no {name}"))
    };
    let (manifest_bytes, wasm, signature) = (
        take("plugin.json")?,
        take("plugin.wasm")?,
        take("signature")?,
    );
    let signature = String::from_utf8(signature).map_err(|_| "the signature is not text")?;
    verify_signature(
        public_key,
        &package_message(&manifest_bytes, &wasm),
        &signature,
    )?;
    if !is_component(&wasm) {
        return Err("plugin.wasm is not a WebAssembly component".into());
    }
    let manifest: Value =
        serde_json::from_slice(&manifest_bytes).map_err(|error| format!("plugin.json: {error}"))?;
    validate_manifest(&manifest).map_err(|broken| broken.join("; "))?;
    Ok(VerifiedPackage {
        manifest,
        wasm,
        sha256: sha256_hex(package),
    })
}
