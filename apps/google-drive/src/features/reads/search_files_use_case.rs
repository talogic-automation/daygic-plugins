//! Answers a Drive search. Nothing is kept.

use daygic_plugin_contract::capabilities::DriveSearch;
use daygic_plugin_sdk::http::HttpSend;
use daygic_plugin_sdk::world::ActionError;
use serde_json::json;

use crate::integrations::drive_api::DriveApi;

/// Files whose name or text holds the words, for the person to open.
///
/// # Parameters
///
/// - `http`: sends the request.
/// - `search`: the query.
///
/// # Returns
///
/// `{"files": [{"id", "name", "mimeType", "link", "parents"}]}` as JSON text.
///
/// # Errors
///
/// Returns an [`ActionError`] as the Outbox reads it.
pub fn search_files(http: &impl HttpSend, search: &DriveSearch) -> Result<String, ActionError> {
    let files = DriveApi::new(http).search(search.query.trim())?;
    Ok(json!({ "files": files }).to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use daygic_plugin_sdk::testing::FakeHttp;

    #[test]
    fn finds_by_name_or_text_outside_the_bin() {
        let google = FakeHttp::new(vec![(
            200,
            json!({ "files": [{ "id": "D1", "name": "Bathroom quote", "mimeType": "text/plain" }] }),
        )]);
        let search = serde_json::from_value(json!({ "query": "bathroom" })).unwrap();
        let answer: serde_json::Value =
            serde_json::from_str(&search_files(&google, &search).unwrap()).unwrap();
        assert_eq!(answer["files"][0]["name"], json!("Bathroom quote"));
        let url = &google.sent()[0].url;
        assert!(url.contains("fullText%20contains%20%27bathroom%27"));
        assert!(url.contains("trashed%20%3D%20false"));
    }
}
