//! Takes back a draft the plugin saved.

use daygic_plugin_sdk::http::HttpSend;
use daygic_plugin_sdk::world::ActionError;

use crate::integrations::gmail_api::GmailApi;

/// Deletes the draft. A draft the person already sent or deleted is fine.
///
/// # Parameters
///
/// - `http`: sends the request.
/// - `draft_id`: the draft the action saved.
///
/// # Errors
///
/// Returns an [`ActionError`] as the Outbox reads it.
pub fn undo_draft(http: &impl HttpSend, draft_id: &str) -> Result<(), ActionError> {
    GmailApi::new(http).delete(draft_id)
}

#[cfg(test)]
mod tests {
    use super::*;
    use daygic_plugin_sdk::http::HttpMethod;
    use daygic_plugin_sdk::testing::FakeHttp;
    use serde_json::{json, Value};

    #[test]
    fn undo_deletes_the_draft_and_a_gone_one_is_fine() {
        let google = FakeHttp::new(vec![(204, Value::Null), (404, json!({}))]);
        undo_draft(&google, "r1").unwrap();
        undo_draft(&google, "r1").unwrap();
        let sent = google.sent();
        assert_eq!(sent[0].method, HttpMethod::Delete);
        assert!(sent[0].url.ends_with("/gmail/v1/users/me/drafts/r1"));
    }
}
