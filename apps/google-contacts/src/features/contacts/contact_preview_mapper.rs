//! A contact action to the preview the Outbox shows before the person approves.

use daygic_plugin_contract::capabilities::ContactsCreate;
use daygic_plugin_sdk::world::{ActionPreview, FieldRow};

fn row(label: &str, value: &str) -> Option<FieldRow> {
    let value = value.trim();
    (!value.is_empty()).then(|| FieldRow {
        label: label.into(),
        value: value.into(),
        before: None,
    })
}

/// The preview of a new contact.
///
/// # Parameters
///
/// - `contact`: the payload.
///
/// # Returns
///
/// The preview.
pub fn preview(contact: &ContactsCreate) -> ActionPreview {
    let name = contact.name.trim();
    let email = contact
        .email
        .as_ref()
        .map(|email| email.trim())
        .unwrap_or_default();
    let title = if email.is_empty() {
        format!("Add to Google Contacts: {name}")
    } else {
        format!("Add to Google Contacts: {name} <{email}>")
    };
    ActionPreview {
        title,
        fields: [row("Name", name), row("Email", email)]
            .into_iter()
            .flatten()
            .collect(),
        diff: Vec::new(),
        warnings: Vec::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn shows_the_name_and_email() {
        let ana: ContactsCreate =
            serde_json::from_value(json!({ "name": "Ana", "email": "ana@example.test" })).unwrap();
        assert_eq!(
            preview(&ana).title,
            "Add to Google Contacts: Ana <ana@example.test>"
        );
        assert_eq!(preview(&ana).fields.len(), 2);
    }
}
