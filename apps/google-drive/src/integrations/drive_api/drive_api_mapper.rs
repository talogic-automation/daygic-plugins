//! Drive answers to files, a query value, and the multipart body of an upload.

use serde_json::Value;

use super::drive_api_contract::{DriveFile, HistoryFile};

/// A Drive query value, quoted: backslashes and single quotes escaped.
///
/// # Parameters
///
/// - `value`: the raw value.
///
/// # Returns
///
/// The quoted value.
pub fn quoted(value: &str) -> String {
    format!("'{}'", value.replace('\\', "\\\\").replace('\'', "\\'"))
}

/// The multipart body of an upload: the metadata JSON, then the content as UTF-8 text.
///
/// # Parameters
///
/// - `boundary`: the multipart boundary.
/// - `metadata`: the file's metadata.
/// - `content`: the file's text.
///
/// # Returns
///
/// The body.
pub fn multipart(boundary: &str, metadata: &Value, content: &str) -> String {
    format!(
        "--{boundary}\r\nContent-Type: application/json; charset=UTF-8\r\n\r\n{metadata}\r\n--{boundary}\r\nContent-Type: text/plain; charset=UTF-8\r\n\r\n{content}\r\n--{boundary}--"
    )
}

/// A file of a Drive answer.
///
/// # Parameters
///
/// - `value`: the file as Drive answered it.
///
/// # Returns
///
/// The file.
pub fn file_of(value: &Value) -> DriveFile {
    let text = |key: &str| value.get(key).and_then(Value::as_str).map(str::to_string);
    DriveFile {
        id: text("id").unwrap_or_default(),
        name: text("name").unwrap_or_default(),
        mime_type: text("mimeType").unwrap_or_default(),
        link: text("webViewLink"),
        parents: value
            .get("parents")
            .and_then(Value::as_array)
            .map(|parents| {
                parents
                    .iter()
                    .filter_map(Value::as_str)
                    .map(str::to_string)
                    .collect()
            })
            .unwrap_or_default(),
        revision: text("headRevisionId"),
    }
}

fn person_of(value: Option<&Value>) -> Option<String> {
    let value = value?;
    ["displayName", "emailAddress"].iter().find_map(|key| {
        value
            .get(key)
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|text| !text.is_empty())
            .map(str::to_string)
    })
}

/// A file of a history page: its details, never its content.
///
/// # Parameters
///
/// - `value`: the file as Drive answered it.
///
/// # Returns
///
/// The file, with no folder path yet.
pub fn history_file_of(value: &Value) -> HistoryFile {
    let text = |key: &str| value.get(key).and_then(Value::as_str).map(str::to_string);
    HistoryFile {
        id: text("id").unwrap_or_default(),
        name: text("name").unwrap_or_default(),
        mime_type: text("mimeType").unwrap_or_default(),
        modified_time: text("modifiedTime").unwrap_or_default(),
        created_time: text("createdTime"),
        owner: person_of(
            value
                .get("owners")
                .and_then(Value::as_array)
                .and_then(|owners| owners.first()),
        ),
        last_editor: person_of(value.get("lastModifyingUser")),
        parent: value
            .get("parents")
            .and_then(Value::as_array)
            .and_then(|parents| parents.first())
            .and_then(Value::as_str)
            .map(str::to_string),
        folder: String::new(),
        link: text("webViewLink"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn quotes_and_builds_an_upload() {
        assert_eq!(quoted("Ed's \\ notes"), "'Ed\\'s \\\\ notes'");
        let body = multipart("b0", &json!({ "name": "note.txt" }), "Olá");
        assert!(body.starts_with("--b0\r\nContent-Type: application/json"));
        assert!(body.ends_with("\r\n\r\nOlá\r\n--b0--"));
    }

    #[test]
    fn reads_the_people_of_a_history_file() {
        let file = history_file_of(&json!({
            "id": "D1", "owners": [{ "displayName": "Ed" }],
            "lastModifyingUser": { "emailAddress": "ana@example.test" }, "parents": ["F2"]
        }));
        assert_eq!(file.owner.as_deref(), Some("Ed"));
        assert_eq!(file.last_editor.as_deref(), Some("ana@example.test"));
        assert_eq!(file.parent.as_deref(), Some("F2"));
    }
}
