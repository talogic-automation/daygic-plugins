//! The host's calls into the plugin.

use daygic_plugin_sdk::http::WasiHttp;
use daygic_plugin_sdk::world::{host, ActionError, ActionPreview, ActionRequest, Executed, Guest};

use super::create_draft_use_case::create_draft;
use super::draft_message_mapper::draft_key;
use super::draft_payload_validator::read_draft;
use super::draft_preview_mapper::preview;
use super::undo_draft_use_case::undo_draft;

/// The prefix of the store keys that map an idempotency key to a draft id.
const DRAFT_KEY_PREFIX: &str = "draft:";

fn describe(error: ActionError) -> String {
    match error {
        ActionError::Offline => "Gmail cannot be reached".into(),
        ActionError::Retryable(why) | ActionError::Permanent(why) => why,
    }
}

/// The Gmail drafts plugin.
pub struct GmailDraftsPlugin;

impl Guest for GmailDraftsPlugin {
    fn connect() -> Result<(), String> {
        Ok(())
    }

    fn disconnect() -> Result<(), String> {
        Ok(())
    }

    fn validate(action: ActionRequest) -> Result<(), String> {
        read_draft(&action).map(|_| ())
    }

    fn preview(action: ActionRequest) -> Result<ActionPreview, String> {
        if action.capability != "email.draft.create" {
            return Err(format!("Gmail drafts cannot do {}", action.capability));
        }
        let draft = serde_json::from_str(&action.payload_json)
            .map_err(|error| format!("the email.draft.create payload is not valid: {error}"))?;
        Ok(preview(&draft))
    }

    fn execute(action: ActionRequest, idempotency_key: String) -> Result<Executed, ActionError> {
        let draft = read_draft(&action).map_err(ActionError::Permanent)?;
        let store_key = format!("{DRAFT_KEY_PREFIX}{}", draft_key(&idempotency_key));
        let known = host::kv_get(&store_key);
        let made = create_draft(&WasiHttp, &draft, &idempotency_key, known.as_deref())?;
        host::kv_set(&store_key, &made.external_id);
        Ok(made)
    }

    fn undo(action: ActionRequest, external_id: String) -> Result<(), String> {
        if action.capability != "email.draft.create" {
            return Err("only a draft can be undone".into());
        }
        undo_draft(&WasiHttp, &external_id).map_err(describe)
    }

    fn query(capability: String, _input_json: String) -> Result<String, ActionError> {
        Err(ActionError::Permanent(format!(
            "Gmail drafts cannot answer {capability}"
        )))
    }
}

#[cfg(test)]
mod tests {
    use daygic_plugin_contract::manifest::{validate_manifest, PluginManifest};

    #[test]
    fn the_manifest_asks_for_compose_only() {
        let json = serde_json::from_str(include_str!("../../../plugin.json")).unwrap();
        let manifest: PluginManifest = validate_manifest(&json).unwrap();
        assert_eq!(manifest.version.as_str(), env!("CARGO_PKG_VERSION"));
        let capabilities: Vec<&str> = manifest.capabilities.iter().map(|c| c.as_str()).collect();
        assert_eq!(capabilities, ["email.draft.create"]);
        assert_eq!(manifest.network_hosts, ["gmail.googleapis.com"]);
        assert_eq!(manifest.writes_to_others, ["email.draft.create"]);
        let auth = serde_json::to_value(&manifest.auth).unwrap();
        assert_eq!(
            auth["scopes"],
            serde_json::json!(["https://www.googleapis.com/auth/gmail.compose"])
        );
        assert!(
            !auth["expose_to_plugin"].as_bool().unwrap_or(false),
            "no token in the plugin: {auth}"
        );
    }
}
