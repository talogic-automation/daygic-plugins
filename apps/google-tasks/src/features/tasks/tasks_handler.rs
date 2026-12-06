//! The host's calls into the plugin.

use daygic_plugin_sdk::http::WasiHttp;
use daygic_plugin_sdk::world::{host, ActionError, ActionPreview, ActionRequest, Executed, Guest};
use serde::Deserialize;

use super::complete_task_use_case::complete_task;
use super::create_task_use_case::create_task;
use super::read_task_lists_use_case::read_task_lists;
use super::read_task_status_use_case::{read_task_status, StatusQuery};
use super::task_action_model::TaskAction;
use super::task_payload_validator::read_action;
use super::task_preview_mapper::preview;
use super::undo_task_use_case::undo_task;

/// The query for the default list setting.
const LISTS_READ: &str = "google-tasks.lists.read";

/// The query for the status of the tasks daygic made.
const STATUS_READ: &str = "google-tasks.tasks.status";

/// The plugin settings, as `plugin.json` declares them.
#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Settings {
    default_list: Option<String>,
}

fn default_list() -> Option<String> {
    serde_json::from_str::<Settings>(&host::settings_json())
        .ok()
        .and_then(|settings| settings.default_list)
}

fn describe(error: ActionError) -> String {
    match error {
        ActionError::Offline => "Google Tasks cannot be reached".into(),
        ActionError::Retryable(why) | ActionError::Permanent(why) => why,
    }
}

/// The Google Tasks plugin.
pub struct GoogleTasksPlugin;

impl Guest for GoogleTasksPlugin {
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
        read_action(&action).map(|read| preview(&read))
    }

    fn execute(action: ActionRequest, idempotency_key: String) -> Result<Executed, ActionError> {
        let default = default_list();
        match read_action(&action).map_err(ActionError::Permanent)? {
            TaskAction::Create(create) => {
                create_task(&WasiHttp, &create, default.as_deref(), &idempotency_key)
            }
            TaskAction::Complete(complete) => {
                complete_task(&WasiHttp, &complete, default.as_deref())
            }
        }
    }

    fn undo(action: ActionRequest, external_id: String) -> Result<(), String> {
        let read = read_action(&action)?;
        undo_task(&WasiHttp, &read, &external_id).map_err(describe)
    }

    fn query(capability: String, input_json: String) -> Result<String, ActionError> {
        match capability.as_str() {
            LISTS_READ => read_task_lists(&WasiHttp),
            STATUS_READ => {
                let query: StatusQuery = serde_json::from_str(&input_json).map_err(|error| {
                    ActionError::Permanent(format!("the status query is not valid: {error}"))
                })?;
                read_task_status(&WasiHttp, &query)
            }
            _ => Err(ActionError::Permanent(format!(
                "Google Tasks cannot answer {capability}"
            ))),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use daygic_plugin_contract::manifest::{check_owners, validate_manifest, PluginManifest};

    #[test]
    fn the_manifest_matches_the_crate_and_lists_each_capability() {
        let json = serde_json::from_str(include_str!("../../../plugin.json")).unwrap();
        let manifest: PluginManifest = validate_manifest(&json).unwrap();
        check_owners(&json).unwrap();
        assert_eq!(manifest.version.as_str(), env!("CARGO_PKG_VERSION"));
        let capabilities: Vec<&str> = manifest.capabilities.iter().map(|c| c.as_str()).collect();
        assert_eq!(
            capabilities,
            ["tasks.create", "tasks.complete", LISTS_READ, STATUS_READ]
        );
        assert!(manifest.own_capabilities.contains_key(LISTS_READ));
        assert!(manifest.own_capabilities.contains_key(STATUS_READ));
        assert_eq!(manifest.network_hosts, ["tasks.googleapis.com"]);
        let auth = serde_json::to_value(&manifest.auth).unwrap();
        assert_eq!(
            auth["inject"]["hosts"],
            serde_json::json!(["tasks.googleapis.com"])
        );
        assert!(
            !auth["expose_to_plugin"].as_bool().unwrap_or(false),
            "no token in the plugin: {auth}"
        );
    }
}
