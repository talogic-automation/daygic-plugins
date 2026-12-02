//! Saves a draft, once. It never sends.

use daygic_plugin_contract::capabilities::EmailDraftCreate;
use daygic_plugin_sdk::http::HttpSend;
use daygic_plugin_sdk::world::{ActionError, Executed};

use super::draft_message_mapper::{draft_key, raw};
use crate::integrations::gmail_api::{Draft, GmailApi, KEY_HEADER};

/// How many of the newest drafts to check for the key when the plugin's store does not know it.
const RECENT_DRAFTS: usize = 10;

/// The draft already made for `key`: the one the plugin's store knows (when it is still in
/// Gmail), else one of the newest drafts whose key header matches. Gmail cannot search by
/// header.
fn existing(
    api: &GmailApi<'_, impl HttpSend>,
    key: &str,
    known: Option<&str>,
) -> Result<Option<Draft>, ActionError> {
    if let Some(id) = known {
        if let Some((draft, _)) = api.keyed(id)? {
            return Ok(Some(draft));
        }
    }
    for id in api.recent(RECENT_DRAFTS)? {
        if let Some((draft, Some(found))) = api.keyed(&id)? {
            if found == key {
                return Ok(Some(draft));
            }
        }
    }
    Ok(None)
}

/// Saves the draft, or finds the draft an earlier try made with the same key.
///
/// # Parameters
///
/// - `http`: sends the requests.
/// - `draft`: the payload.
/// - `idempotency_key`: the Outbox key of the action.
/// - `known`: the draft id the plugin's store keeps for this key, if any.
///
/// # Returns
///
/// The draft id and its link. The caller keeps the id for the key.
///
/// # Errors
///
/// Returns an [`ActionError`] as the Outbox reads it.
pub fn create_draft(
    http: &impl HttpSend,
    draft: &EmailDraftCreate,
    idempotency_key: &str,
    known: Option<&str>,
) -> Result<Executed, ActionError> {
    let api = GmailApi::new(http);
    let key = draft_key(idempotency_key);
    let saved = match existing(&api, &key, known)? {
        Some(found) => found,
        None => api.create(&raw(draft, KEY_HEADER, idempotency_key))?,
    };
    Ok(Executed {
        link: saved.link(),
        external_id: saved.id,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use daygic_plugin_sdk::http::HttpMethod;
    use daygic_plugin_sdk::testing::FakeHttp;
    use serde_json::json;

    fn invoice() -> EmailDraftCreate {
        serde_json::from_value(
            json!({ "to": ["dave@example.test"], "subject": "Invoice", "body": "Hi Dave" }),
        )
        .unwrap()
    }

    #[test]
    fn saves_a_draft_and_never_sends() {
        let google = FakeHttp::new(vec![
            (200, json!({ "drafts": [{ "id": "old" }] })),
            (
                200,
                json!({ "id": "old", "message": { "id": "m0", "payload": { "headers": [{ "name": "X-Daygic-Key", "value": "other" }] } } }),
            ),
            (200, json!({ "id": "r1", "message": { "id": "m1" } })),
        ]);
        let made = create_draft(&google, &invoice(), &"a".repeat(64), None).unwrap();
        assert_eq!(
            made,
            Executed {
                external_id: "r1".into(),
                link: Some("https://mail.google.com/mail/u/0/#drafts?compose=m1".into())
            }
        );
        let sent = google.sent();
        assert_eq!(sent[2].method, HttpMethod::Post);
        assert!(sent[2].url.ends_with("/gmail/v1/users/me/drafts"));
        assert!(
            sent.iter().all(|request| !request.url.contains("/send")),
            "never sends"
        );
    }

    #[test]
    fn a_retry_finds_its_draft_by_the_store_or_the_header() {
        let key = "b".repeat(32);
        let known = FakeHttp::new(vec![(
            200,
            json!({ "id": "r1", "message": { "id": "m1" } }),
        )]);
        assert_eq!(
            create_draft(&known, &invoice(), &"b".repeat(64), Some("r1"))
                .unwrap()
                .external_id,
            "r1"
        );
        assert_eq!(known.sent().len(), 1, "no new draft");

        let by_header = FakeHttp::new(vec![
            (200, json!({ "drafts": [{ "id": "r2" }] })),
            (
                200,
                json!({ "id": "r2", "message": { "id": "m2", "payload": { "headers": [{ "name": "x-daygic-key", "value": key }] } } }),
            ),
        ]);
        assert_eq!(
            create_draft(&by_header, &invoice(), &"b".repeat(64), None)
                .unwrap()
                .external_id,
            "r2"
        );
    }

    #[test]
    fn says_whether_to_try_again() {
        let busy = FakeHttp::new(vec![(200, json!({ "drafts": [] })), (503, json!({}))]);
        assert!(matches!(
            create_draft(&busy, &invoice(), "k", None),
            Err(ActionError::Retryable(_))
        ));
        assert_eq!(
            create_draft(&FakeHttp::new(vec![]), &invoice(), "k", None),
            Err(ActionError::Offline)
        );
    }
}
