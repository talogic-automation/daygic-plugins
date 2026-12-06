//! Checks a `plugin.json` against its JSON Schema. The generated type alone does not check
//! every rule of the schema (such as `minItems`), so the host and the channel tool use this.

use serde_json::Value;

use super::plugin_manifest_contract::{PluginManifest, MANIFEST_SCHEMA};
use crate::schema_check::check_against;

/// Checks a manifest against the manifest schema, then reads it.
///
/// # Parameters
///
/// - `manifest`: the `plugin.json` content as JSON.
///
/// # Returns
///
/// The manifest as its generated type.
///
/// # Errors
///
/// Returns each rule the manifest breaks, as `<path>: <why>`.
pub fn validate_manifest(manifest: &Value) -> Result<PluginManifest, Vec<String>> {
    check_against(MANIFEST_SCHEMA, manifest)?;
    check_setting_sockets(manifest)?;
    serde_json::from_value(manifest.clone()).map_err(|error| vec![error.to_string()])
}

/// Checks each socket that takes its host from a setting (`{<setting>}:<port>`): the setting
/// must be a string property of `settings_schema`, so the person types the server.
fn check_setting_sockets(manifest: &Value) -> Result<(), Vec<String>> {
    let broken: Vec<String> = manifest["sockets"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .filter_map(|socket| {
            let name = socket.strip_prefix('{')?.split_once("}:")?.0;
            let property = &manifest["settings_schema"]["properties"][name];
            (property["type"] != "string")
                .then(|| format!("/sockets: {socket} names {name}, which is not a string setting"))
        })
        .collect();
    if broken.is_empty() {
        Ok(())
    } else {
        Err(broken)
    }
}

/// Checks that each of the manifest's own capabilities names its owner (daygic ADR 0044).
/// The host accepts a package without owners, made before owners existed, but the channel
/// tool packs no new package without them.
///
/// # Parameters
///
/// - `manifest`: the `plugin.json` content as JSON.
///
/// # Errors
///
/// Returns each own capability without an owner, as `<path>: <why>`.
pub fn check_owners(manifest: &Value) -> Result<(), Vec<String>> {
    let broken: Vec<String> = manifest["own_capabilities"]
        .as_object()
        .into_iter()
        .flatten()
        .filter(|(_, capability)| capability["owner"].as_str().is_none())
        .map(|(name, _)| format!("/own_capabilities/{name}: give its owner, daygic or vicagic"))
        .collect();
    if broken.is_empty() {
        Ok(())
    } else {
        Err(broken)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn with_auth(auth: Value) -> Result<PluginManifest, Vec<String>> {
        validate_manifest(&json!({
            "id": "example",
            "name": "Example",
            "version": "1.0.0",
            "publisher": "someone",
            "api": "daygic:plugin@0.1.0",
            "capabilities": ["tasks.create"],
            "auth": auth,
            "network_hosts": ["api.example.com", "imap.example.com"]
        }))
    }

    #[test]
    fn a_socket_from_a_setting_needs_a_string_setting() {
        let manifest = |settings: Value| {
            json!({
                "id": "example", "name": "Example", "version": "1.0.0", "publisher": "someone",
                "api": "daygic:plugin@0.1.0", "capabilities": ["tasks.create"],
                "auth": { "kind": "none" }, "network_hosts": [],
                "sockets": ["imap.example.com:993", "{server}:993"],
                "settings_schema": { "type": "object", "properties": settings }
            })
        };
        validate_manifest(&manifest(json!({ "server": { "type": "string" } }))).unwrap();
        let missing = validate_manifest(&manifest(json!({}))).unwrap_err();
        assert!(missing[0].contains("not a string setting"), "{missing:?}");
    }

    #[test]
    fn reads_each_sign_in_kind() {
        let custom_oauth = json!({
            "kind": "oauth2-pkce",
            "authorize_url": "https://app.example.com/oauth/authorize",
            "token_url": "https://app.example.com/oauth/token",
            "client_id": "id",
            "scopes": ["tasks:write"],
            "inject": { "hosts": ["api.example.com"], "format": "Bearer {token}" }
        });
        let api_key = json!({
            "kind": "api-key",
            "fields": [{ "id": "api_key", "label": "API key" }],
            "inject": { "hosts": ["api.example.com"], "header": "X-Api-Key", "format": "{api_key}" }
        });
        let basic_for_imap = json!({ "kind": "basic", "expose_to_plugin": true });
        let optional = json!({
            "kind": "oauth2-pkce",
            "preset": "google",
            "scopes": ["read"],
            "optional_scopes": [{ "setting": "addContacts", "scopes": ["write"] }]
        });
        for auth in [
            json!({ "kind": "none" }),
            json!({ "kind": "oauth2-pkce", "preset": "google", "scopes": ["s"] }),
            custom_oauth,
            api_key,
            basic_for_imap,
            optional,
        ] {
            assert!(with_auth(auth.clone()).is_ok(), "{auth}");
        }
    }

    #[test]
    fn refuses_a_sign_in_it_cannot_do() {
        assert!(with_auth(json!({ "kind": "magic-link" })).is_err());
        assert!(
            with_auth(json!({ "kind": "oauth2-pkce" })).is_err(),
            "no scopes"
        );
        assert!(
            with_auth(json!({ "kind": "api-key", "fields": [] })).is_err(),
            "no fields"
        );
        assert!(
            with_auth(json!({
                "kind": "oauth2-pkce",
                "token_url": "http://app.example.com/token",
                "scopes": []
            }))
            .is_err(),
            "a token over plain HTTP"
        );
        assert!(
            with_auth(json!({ "kind": "basic", "inject": { "hosts": [], "format": "{basic}" } }))
                .is_err(),
            "an inject with no host"
        );
        assert!(
            with_auth(json!({
                "kind": "oauth2-pkce",
                "scopes": ["read"],
                "optional_scopes": [{ "setting": "addContacts", "scopes": [] }]
            }))
            .is_err(),
            "an optional scope list with no scope"
        );
    }

    #[test]
    fn a_credential_stays_in_the_host_unless_the_manifest_says_otherwise() {
        let exposed = |auth| {
            serde_json::to_value(with_auth(auth).unwrap().auth).unwrap()["expose_to_plugin"]
                .as_bool()
                .unwrap_or(false)
        };
        assert!(!exposed(json!({ "kind": "basic" })));
        assert!(exposed(
            json!({ "kind": "basic", "expose_to_plugin": true })
        ));
    }

    #[test]
    fn says_where_a_manifest_is_wrong() {
        let broken = validate_manifest(&json!({ "id": "Bad Id" })).unwrap_err();
        assert!(
            broken.iter().any(|why| why.starts_with("/id:")),
            "{broken:?}"
        );
    }

    #[test]
    fn a_new_package_names_the_owner_of_each_own_capability() {
        let mut manifest = json!({
            "own_capabilities": {
                "example.history.read": { "kind": "query", "owner": "daygic", "payload_schema": {} },
                "example.items.read": { "kind": "query", "payload_schema": {} }
            }
        });
        assert_eq!(
            check_owners(&manifest),
            Err(vec![
                "/own_capabilities/example.items.read: give its owner, daygic or vicagic".to_string()
            ])
        );
        manifest["own_capabilities"]["example.items.read"]["owner"] = json!("vicagic");
        assert_eq!(check_owners(&manifest), Ok(()));
        assert_eq!(check_owners(&json!({})), Ok(()));
    }
}
