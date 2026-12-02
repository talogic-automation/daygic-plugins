//! A draft action to the preview the Outbox shows: the full addresses and the subject. It never
//! says "send".

use daygic_plugin_contract::capabilities::EmailDraftCreate;
use daygic_plugin_sdk::world::{ActionPreview, FieldRow};

use super::draft_payload_validator::recipients;

fn row(label: &str, value: &str) -> Option<FieldRow> {
    let value = value.trim();
    (!value.is_empty()).then(|| FieldRow {
        label: label.into(),
        value: value.into(),
        before: None,
    })
}

/// The preview of a draft.
///
/// # Parameters
///
/// - `draft`: the payload.
///
/// # Returns
///
/// The preview, with a warning when the draft has no recipient yet.
pub fn preview(draft: &EmailDraftCreate) -> ActionPreview {
    let to = recipients(draft).join(", ");
    let subject = match draft.subject.trim() {
        "" => "(no subject)",
        subject => subject,
    };
    let title = if to.is_empty() {
        format!("Gmail draft (add a recipient): {subject}")
    } else {
        format!("Gmail draft to {to}: {subject} (saved as a draft, not sent)")
    };
    let body = draft
        .body
        .as_ref()
        .map(|body| body.as_str())
        .unwrap_or_default();
    let fields = [row("To", &to), row("Subject", subject), row("Body", body)];
    let warnings = if to.is_empty() {
        vec!["Add a recipient before you approve it.".to_string()]
    } else {
        Vec::new()
    };
    ActionPreview {
        title,
        fields: fields.into_iter().flatten().collect(),
        diff: Vec::new(),
        warnings,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn shows_the_full_addresses_and_never_says_send() {
        let invoice: EmailDraftCreate =
            serde_json::from_value(json!({ "to": ["dave@example.test"], "subject": "Invoice" }))
                .unwrap();
        assert_eq!(
            preview(&invoice).title,
            "Gmail draft to dave@example.test: Invoice (saved as a draft, not sent)"
        );
        let nobody: EmailDraftCreate =
            serde_json::from_value(json!({ "subject": "Invoice" })).unwrap();
        let shown = preview(&nobody);
        assert_eq!(shown.title, "Gmail draft (add a recipient): Invoice");
        assert_eq!(shown.warnings.len(), 1);
    }
}
