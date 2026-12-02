//! Checks an action before the plugin carries it out.

use daygic_plugin_sdk::world::ActionRequest;

use super::task_action_model::TaskAction;

/// Reads and checks an action: a capability this plugin does, a payload that matches its
/// schema, and a title or task that is not blank.
///
/// # Parameters
///
/// - `action`: the action from the host.
///
/// # Returns
///
/// The action as the plugin reads it.
///
/// # Errors
///
/// Returns why the plugin cannot carry it out.
pub fn read_action(action: &ActionRequest) -> Result<TaskAction, String> {
    let read = match action.capability.as_str() {
        "tasks.create" => serde_json::from_str(&action.payload_json).map(TaskAction::Create),
        "tasks.complete" => serde_json::from_str(&action.payload_json).map(TaskAction::Complete),
        other => return Err(format!("Google Tasks cannot do {other}")),
    }
    .map_err(|error| format!("the {} payload is not valid: {error}", action.capability))?;
    match &read {
        TaskAction::Create(create) if create.title.trim().is_empty() => {
            Err("the task has no title".into())
        }
        TaskAction::Complete(complete) if complete.task_id.trim().is_empty() => {
            Err("the action names no task".into())
        }
        _ => Ok(read),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn request(capability: &str, payload: serde_json::Value) -> ActionRequest {
        ActionRequest {
            capability: capability.into(),
            payload_json: payload.to_string(),
        }
    }

    #[test]
    fn checks_payloads() {
        assert!(read_action(&request("tasks.create", json!({ "title": "x" }))).is_ok());
        assert!(read_action(&request("tasks.create", json!({ "title": " " }))).is_err());
        assert!(read_action(&request(
            "tasks.create",
            json!({ "title": "x".repeat(1025) })
        ))
        .is_err());
        assert!(read_action(&request(
            "tasks.create",
            json!({ "title": "x", "start": "y" })
        ))
        .is_err());
        assert!(read_action(&request("tasks.complete", json!({ "taskId": "L/T" }))).is_ok());
        assert!(read_action(&request("tasks.complete", json!({}))).is_err());
        assert_eq!(
            read_action(&request("email.draft.create", json!({}))).unwrap_err(),
            "Google Tasks cannot do email.draft.create"
        );
    }
}
