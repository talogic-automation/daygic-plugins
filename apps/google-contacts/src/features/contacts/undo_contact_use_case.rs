//! Takes back a contact the plugin added.

use daygic_plugin_sdk::http::HttpSend;
use daygic_plugin_sdk::world::ActionError;

use crate::integrations::people_api::PeopleApi;

/// Deletes the contact. One already gone is fine.
///
/// # Parameters
///
/// - `http`: sends the request.
/// - `resource`: the contact the action added, as `people/c1`.
///
/// # Errors
///
/// Returns an [`ActionError`] as the Outbox reads it.
pub fn undo_contact(http: &impl HttpSend, resource: &str) -> Result<(), ActionError> {
    PeopleApi::new(http).delete(resource)
}

#[cfg(test)]
mod tests {
    use super::*;
    use daygic_plugin_sdk::http::HttpMethod;
    use daygic_plugin_sdk::testing::FakeHttp;
    use serde_json::json;

    #[test]
    fn undo_deletes_the_contact_and_a_gone_one_is_fine() {
        let google = FakeHttp::new(vec![(200, json!({})), (404, json!({}))]);
        undo_contact(&google, "people/c9").unwrap();
        undo_contact(&google, "people/c9").unwrap();
        let sent = google.sent();
        assert_eq!(sent[0].method, HttpMethod::Delete);
        assert!(sent[0].url.ends_with("/v1/people/c9:deleteContact"));
    }
}
