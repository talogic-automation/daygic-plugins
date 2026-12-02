//! Checks a draft action before the plugin saves it.

use daygic_plugin_contract::capabilities::EmailDraftCreate;
use daygic_plugin_sdk::world::ActionRequest;

/// The recipients of a draft, trimmed, without blanks.
///
/// # Parameters
///
/// - `draft`: the payload.
///
/// # Returns
///
/// The addresses.
pub fn recipients(draft: &EmailDraftCreate) -> Vec<String> {
    draft
        .to
        .iter()
        .map(|address| address.trim().to_string())
        .filter(|address| !address.is_empty())
        .collect()
}

fn is_address(address: &str) -> bool {
    let mut parts = address.split('@');
    let forbidden = |c: char| c.is_whitespace() || matches!(c, '<' | '>' | ',' | '\r' | '\n');
    matches!((parts.next(), parts.next(), parts.next()), (Some(user), Some(domain), None)
        if !user.is_empty() && domain.contains('.') && !address.contains(forbidden))
}

/// Reads and checks an `email.draft.create` action: at least one recipient, each one an
/// address, and a subject. With no recipient it says "add a recipient": the person adds one
/// in the Outbox.
///
/// # Parameters
///
/// - `action`: the action from the host.
///
/// # Returns
///
/// The draft payload.
///
/// # Errors
///
/// Returns why the plugin cannot save the draft.
pub fn read_draft(action: &ActionRequest) -> Result<EmailDraftCreate, String> {
    if action.capability != "email.draft.create" {
        return Err(format!("Gmail drafts cannot do {}", action.capability));
    }
    let draft: EmailDraftCreate = serde_json::from_str(&action.payload_json)
        .map_err(|error| format!("the email.draft.create payload is not valid: {error}"))?;
    let to = recipients(&draft);
    if to.is_empty() {
        return Err("add a recipient: edit the action and put an email address in \"to\"".into());
    }
    if let Some(bad) = to.iter().find(|address| !is_address(address)) {
        return Err(format!("{bad} is not an email address"));
    }
    if draft.subject.trim().is_empty() {
        return Err("the draft has no subject".into());
    }
    Ok(draft)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::{json, Value};

    fn action(payload: Value) -> ActionRequest {
        ActionRequest {
            capability: "email.draft.create".into(),
            payload_json: payload.to_string(),
        }
    }

    #[test]
    fn a_draft_needs_a_real_recipient_and_a_subject() {
        assert!(read_draft(&action(
            json!({ "to": ["dave@example.test"], "subject": "x" })
        ))
        .is_ok());
        assert!(read_draft(&action(json!({ "to": [], "subject": "x" })))
            .unwrap_err()
            .starts_with("add a recipient"));
        assert!(read_draft(&action(json!({ "to": ["Dave"], "subject": "x" }))).is_err());
        assert!(read_draft(&action(
            json!({ "to": ["a@b.c, evil@x.y"], "subject": "x" })
        ))
        .is_err());
        assert!(read_draft(&action(json!({ "to": ["dave@example.test"] }))).is_err());
        assert!(read_draft(&action(
            json!({ "to": ["dave@example.test"], "subject": " " })
        ))
        .is_err());
        assert!(read_draft(&ActionRequest {
            capability: "tasks.create".into(),
            payload_json: "{}".into()
        })
        .is_err());
    }
}
