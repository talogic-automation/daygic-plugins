//! A released package's manifest to its version entry in the channel index.

use serde_json::{json, Value};

/// The index entry of a released version: what the person approves at install, copied from
/// the package's `plugin.json`, and where to download it.
///
/// # Parameters
///
/// - `manifest`: the package's `plugin.json`, already checked.
/// - `url`: the HTTPS address of the package.
/// - `sha256`: the package's SHA-256, lowercase hex.
///
/// # Returns
///
/// The version entry.
pub fn version_entry(manifest: &Value, url: &str, sha256: &str) -> Value {
    let auth = &manifest["auth"];
    let mut scopes: Vec<Value> = auth["scopes"].as_array().cloned().unwrap_or_default();
    for optional in auth["optional_scopes"].as_array().into_iter().flatten() {
        scopes.extend(optional["scopes"].as_array().cloned().unwrap_or_default());
    }
    json!({
        "version": manifest["version"],
        "api": manifest["api"],
        "capabilities": manifest["capabilities"],
        "network_hosts": manifest["network_hosts"],
        "sockets": manifest.get("sockets").cloned().unwrap_or_else(|| json!([])),
        "auth_kind": auth["kind"],
        "scopes": scopes,
        "expose_credential": auth["expose_to_plugin"].as_bool().unwrap_or(false),
        "package": { "url": url, "sha256": sha256 },
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn copies_what_the_person_approves_and_every_scope() {
        let manifest = json!({
            "version": "0.1.0", "api": "daygic:plugin@0.1.0", "capabilities": ["contacts.lookup"],
            "network_hosts": ["people.googleapis.com"],
            "auth": { "kind": "oauth2-pkce", "scopes": ["read"],
                      "optional_scopes": [{ "setting": "addContacts", "scopes": ["write"] }] }
        });
        let entry = version_entry(&manifest, "https://x/p.daygic-plugin", &"a".repeat(64));
        assert_eq!(entry["scopes"], json!(["read", "write"]));
        assert_eq!(entry["sockets"], json!([]));
        assert_eq!(entry["expose_credential"], json!(false));
        assert_eq!(entry["package"]["url"], json!("https://x/p.daygic-plugin"));
    }
}
