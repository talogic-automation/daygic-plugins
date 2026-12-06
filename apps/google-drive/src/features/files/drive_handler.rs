//! The host's calls into the plugin.

use daygic_plugin_sdk::http::WasiHttp;
use daygic_plugin_sdk::world::{host, ActionError, ActionPreview, ActionRequest, Executed, Guest};
use serde::de::DeserializeOwned;
use serde::Deserialize;

use super::file_payload_validator::read_action;
use super::preview_file_action_use_case::preview_file_action;
use super::run_file_action_use_case::run_file_action;
use super::undo_file_action_use_case::undo_file_action;
use crate::features::reads::{read_file, read_history, search_files, HistoryQuery};

/// The query of "Read my history" pages, this plugin's own capability.
const HISTORY_READ: &str = "google-drive.history.read";

/// The plugin settings, as `plugin.json` declares them.
#[derive(Debug, Default, Deserialize)]
struct Settings {
    folder: Option<String>,
}

fn folder_setting() -> Option<String> {
    serde_json::from_str::<Settings>(&host::settings_json())
        .ok()
        .and_then(|settings| settings.folder)
}

fn query_of<T: DeserializeOwned>(capability: &str, input_json: &str) -> Result<T, ActionError> {
    serde_json::from_str(input_json).map_err(|error| {
        ActionError::Permanent(format!("the {capability} payload is not valid: {error}"))
    })
}

fn describe(error: ActionError) -> String {
    match error {
        ActionError::Offline => "Google Drive cannot be reached".into(),
        ActionError::Retryable(why) | ActionError::Permanent(why) => why,
    }
}

/// The Google Drive plugin.
pub struct GoogleDrivePlugin;

impl Guest for GoogleDrivePlugin {
    fn connect() -> Result<(), String> {
        Ok(())
    }

    fn disconnect() -> Result<(), String> {
        Ok(())
    }

    fn validate(action: ActionRequest) -> Result<(), String> {
        read_action(&action).map(|_| ())
    }

    fn preview(action: ActionRequest) -> Result<ActionPreview, String> {
        let read = read_action(&action)?;
        Ok(preview_file_action(
            &WasiHttp,
            &read,
            folder_setting().as_deref(),
        ))
    }

    fn execute(action: ActionRequest, idempotency_key: String) -> Result<Executed, ActionError> {
        let read = read_action(&action).map_err(ActionError::Permanent)?;
        run_file_action(
            &WasiHttp,
            &read,
            folder_setting().as_deref(),
            &idempotency_key,
        )
    }

    fn undo(action: ActionRequest, external_id: String) -> Result<(), String> {
        let read = read_action(&action)?;
        undo_file_action(&WasiHttp, &read, &external_id).map_err(describe)
    }

    fn query(capability: String, input_json: String) -> Result<String, ActionError> {
        match capability.as_str() {
            "drive.search" => search_files(&WasiHttp, &query_of(&capability, &input_json)?),
            "drive.read" => read_file(&WasiHttp, &query_of(&capability, &input_json)?),
            HISTORY_READ => {
                let query: HistoryQuery = query_of(&capability, &input_json)?;
                read_history(&WasiHttp, &query)
            }
            other => Err(ActionError::Permanent(format!(
                "Google Drive cannot answer {other}"
            ))),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use daygic_plugin_contract::manifest::{check_owners, validate_manifest, PluginManifest};
    use serde_json::json;

    #[test]
    fn the_manifest_lists_each_capability_and_never_a_delete() {
        let manifest_json = serde_json::from_str(include_str!("../../../plugin.json")).unwrap();
        let manifest: PluginManifest = validate_manifest(&manifest_json).unwrap();
        check_owners(&manifest_json).unwrap();
        assert_eq!(manifest.version.as_str(), env!("CARGO_PKG_VERSION"));
        let capabilities: Vec<&str> = manifest.capabilities.iter().map(|c| c.as_str()).collect();
        assert_eq!(
            capabilities,
            [
                "drive.search",
                "drive.read",
                "drive.file.create",
                "drive.file.update",
                "drive.file.move",
                "drive.file.share",
                "drive.file.trash",
                HISTORY_READ
            ]
        );
        assert!(manifest.own_capabilities.contains_key(HISTORY_READ));
        assert_eq!(manifest.writes_to_others, ["drive.file.share"]);
        assert_eq!(manifest.network_hosts, ["www.googleapis.com"]);
        let auth = serde_json::to_value(&manifest.auth).unwrap();
        assert_eq!(
            auth["scopes"],
            json!(["https://www.googleapis.com/auth/drive"])
        );
        assert!(
            !auth["expose_to_plugin"].as_bool().unwrap_or(false),
            "no token in the plugin: {auth}"
        );
    }
}
