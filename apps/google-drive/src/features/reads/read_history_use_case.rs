//! Answers a "Read my history" page (ADR 0036 in daygic): changed files with their folder
//! paths. Read only, and no content is read.

use std::collections::HashMap;

use daygic_plugin_sdk::http::HttpSend;
use daygic_plugin_sdk::world::ActionError;
use serde::Deserialize;

use crate::integrations::drive_api::DriveApi;

/// How many folders up a file's folder path goes.
const FOLDER_DEPTH: usize = 4;

/// The largest page.
const MAX_PAGE: usize = 100;

/// The `google-drive.history.read` query.
#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct HistoryQuery {
    /// The page to read, or none for the first.
    pub page_token: Option<String>,
    /// Only files changed before this time (RFC 3339).
    pub before: Option<String>,
    /// How many files at most (50 by default, 100 at most).
    pub size: Option<usize>,
}

/// One page of files, the most recently changed first, with their folder paths. A folder is
/// looked up once per page.
///
/// # Parameters
///
/// - `http`: sends the requests.
/// - `query`: the page to read.
///
/// # Returns
///
/// `{"files": [...], "nextPageToken"}` as JSON text.
///
/// # Errors
///
/// Returns an [`ActionError`] as the Outbox reads it.
pub fn read_history(http: &impl HttpSend, query: &HistoryQuery) -> Result<String, ActionError> {
    let api = DriveApi::new(http);
    let size = query.size.unwrap_or(50).clamp(1, MAX_PAGE);
    let mut page = api.history_page(query.page_token.as_deref(), query.before.as_deref(), size)?;
    let mut known: HashMap<String, (String, Option<String>)> = HashMap::new();
    for file in &mut page.files {
        let mut names = Vec::new();
        let mut next = file.parent.clone();
        while let Some(id) = next.take() {
            if names.len() >= FOLDER_DEPTH {
                break;
            }
            let (name, parent) = match known.get(&id) {
                Some(found) => found.clone(),
                None => {
                    let folder = api.file(&id)?;
                    let found = (folder.name, folder.parents.first().cloned());
                    known.insert(id, found.clone());
                    found
                }
            };
            names.push(name);
            next = parent;
        }
        names.reverse();
        file.folder = names.join("/");
    }
    serde_json::to_string(&page).map_err(|error| {
        ActionError::Permanent(format!("the history page cannot be written: {error}"))
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use daygic_plugin_sdk::testing::FakeHttp;
    use serde_json::{json, Value};

    #[test]
    fn a_history_page_lists_changed_files_with_their_folders_and_reads_no_content() {
        let google = FakeHttp::new(vec![
            (
                200,
                json!({ "nextPageToken": "p2", "files": [
                    { "id": "D1", "name": "Bathroom quote", "mimeType": "application/vnd.google-apps.document",
                      "modifiedTime": "2026-11-30T10:00:00.000Z", "createdTime": "2026-11-02T09:00:00.000Z",
                      "owners": [{ "displayName": "Ed", "emailAddress": "ed@example.test" }],
                      "lastModifyingUser": { "displayName": "Ana" }, "parents": ["F2"],
                      "webViewLink": "https://drive.google.com/file/d/D1" },
                    { "id": "D2", "name": "Tray photo.jpg", "mimeType": "image/jpeg",
                      "modifiedTime": "2026-11-30T09:00:00.000Z", "parents": ["F2"] }
                ]}),
            ),
            (
                200,
                json!({ "id": "F2", "name": "Home", "parents": ["F1"] }),
            ),
            (200, json!({ "id": "F1", "name": "My Drive" })),
        ]);
        let query = HistoryQuery {
            before: Some("2026-12-01T00:00:00Z".into()),
            ..HistoryQuery::default()
        };
        let page: Value = serde_json::from_str(&read_history(&google, &query).unwrap()).unwrap();
        assert_eq!(page["nextPageToken"], json!("p2"));
        assert_eq!(page["files"][0]["folder"], json!("My Drive/Home"));
        assert_eq!(
            page["files"][1]["folder"],
            json!("My Drive/Home"),
            "a folder is looked up once"
        );
        assert_eq!(page["files"][0]["owner"], json!("Ed"));
        assert_eq!(page["files"][0]["lastEditor"], json!("Ana"));
        let sent = google.sent();
        assert_eq!(sent.len(), 3);
        assert!(sent[0].url.contains("orderBy=modifiedTime%20desc"));
        assert!(sent[0]
            .url
            .contains("modifiedTime%20%3C%20%272026-12-01T00%3A00%3A00Z%27"));
        assert!(sent
            .iter()
            .all(|request| !request.url.contains("alt=media")));
    }
}
