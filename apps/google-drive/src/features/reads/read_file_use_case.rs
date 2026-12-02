//! Reads a file on demand. Its content is never kept.

use daygic_plugin_contract::capabilities::DriveRead;
use daygic_plugin_sdk::http::HttpSend;
use daygic_plugin_sdk::world::ActionError;
use serde_json::json;

use crate::integrations::drive_api::DriveApi;

/// A file's name, type and text.
///
/// # Parameters
///
/// - `http`: sends the requests.
/// - `read`: the file to read.
///
/// # Returns
///
/// `{"name", "mimeType", "content"}` as JSON text.
///
/// # Errors
///
/// Returns an [`ActionError`] as the Outbox reads it.
pub fn read_file(http: &impl HttpSend, read: &DriveRead) -> Result<String, ActionError> {
    let api = DriveApi::new(http);
    let id = read.file_id.trim();
    let file = api.file(id)?;
    let content = api.content(id, None)?;
    Ok(json!({ "name": file.name, "mimeType": file.mime_type, "content": content }).to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use daygic_plugin_sdk::testing::FakeHttp;

    #[test]
    fn reads_the_text_of_a_file() {
        let google = FakeHttp::new(vec![
            (
                200,
                json!({ "id": "T1", "name": "plan.txt", "mimeType": "text/plain" }),
            ),
            (200, json!("line one\nline two")),
        ]);
        let read = serde_json::from_value(json!({ "fileId": "T1" })).unwrap();
        assert_eq!(
            read_file(&google, &read).unwrap(),
            json!({ "name": "plan.txt", "mimeType": "text/plain", "content": "line one\nline two" })
                .to_string()
        );
        assert!(google.sent()[1]
            .url
            .ends_with("/drive/v3/files/T1?alt=media"));
    }
}
