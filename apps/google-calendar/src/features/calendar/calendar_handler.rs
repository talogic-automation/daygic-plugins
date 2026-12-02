//! The host's calls into the plugin.

use daygic_plugin_sdk::http::WasiHttp;
use daygic_plugin_sdk::world::{host, ActionError, ActionPreview, ActionRequest, Executed, Guest};
use serde::Deserialize;

use super::create_event_use_case::create_event;
use super::event_payload_validator::{read_event, read_free_busy};
use super::event_times_algorithm::zone_of;
use super::preview_event_use_case::preview_event;
use super::read_free_busy_use_case::read_free_busy as answer_free_busy;
use super::undo_event_use_case::undo_event;

/// The free/busy query.
const FREE_BUSY: &str = "calendar.freebusy.read";

/// The plugin settings, as `plugin.json` declares them.
#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Settings {
    calendar_id: Option<String>,
}

fn default_calendar() -> Option<String> {
    serde_json::from_str::<Settings>(&host::settings_json())
        .ok()
        .and_then(|settings| settings.calendar_id)
}

fn describe(error: ActionError) -> String {
    match error {
        ActionError::Offline => "Google Calendar cannot be reached".into(),
        ActionError::Retryable(why) | ActionError::Permanent(why) => why,
    }
}

/// The Google Calendar plugin.
pub struct GoogleCalendarPlugin;

impl Guest for GoogleCalendarPlugin {
    fn connect() -> Result<(), String> {
        Ok(())
    }

    fn disconnect() -> Result<(), String> {
        Ok(())
    }

    fn validate(action: ActionRequest) -> Result<(), String> {
        read_event(&action).map(|_| ())
    }

    fn preview(action: ActionRequest) -> Result<ActionPreview, String> {
        let event = read_event(&action)?;
        let zone = zone_of(&host::time_zone());
        Ok(preview_event(
            &WasiHttp,
            &event,
            default_calendar().as_deref(),
            zone,
        ))
    }

    fn execute(action: ActionRequest, idempotency_key: String) -> Result<Executed, ActionError> {
        let event = read_event(&action).map_err(ActionError::Permanent)?;
        let zone = zone_of(&host::time_zone());
        create_event(
            &WasiHttp,
            &event,
            default_calendar().as_deref(),
            zone,
            &idempotency_key,
        )
    }

    fn undo(action: ActionRequest, external_id: String) -> Result<(), String> {
        read_event(&action)?;
        undo_event(&WasiHttp, &external_id).map_err(describe)
    }

    fn query(capability: String, input_json: String) -> Result<String, ActionError> {
        if capability != FREE_BUSY {
            return Err(ActionError::Permanent(format!(
                "Google Calendar cannot answer {capability}"
            )));
        }
        let query = read_free_busy(&input_json).map_err(ActionError::Permanent)?;
        let zone = zone_of(&host::time_zone());
        answer_free_busy(&WasiHttp, &query, default_calendar().as_deref(), zone)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use daygic_plugin_contract::manifest::{validate_manifest, PluginManifest};

    #[test]
    fn the_manifest_matches_the_crate_and_lists_each_capability() {
        let json = serde_json::from_str(include_str!("../../../plugin.json")).unwrap();
        let manifest: PluginManifest = validate_manifest(&json).unwrap();
        assert_eq!(manifest.version.as_str(), env!("CARGO_PKG_VERSION"));
        let capabilities: Vec<&str> = manifest.capabilities.iter().map(|c| c.as_str()).collect();
        assert_eq!(capabilities, ["calendar.event.create", FREE_BUSY]);
        assert_eq!(manifest.network_hosts, ["www.googleapis.com"]);
        assert_eq!(manifest.writes_to_others, ["calendar.event.create"]);
        let auth = serde_json::to_value(&manifest.auth).unwrap();
        assert_eq!(
            auth["inject"]["hosts"],
            serde_json::json!(["www.googleapis.com"])
        );
        assert!(
            !auth["expose_to_plugin"].as_bool().unwrap_or(false),
            "no token in the plugin: {auth}"
        );
    }
}
