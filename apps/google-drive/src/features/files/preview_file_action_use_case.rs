//! Builds the preview of a Drive action, reading the file's name, text and folders from Drive.

use daygic_plugin_sdk::http::HttpSend;
use daygic_plugin_sdk::world::ActionPreview;

use super::file_action_model::FileAction;
use super::file_preview_mapper::{preview, PreviewFacts};
use super::folder_choice_policy::folder_of;
use super::line_diff_algorithm::line_diff;
use crate::integrations::drive_api::DriveApi;

/// The preview of a Drive action. Without Drive it still says what will happen, with the ids.
///
/// # Parameters
///
/// - `http`: sends the requests.
/// - `action`: the action.
/// - `folder_setting`: the folder setting, for a new file.
///
/// # Returns
///
/// The preview.
pub fn preview_file_action(
    http: &impl HttpSend,
    action: &FileAction,
    folder_setting: Option<&str>,
) -> ActionPreview {
    let api = DriveApi::new(http);
    let name_of = |id: &str| {
        api.file(id)
            .map(|file| file.name)
            .unwrap_or_else(|_| id.to_string())
    };
    let facts = match action {
        FileAction::Create(create) => PreviewFacts {
            folder: folder_of(
                create.folder.as_ref().map(|folder| folder.as_str()),
                folder_setting,
            ),
            ..PreviewFacts::default()
        },
        other => {
            let id = other.file_id().unwrap_or_default();
            match api.file(id) {
                Ok(file) => PreviewFacts {
                    diff: match other {
                        FileAction::Update(update) => api
                            .content(id, None)
                            .ok()
                            .map(|old| line_diff(&old, update.content.as_str())),
                        _ => None,
                    },
                    from: matches!(other, FileAction::Move(_)).then(|| {
                        file.parents
                            .iter()
                            .map(|parent| name_of(parent))
                            .collect::<Vec<_>>()
                            .join(", ")
                    }),
                    to: match other {
                        FileAction::Move(moving) => Some(name_of(moving.to_folder_id.trim())),
                        _ => None,
                    },
                    name: file.name,
                    folder: String::new(),
                },
                Err(_) => PreviewFacts {
                    name: id.to_string(),
                    ..PreviewFacts::default()
                },
            }
        }
    };
    preview(action, &facts)
}

#[cfg(test)]
mod tests {
    use super::*;
    use daygic_plugin_sdk::testing::FakeHttp;
    use serde_json::json;

    #[test]
    fn an_edit_preview_reads_the_text_and_shows_the_diff() {
        let google = FakeHttp::new(vec![
            (
                200,
                json!({ "id": "T1", "name": "plan.txt", "mimeType": "text/plain" }),
            ),
            (200, json!("a\nb")),
        ]);
        let edit = FileAction::Update(
            serde_json::from_value(json!({ "fileId": "T1", "content": "a\nB" })).unwrap(),
        );
        assert_eq!(
            preview_file_action(&google, &edit, None).title,
            "Change \"plan.txt\" in Drive: +1 −1 lines. First change: + B"
        );
    }

    #[test]
    fn a_move_preview_names_both_folders_and_works_offline() {
        let google = FakeHttp::new(vec![
            (
                200,
                json!({ "id": "T1", "name": "plan.txt", "parents": ["P1"] }),
            ),
            (200, json!({ "id": "P1", "name": "Work" })),
            (200, json!({ "id": "P2", "name": "Archive" })),
        ]);
        let moving = FileAction::Move(
            serde_json::from_value(json!({ "fileId": "T1", "toFolderId": "P2" })).unwrap(),
        );
        assert_eq!(
            preview_file_action(&google, &moving, None).title,
            "Move \"plan.txt\" in Drive from Work to Archive"
        );
        assert_eq!(
            preview_file_action(&FakeHttp::new(vec![]), &moving, None).title,
            "Move \"T1\" in Drive from its folder to another folder"
        );
    }
}
