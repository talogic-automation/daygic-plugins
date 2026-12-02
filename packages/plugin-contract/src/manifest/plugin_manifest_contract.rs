//! The `plugin.json` of a plugin package, generated from `schemas/plugin-manifest.schema.json`.

typify::import_types!(schema = "schemas/plugin-manifest.schema.json");

/// The JSON Schema of `plugin.json`.
pub const MANIFEST_SCHEMA: &str = include_str!("../../schemas/plugin-manifest.schema.json");

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn reads_a_manifest_and_refuses_a_bad_id() {
        let good = json!({
            "id": "google-tasks",
            "name": "Google Tasks",
            "version": "1.0.0",
            "publisher": "talogic",
            "api": "daygic:plugin@0.1.0",
            "capabilities": ["tasks.create"],
            "auth": { "kind": "oauth2-pkce", "preset": "google", "scopes": ["s"] },
            "network_hosts": ["tasks.googleapis.com"]
        });
        let manifest: PluginManifest = serde_json::from_value(good.clone()).unwrap();
        assert_eq!(manifest.id.as_str(), "google-tasks");
        assert!(manifest.sockets.is_empty());

        let mut bad = good;
        bad["id"] = json!("Google Tasks");
        assert!(serde_json::from_value::<PluginManifest>(bad).is_err());
    }
}
