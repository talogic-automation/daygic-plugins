//! The host's calls into the plugin.

use daygic_plugin_sdk::http::WasiHttp;
use daygic_plugin_sdk::world::{host, ActionError, ActionPreview, ActionRequest, Executed, Guest};
use serde::Deserialize;

use super::contact_body_mapper::contact_key;
use super::contact_payload_validator::{read_contact, read_lookup};
use super::contact_preview_mapper::preview;
use super::create_contact_use_case::create_contact;
use super::lookup_contacts_use_case::lookup_contacts;
use super::undo_contact_use_case::undo_contact;

/// The lookup query.
const LOOKUP: &str = "contacts.lookup";

/// The prefix of the store keys that map an idempotency key to a contact.
const CONTACT_KEY_PREFIX: &str = "contact:";

/// The plugin settings, as `plugin.json` declares them.
#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Settings {
    #[serde(default)]
    add_contacts: bool,
}

fn can_add() -> bool {
    serde_json::from_str::<Settings>(&host::settings_json())
        .map(|settings| settings.add_contacts)
        .unwrap_or(false)
}

fn describe(error: ActionError) -> String {
    match error {
        ActionError::Offline => "Google Contacts cannot be reached".into(),
        ActionError::Retryable(why) | ActionError::Permanent(why) => why,
    }
}

/// The Google Contacts plugin.
pub struct GoogleContactsPlugin;

impl Guest for GoogleContactsPlugin {
    fn connect() -> Result<(), String> {
        Ok(())
    }

    fn disconnect() -> Result<(), String> {
        Ok(())
    }

    fn validate(action: ActionRequest) -> Result<(), String> {
        read_contact(&action, can_add()).map(|_| ())
    }

    fn preview(action: ActionRequest) -> Result<ActionPreview, String> {
        read_contact(&action, true).map(|contact| preview(&contact))
    }

    fn execute(action: ActionRequest, idempotency_key: String) -> Result<Executed, ActionError> {
        let contact = read_contact(&action, can_add()).map_err(ActionError::Permanent)?;
        let store_key = format!("{CONTACT_KEY_PREFIX}{}", contact_key(&idempotency_key));
        let known = host::kv_get(&store_key);
        let made = create_contact(&WasiHttp, &contact, &idempotency_key, known.as_deref())?;
        host::kv_set(&store_key, &made.external_id);
        Ok(made)
    }

    fn undo(action: ActionRequest, external_id: String) -> Result<(), String> {
        if action.capability != "contacts.create" {
            return Err("only an added contact can be undone".into());
        }
        undo_contact(&WasiHttp, &external_id).map_err(describe)
    }

    fn query(capability: String, input_json: String) -> Result<String, ActionError> {
        if capability != LOOKUP {
            return Err(ActionError::Permanent(format!(
                "Google Contacts cannot answer {capability}"
            )));
        }
        let lookup = read_lookup(&input_json).map_err(ActionError::Permanent)?;
        lookup_contacts(&WasiHttp, &lookup)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use daygic_plugin_contract::manifest::{validate_manifest, PluginManifest};
    use serde_json::json;

    #[test]
    fn the_manifest_reads_by_default_and_adds_only_when_turned_on() {
        let manifest_json = serde_json::from_str(include_str!("../../../plugin.json")).unwrap();
        let manifest: PluginManifest = validate_manifest(&manifest_json).unwrap();
        assert_eq!(manifest.version.as_str(), env!("CARGO_PKG_VERSION"));
        let capabilities: Vec<&str> = manifest.capabilities.iter().map(|c| c.as_str()).collect();
        assert_eq!(capabilities, [LOOKUP, "contacts.create"]);
        assert_eq!(manifest.network_hosts, ["people.googleapis.com"]);
        let auth = serde_json::to_value(&manifest.auth).unwrap();
        assert_eq!(
            auth["scopes"],
            json!(["https://www.googleapis.com/auth/contacts.readonly"])
        );
        assert_eq!(
            auth["optional_scopes"],
            json!([{ "setting": "addContacts", "scopes": ["https://www.googleapis.com/auth/contacts"] }])
        );
        assert!(
            !auth["expose_to_plugin"].as_bool().unwrap_or(false),
            "no token in the plugin: {auth}"
        );
    }
}
