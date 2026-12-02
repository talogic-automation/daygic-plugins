//! Checks a contact action or a lookup before the plugin uses it.

use daygic_plugin_contract::capabilities::{ContactsCreate, ContactsLookup};
use daygic_plugin_sdk::world::ActionRequest;

/// Reads and checks a `contacts.create` action: "add contacts" is on, a name, and an email
/// that looks like one when given.
///
/// # Parameters
///
/// - `action`: the action from the host.
/// - `can_add`: whether the person turned on "add contacts".
///
/// # Returns
///
/// The contact payload.
///
/// # Errors
///
/// Returns why the plugin cannot add the contact.
pub fn read_contact(action: &ActionRequest, can_add: bool) -> Result<ContactsCreate, String> {
    if action.capability != "contacts.create" {
        return Err(format!("Google Contacts cannot do {}", action.capability));
    }
    if !can_add {
        return Err("turn on \"add contacts\" in Settings first".into());
    }
    let contact: ContactsCreate = serde_json::from_str(&action.payload_json)
        .map_err(|error| format!("the contacts.create payload is not valid: {error}"))?;
    if contact.name.trim().is_empty() {
        return Err("the contact has no name".into());
    }
    match contact.email.as_ref().map(|email| email.trim()) {
        Some(email) if !email.contains('@') || email.contains(char::is_whitespace) => {
            Err(format!("{email} is not an email address"))
        }
        _ => Ok(contact),
    }
}

/// Reads a `contacts.lookup` query.
///
/// # Parameters
///
/// - `input_json`: the query payload as JSON.
///
/// # Returns
///
/// The query.
///
/// # Errors
///
/// Returns why the plugin cannot read it.
pub fn read_lookup(input_json: &str) -> Result<ContactsLookup, String> {
    serde_json::from_str(input_json)
        .map_err(|error| format!("the contacts.lookup payload is not valid: {error}"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::{json, Value};

    fn add(payload: Value) -> ActionRequest {
        ActionRequest {
            capability: "contacts.create".into(),
            payload_json: payload.to_string(),
        }
    }

    #[test]
    fn adding_needs_the_setting_a_name_and_a_real_email() {
        assert!(read_contact(&add(json!({ "name": "Ana" })), false)
            .unwrap_err()
            .contains("add contacts"));
        assert!(read_contact(&add(json!({ "name": "Ana" })), true).is_ok());
        assert!(
            read_contact(&add(json!({ "name": "Ana", "email": "ana at home" })), true).is_err()
        );
        assert!(read_contact(&add(json!({})), true).is_err());
        assert!(read_contact(&add(json!({ "name": " " })), true).is_err());
        assert!(read_lookup(&json!({ "query": "Dave" }).to_string()).is_ok());
        assert!(read_lookup("{}").is_err());
    }
}
