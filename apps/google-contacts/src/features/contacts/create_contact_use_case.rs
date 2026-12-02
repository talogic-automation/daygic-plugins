//! Adds a contact, once.

use daygic_plugin_contract::capabilities::ContactsCreate;
use daygic_plugin_sdk::http::HttpSend;
use daygic_plugin_sdk::world::{ActionError, Executed};

use super::contact_body_mapper::{contact_body, contact_key};
use crate::integrations::people_api::{PeopleApi, KEY_DATA};

/// Adds the contact, or finds the contact an earlier try made with the same key: the one the
/// plugin's store knows (when it is still there), else a search by name for the key.
///
/// # Parameters
///
/// - `http`: sends the requests.
/// - `contact`: the payload.
/// - `idempotency_key`: the Outbox key of the action.
/// - `known`: the resource name the plugin's store keeps for this key, if any.
///
/// # Returns
///
/// The contact's resource name and a link to it. The caller keeps the name for the key.
///
/// # Errors
///
/// Returns an [`ActionError`] as the Outbox reads it.
pub fn create_contact(
    http: &impl HttpSend,
    contact: &ContactsCreate,
    idempotency_key: &str,
    known: Option<&str>,
) -> Result<Executed, ActionError> {
    let api = PeopleApi::new(http);
    let key = contact_key(idempotency_key);
    let resource = match known {
        Some(known) if api.exists(known)? => known.to_string(),
        _ => match api
            .search(contact.name.trim())?
            .into_iter()
            .find(|person| person.daygic_key.as_deref() == Some(key.as_str()))
            .and_then(|person| person.resource_name)
        {
            Some(found) => found,
            None => api.create(contact_body(contact, KEY_DATA, idempotency_key))?,
        },
    };
    let link = resource
        .strip_prefix("people/")
        .map(|id| format!("https://contacts.google.com/person/{id}"));
    Ok(Executed {
        external_id: resource,
        link,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use daygic_plugin_sdk::http::HttpMethod;
    use daygic_plugin_sdk::testing::FakeHttp;
    use serde_json::json;

    fn dave() -> ContactsCreate {
        serde_json::from_value(json!({ "name": "Dave Smith", "email": "dave@example.test" }))
            .unwrap()
    }

    #[test]
    fn adds_a_contact_with_its_key() {
        let google = FakeHttp::new(vec![
            (200, json!({ "results": [] })),
            (200, json!({ "resourceName": "people/c9" })),
        ]);
        let made = create_contact(&google, &dave(), &"a".repeat(64), None).unwrap();
        assert_eq!(
            made,
            Executed {
                external_id: "people/c9".into(),
                link: Some("https://contacts.google.com/person/c9".into())
            }
        );
        let sent = google.sent();
        assert_eq!(sent[1].method, HttpMethod::Post);
        assert!(sent[1].url.ends_with("/v1/people:createContact"));
        assert!(sent[1]
            .body
            .as_ref()
            .unwrap()
            .to_string()
            .contains(&"a".repeat(32)));
    }

    #[test]
    fn a_retry_finds_the_contact_it_made() {
        let key = "b".repeat(32);
        let known = FakeHttp::new(vec![(200, json!({ "resourceName": "people/c1" }))]);
        assert_eq!(
            create_contact(&known, &dave(), &"b".repeat(64), Some("people/c1"))
                .unwrap()
                .external_id,
            "people/c1"
        );
        assert_eq!(known.sent().len(), 1, "no new contact");

        let searched = FakeHttp::new(vec![(
            200,
            json!({ "results": [{ "person": { "resourceName": "people/c2", "clientData": [{ "key": "daygicKey", "value": key }] } }] }),
        )]);
        assert_eq!(
            create_contact(&searched, &dave(), &"b".repeat(64), None)
                .unwrap()
                .external_id,
            "people/c2"
        );
    }
}
