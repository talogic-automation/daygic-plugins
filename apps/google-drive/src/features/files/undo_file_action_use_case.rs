//! Takes back a Drive action. Nothing is deleted: a new file goes to the bin.

use daygic_plugin_sdk::http::HttpSend;
use daygic_plugin_sdk::world::ActionError;

use super::file_action_model::FileAction;
use crate::integrations::drive_api::DriveApi;

fn split(external_id: &str, separator: char, what: &str) -> Result<(String, String), ActionError> {
    external_id
        .split_once(separator)
        .map(|(file, extra)| (file.to_string(), extra.to_string()))
        .ok_or_else(|| ActionError::Permanent(format!("no {what} to go back to")))
}

/// Takes back an action: a new file goes to the bin, an edit puts back the revision from
/// before, a move goes back to the old folders, a share is taken back, a binned file is
/// restored.
///
/// # Parameters
///
/// - `http`: sends the requests.
/// - `action`: the action that ran.
/// - `external_id`: what it made, as `run_file_action` gave it.
///
/// # Errors
///
/// Returns an [`ActionError`] as the Outbox reads it.
pub fn undo_file_action(
    http: &impl HttpSend,
    action: &FileAction,
    external_id: &str,
) -> Result<(), ActionError> {
    let api = DriveApi::new(http);
    match action {
        FileAction::Create(_) => api.set_trashed(external_id, true).map(|_| ()),
        FileAction::Trash(_) => api.set_trashed(external_id, false).map(|_| ()),
        FileAction::Update(_) => {
            let (id, revision) = split(external_id, '@', "revision")?;
            let before = api.content(&id, Some(&revision))?;
            api.replace(&id, &before).map(|_| ())
        }
        FileAction::Move(_) => {
            let (id, before) = split(external_id, '|', "folder")?;
            let now = api.file(&id)?.parents.join(",");
            api.moved(&id, &before, &now).map(|_| ())
        }
        FileAction::Share(_) => {
            let (id, permission) = split(external_id, '#', "share")?;
            api.unshare(&id, &permission)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use daygic_plugin_sdk::http::HttpMethod;
    use daygic_plugin_sdk::testing::FakeHttp;
    use serde_json::{json, Value};

    #[test]
    fn undo_restores_the_old_revision() {
        let google = FakeHttp::new(vec![(200, json!("a\nb")), (200, json!({ "id": "T1" }))]);
        let edit = FileAction::Update(
            serde_json::from_value(json!({ "fileId": "T1", "content": "a\nB" })).unwrap(),
        );
        undo_file_action(&google, &edit, "T1@r1").unwrap();
        let sent = google.sent();
        assert!(sent[0]
            .url
            .contains("/drive/v3/files/T1/revisions/r1?alt=media"));
        assert_eq!(sent[1].text.as_ref().unwrap().text, "a\nb");
    }

    #[test]
    fn undo_takes_back_a_share_and_restores_from_the_bin() {
        let google = FakeHttp::new(vec![(204, Value::Null), (200, json!({ "id": "T1" }))]);
        let share = FileAction::Share(
            serde_json::from_value(json!({ "fileId": "T1", "email": "a@example.test" })).unwrap(),
        );
        undo_file_action(&google, &share, "T1#perm9").unwrap();
        let bin = FileAction::Trash(serde_json::from_value(json!({ "fileId": "T1" })).unwrap());
        undo_file_action(&google, &bin, "T1").unwrap();
        let sent = google.sent();
        assert_eq!(sent[0].method, HttpMethod::Delete);
        assert!(sent[0].url.contains("/drive/v3/files/T1/permissions/perm9"));
        assert_eq!(sent[1].body, Some(json!({ "trashed": false })));
        assert!(undo_file_action(&google, &share, "T1").is_err());
    }
}
