//! Carries out a Drive action, once, and keeps in its external id what undo needs.

use daygic_plugin_sdk::http::HttpSend;
use daygic_plugin_sdk::world::{ActionError, Executed};

use super::file_action_model::FileAction;
use super::folder_choice_policy::folder_of;
use crate::integrations::drive_api::DriveApi;

/// The key kept in a new file: the first 32 characters of the idempotency key.
fn file_key(idempotency_key: &str) -> String {
    idempotency_key.chars().take(32).collect()
}

/// Carries out the action. A new file is found by its key before it is uploaded again; only
/// text files are changed; a share sends no email. The external id keeps what undo needs:
/// `file@revision` for an edit, `file|old folders` for a move, `file#permission` for a share.
///
/// # Parameters
///
/// - `http`: sends the requests.
/// - `action`: the action.
/// - `folder_setting`: the folder setting, for a new file.
/// - `idempotency_key`: the Outbox key of the action.
///
/// # Returns
///
/// The external id and a link to the file.
///
/// # Errors
///
/// Returns an [`ActionError`] as the Outbox reads it.
pub fn run_file_action(
    http: &impl HttpSend,
    action: &FileAction,
    folder_setting: Option<&str>,
    idempotency_key: &str,
) -> Result<Executed, ActionError> {
    let api = DriveApi::new(http);
    let id = action.file_id().unwrap_or_default();
    match action {
        FileAction::Create(create) => {
            let key = file_key(idempotency_key);
            let file = match api.find_by_key(&key)? {
                Some(existing) => existing,
                None => {
                    let folder = api.folder(&folder_of(
                        create.folder.as_ref().map(|folder| folder.as_str()),
                        folder_setting,
                    ))?;
                    api.create(create.name.trim(), &folder, &key, create.content.as_str())?
                }
            };
            Ok(Executed {
                external_id: file.id,
                link: file.link,
            })
        }
        FileAction::Update(update) => {
            let file = api.file(id)?;
            if !file.mime_type.starts_with("text/") {
                return Err(ActionError::Permanent(format!(
                    "{} is not a text file daygic can change",
                    file.name
                )));
            }
            let before = file.revision.unwrap_or_default();
            let changed = api.replace(id, update.content.as_str())?;
            Ok(Executed {
                external_id: format!("{id}@{before}"),
                link: changed.link,
            })
        }
        FileAction::Move(moving) => {
            let to = moving.to_folder_id.trim();
            let file = api.file(id)?;
            let from = file.parents.join(",");
            let link = if file.parents.iter().any(|parent| parent == to) {
                file.link
            } else {
                api.moved(id, to, &from)?.link
            };
            Ok(Executed {
                external_id: format!("{id}|{from}"),
                link,
            })
        }
        FileAction::Share(share) => {
            let email = share
                .email
                .as_ref()
                .map(|email| email.as_str().trim())
                .unwrap_or_default();
            let permission = api.share(id, email, &share.role.to_string())?;
            Ok(Executed {
                external_id: format!("{id}#{permission}"),
                link: None,
            })
        }
        FileAction::Trash(_) => {
            let file = api.set_trashed(id, true)?;
            Ok(Executed {
                external_id: id.to_string(),
                link: file.link,
            })
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use daygic_plugin_sdk::http::HttpMethod;
    use daygic_plugin_sdk::testing::FakeHttp;
    use serde_json::{json, Value};

    fn action(capability: &str, payload: Value) -> FileAction {
        match capability {
            "create" => FileAction::Create(serde_json::from_value(payload).unwrap()),
            "update" => FileAction::Update(serde_json::from_value(payload).unwrap()),
            "move" => FileAction::Move(serde_json::from_value(payload).unwrap()),
            "share" => FileAction::Share(serde_json::from_value(payload).unwrap()),
            _ => FileAction::Trash(serde_json::from_value(payload).unwrap()),
        }
    }

    #[test]
    fn saves_a_new_file_in_the_daygic_folder_once() {
        let google = FakeHttp::new(vec![
            (200, json!({ "files": [] })),
            (200, json!({ "files": [{ "id": "F1" }] })),
            (
                200,
                json!({ "id": "N1", "webViewLink": "https://drive.google.com/file/d/N1" }),
            ),
        ]);
        let note = action("create", json!({ "name": "note.txt", "content": "Olá" }));
        let made = run_file_action(&google, &note, None, &"a".repeat(64)).unwrap();
        assert_eq!(
            made,
            Executed {
                external_id: "N1".into(),
                link: Some("https://drive.google.com/file/d/N1".into())
            }
        );
        let sent = google.sent();
        assert!(sent[0].url.contains("appProperties%20has"));
        assert!(sent[1].url.contains("name%20%3D%20%27daygic%27"));
        assert_eq!(sent[2].method, HttpMethod::Post);
        assert!(sent[2]
            .url
            .contains("/upload/drive/v3/files?uploadType=multipart"));
        let upload = sent[2].text.as_ref().unwrap();
        assert!(upload
            .content_type
            .starts_with("multipart/related; boundary="));
        assert!(upload.text.contains("\"parents\":[\"F1\"]"));
        assert!(upload.text.contains(&"a".repeat(32)));
        assert!(upload.text.contains("Olá"));
    }

    #[test]
    fn a_retry_finds_the_file_it_made() {
        let google = FakeHttp::new(vec![(200, json!({ "files": [{ "id": "N1" }] }))]);
        let note = action("create", json!({ "name": "n", "content": "" }));
        assert_eq!(
            run_file_action(&google, &note, None, "k")
                .unwrap()
                .external_id,
            "N1"
        );
        assert_eq!(google.sent().len(), 1, "no upload");
    }

    #[test]
    fn an_edit_keeps_the_revision_before_and_only_text_files_change() {
        let google = FakeHttp::new(vec![
            (
                200,
                json!({ "id": "T1", "name": "plan.txt", "mimeType": "text/plain", "headRevisionId": "r1" }),
            ),
            (200, json!({ "id": "T1", "headRevisionId": "r2" })),
        ]);
        let edit = action("update", json!({ "fileId": "T1", "content": "a\nB" }));
        assert_eq!(
            run_file_action(&google, &edit, None, "k")
                .unwrap()
                .external_id,
            "T1@r1"
        );
        let sent = google.sent();
        assert_eq!(sent[1].method, HttpMethod::Patch);
        assert!(sent[1]
            .url
            .contains("/upload/drive/v3/files/T1?uploadType=media"));
        assert_eq!(sent[1].text.as_ref().unwrap().text, "a\nB");

        let deck = FakeHttp::new(vec![(
            200,
            json!({ "id": "D1", "name": "deck", "mimeType": "application/vnd.google-apps.presentation" }),
        )]);
        let edit = action("update", json!({ "fileId": "D1", "content": "x" }));
        assert!(matches!(
            run_file_action(&deck, &edit, None, "k"),
            Err(ActionError::Permanent(_))
        ));
    }

    #[test]
    fn a_move_and_a_share_keep_what_undo_needs() {
        let google = FakeHttp::new(vec![
            (200, json!({ "id": "T1", "parents": ["P1"] })),
            (200, json!({ "id": "T1", "parents": ["P2"] })),
            (200, json!({ "permissions": [] })),
            (200, json!({ "id": "perm9" })),
        ]);
        let moving = action("move", json!({ "fileId": "T1", "toFolderId": "P2" }));
        assert_eq!(
            run_file_action(&google, &moving, None, "k")
                .unwrap()
                .external_id,
            "T1|P1"
        );
        let share = action(
            "share",
            json!({ "fileId": "T1", "email": "a@example.test", "role": "commenter" }),
        );
        assert_eq!(
            run_file_action(&google, &share, None, "k")
                .unwrap()
                .external_id,
            "T1#perm9"
        );
        let sent = google.sent();
        assert!(sent[1]
            .url
            .contains("/drive/v3/files/T1?addParents=P2&removeParents=P1"));
        assert!(sent[3]
            .url
            .contains("/drive/v3/files/T1/permissions?sendNotificationEmail=false"));
        assert_eq!(sent[3].body.as_ref().unwrap()["role"], json!("commenter"));
    }

    #[test]
    fn the_bin_is_as_far_as_it_goes() {
        let google = FakeHttp::new(vec![(200, json!({ "id": "T1" }))]);
        let bin = action("trash", json!({ "fileId": "T1" }));
        assert_eq!(
            run_file_action(&google, &bin, None, "k")
                .unwrap()
                .external_id,
            "T1"
        );
        let sent = google.sent();
        assert_eq!(sent[0].body, Some(json!({ "trashed": true })));
        assert!(sent
            .iter()
            .all(|request| request.method != HttpMethod::Delete));
    }
}
