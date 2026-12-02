//! Checks a channel's `index.json` against its JSON Schema, then reads it.

use serde_json::Value;

use super::channel_index_contract::{ChannelIndex, CHANNEL_INDEX_SCHEMA};
use crate::schema_check::check_against;

/// Checks a channel index against the index schema, then reads it.
///
/// # Parameters
///
/// - `index`: the `index.json` content as JSON.
///
/// # Returns
///
/// The index as its generated type.
///
/// # Errors
///
/// Returns each rule the index breaks, as `<path>: <why>`.
pub fn validate_channel_index(index: &Value) -> Result<ChannelIndex, Vec<String>> {
    check_against(CHANNEL_INDEX_SCHEMA, index)?;
    serde_json::from_value(index.clone()).map_err(|error| vec![error.to_string()])
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::manifest::validate_manifest;
    use serde_json::json;
    use std::path::Path;

    fn read(path: &Path) -> Value {
        serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
    }

    #[test]
    fn the_talogic_channel_matches_its_plugins() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let index = validate_channel_index(&read(&root.join("channel/index.json"))).unwrap();
        assert_eq!(index.channel.as_str(), "talogic");
        assert!(!index.plugins.is_empty());
        for plugin in &index.plugins {
            let path = root
                .join("apps")
                .join(plugin.id.as_str())
                .join("plugin.json");
            let manifest = validate_manifest(&read(&path)).unwrap();
            let auth = serde_json::to_value(&manifest.auth).unwrap();
            let newest = &plugin.versions[0];
            let listed = serde_json::to_value(newest).unwrap();
            assert_eq!(plugin.name.as_str(), manifest.name.as_str(), "{path:?}");
            assert_eq!(plugin.publisher.as_str(), manifest.publisher.as_str());
            assert_eq!(listed["version"], json!(manifest.version.as_str()));
            assert_eq!(listed["api"], json!(manifest.api.as_str()));
            assert_eq!(
                listed["capabilities"],
                serde_json::to_value(&manifest.capabilities).unwrap()
            );
            assert_eq!(listed["network_hosts"], json!(manifest.network_hosts));
            assert_eq!(
                listed["sockets"],
                serde_json::to_value(&manifest.sockets).unwrap()
            );
            assert_eq!(listed["auth_kind"], auth["kind"]);
            let mut scopes: Vec<Value> = auth
                .get("scopes")
                .and_then(Value::as_array)
                .cloned()
                .unwrap_or_default();
            for optional in auth["optional_scopes"].as_array().into_iter().flatten() {
                scopes.extend(optional["scopes"].as_array().cloned().unwrap_or_default());
            }
            assert_eq!(
                listed["scopes"],
                json!(scopes),
                "every scope it may ask for"
            );
            assert_eq!(
                listed["expose_credential"],
                json!(auth["expose_to_plugin"].as_bool().unwrap_or(false))
            );
        }
    }

    #[test]
    fn refuses_a_package_that_is_not_checked() {
        let index = |package: Value| {
            validate_channel_index(&json!({
                "format": 1,
                "channel": "c",
                "name": "C",
                "plugins": [{
                    "id": "p",
                    "name": "P",
                    "publisher": "x",
                    "description": "d",
                    "versions": [{
                        "version": "1.0.0",
                        "api": "daygic:plugin@0.1.0",
                        "capabilities": [],
                        "network_hosts": [],
                        "sockets": [],
                        "auth_kind": "none",
                        "scopes": [],
                        "expose_credential": false,
                        "package": package
                    }]
                }]
            }))
        };
        assert!(index(Value::Null).is_ok(), "not released yet");
        assert!(
            index(json!({ "url": "https://x/p.daygic-plugin", "sha256": "a".repeat(64) })).is_ok()
        );
        assert!(
            index(json!({ "url": "http://x/p.daygic-plugin", "sha256": "a".repeat(64) })).is_err()
        );
        assert!(index(json!({ "url": "https://x/p.daygic-plugin", "sha256": "abc" })).is_err());
    }
}
