//! A `contacts.create` payload to the person the People API keeps, with the idempotency key in
//! its client data.

use daygic_plugin_contract::capabilities::ContactsCreate;
use serde_json::{json, Value};

/// The key kept in a contact: the first 32 characters of the idempotency key.
///
/// # Parameters
///
/// - `idempotency_key`: the Outbox key of the action.
///
/// # Returns
///
/// The key to keep.
pub fn contact_key(idempotency_key: &str) -> String {
    idempotency_key.chars().take(32).collect()
}

/// The new contact, with the key in its client data.
///
/// # Parameters
///
/// - `contact`: the payload.
/// - `key_data`: the client data key that holds the key.
/// - `idempotency_key`: the Outbox key of the action.
///
/// # Returns
///
/// The person body for the People API.
pub fn contact_body(contact: &ContactsCreate, key_data: &str, idempotency_key: &str) -> Value {
    let mut body = json!({
        "names": [{ "unstructuredName": contact.name.trim() }],
        "clientData": [{ "key": key_data, "value": contact_key(idempotency_key) }],
    });
    if let Some(email) = contact
        .email
        .as_ref()
        .map(|email| email.trim())
        .filter(|email| !email.is_empty())
    {
        body["emailAddresses"] = json!([{ "value": email }]);
    }
    body
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_contact_keeps_its_key() {
        let dave: ContactsCreate =
            serde_json::from_value(json!({ "name": "Dave Smith", "email": "dave@example.test" }))
                .unwrap();
        let body = contact_body(&dave, "daygicKey", &"k".repeat(40));
        assert_eq!(body["names"][0]["unstructuredName"], json!("Dave Smith"));
        assert_eq!(
            body["emailAddresses"][0]["value"],
            json!("dave@example.test")
        );
        assert_eq!(
            body["clientData"][0],
            json!({ "key": "daygicKey", "value": "k".repeat(32) })
        );
        let ana: ContactsCreate = serde_json::from_value(json!({ "name": "Ana" })).unwrap();
        assert!(contact_body(&ana, "daygicKey", "k")
            .get("emailAddresses")
            .is_none());
    }
}
