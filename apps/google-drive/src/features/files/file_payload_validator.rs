//! Checks a Drive action before the plugin carries it out.

use daygic_plugin_sdk::world::ActionRequest;
use serde::de::DeserializeOwned;

use super::file_action_model::FileAction;

fn parse<T: DeserializeOwned>(action: &ActionRequest) -> Result<T, String> {
    serde_json::from_str(&action.payload_json)
        .map_err(|error| format!("the {} payload is not valid: {error}", action.capability))
}

/// Reads and checks a Drive action: a capability the plugin does (there is no delete), the ids
/// it needs, a file name for a new file, and an address for a share.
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
pub fn read_action(action: &ActionRequest) -> Result<FileAction, String> {
    let read = match action.capability.as_str() {
        "drive.file.create" => FileAction::Create(parse(action)?),
        "drive.file.update" => FileAction::Update(parse(action)?),
        "drive.file.move" => FileAction::Move(parse(action)?),
        "drive.file.share" => FileAction::Share(parse(action)?),
        "drive.file.trash" => FileAction::Trash(parse(action)?),
        other => return Err(format!("Google Drive cannot do {other}")),
    };
    if read.file_id() == Some("") {
        return Err("the action has no file".into());
    }
    match &read {
        FileAction::Create(create) if create.name.trim().is_empty() => {
            Err("the action has no file name".into())
        }
        FileAction::Move(moving) if moving.to_folder_id.trim().is_empty() => {
            Err("the action has no folder to move to".into())
        }
        FileAction::Share(share) => match share.email.as_ref().map(|email| email.as_str().trim()) {
            None | Some("") => Err("the share names no one: add an email address".into()),
            Some(email) if !email.contains('@') || email.contains(char::is_whitespace) => {
                Err(format!("{email} is not an email address"))
            }
            Some(_) => Ok(read),
        },
        _ => Ok(read),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::{json, Value};

    fn check(capability: &str, payload: Value) -> Result<FileAction, String> {
        read_action(&ActionRequest {
            capability: capability.into(),
            payload_json: payload.to_string(),
        })
    }

    #[test]
    fn checks_each_action() {
        assert!(check(
            "drive.file.create",
            json!({ "name": "note.txt", "content": "" })
        )
        .is_ok());
        assert!(check("drive.file.create", json!({ "content": "x" })).is_err());
        assert!(check(
            "drive.file.update",
            json!({ "fileId": "f", "content": "x" })
        )
        .is_ok());
        assert!(check("drive.file.move", json!({ "fileId": "f" })).is_err());
        assert!(check(
            "drive.file.share",
            json!({ "fileId": "f", "email": "a@example.test", "role": "writer" })
        )
        .is_ok());
        assert!(check(
            "drive.file.share",
            json!({ "fileId": "f", "email": "a@example.test", "role": "owner" })
        )
        .is_err());
        assert!(check("drive.file.share", json!({ "fileId": "f" }))
            .unwrap_err()
            .contains("add an email"));
        assert!(check("drive.file.trash", json!({ "fileId": "f" })).is_ok());
        assert!(check("drive.file.trash", json!({ "fileId": " " })).is_err());
        assert!(
            check("drive.file.delete", json!({ "fileId": "f" })).is_err(),
            "there is no delete"
        );
    }
}
