//! A draft payload to a plain-text UTF-8 RFC 2822 message with the idempotency key in a header,
//! as Gmail's base64url `raw` field.

use base64::engine::general_purpose::{STANDARD, URL_SAFE_NO_PAD};
use base64::Engine;
use daygic_plugin_contract::capabilities::EmailDraftCreate;

use super::draft_payload_validator::recipients;

/// The key kept in a draft: the first 32 characters of the idempotency key.
///
/// # Parameters
///
/// - `idempotency_key`: the Outbox key of the action.
///
/// # Returns
///
/// The key to keep.
pub fn draft_key(idempotency_key: &str) -> String {
    idempotency_key.chars().take(32).collect()
}

/// A header value without line breaks, so no header can be injected: only ASCII as is, else as
/// a UTF-8 encoded word (RFC 2047).
fn header_value(value: &str) -> String {
    let clean: String = value.chars().filter(|c| *c != '\r' && *c != '\n').collect();
    if clean.is_ascii() {
        clean
    } else {
        format!("=?UTF-8?B?{}?=", STANDARD.encode(clean.as_bytes()))
    }
}

/// The RFC 2822 message: plain text, UTF-8, the body in base64 lines of 76, the key in a header.
///
/// # Parameters
///
/// - `draft`: the payload.
/// - `key_header`: the header that holds the key.
/// - `idempotency_key`: the Outbox key of the action.
///
/// # Returns
///
/// The message text.
pub fn message(draft: &EmailDraftCreate, key_header: &str, idempotency_key: &str) -> String {
    let body = draft
        .body
        .as_ref()
        .map(|body| body.as_str().trim())
        .unwrap_or_default()
        .replace("\r\n", "\n")
        .replace('\n', "\r\n");
    let encoded = STANDARD.encode(body.as_bytes());
    let lines: Vec<&str> = encoded
        .as_bytes()
        .chunks(76)
        .map(|line| std::str::from_utf8(line).unwrap_or_default())
        .collect();
    format!(
        "To: {}\r\nSubject: {}\r\nMIME-Version: 1.0\r\nContent-Type: text/plain; charset=\"UTF-8\"\r\nContent-Transfer-Encoding: base64\r\n{key_header}: {}\r\n\r\n{}\r\n",
        recipients(draft).join(", "),
        header_value(draft.subject.trim()),
        draft_key(idempotency_key),
        lines.join("\r\n")
    )
}

/// The message as Gmail's `raw` field: base64url without padding.
///
/// # Parameters
///
/// - `draft`: the payload.
/// - `key_header`: the header that holds the key.
/// - `idempotency_key`: the Outbox key of the action.
///
/// # Returns
///
/// The encoded message.
pub fn raw(draft: &EmailDraftCreate, key_header: &str, idempotency_key: &str) -> String {
    URL_SAFE_NO_PAD.encode(message(draft, key_header, idempotency_key).as_bytes())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn draft(payload: serde_json::Value) -> EmailDraftCreate {
        serde_json::from_value(payload).unwrap()
    }

    #[test]
    fn a_message_is_plain_utf8_text_with_its_key() {
        let invoice = draft(
            json!({ "to": ["dave@example.test"], "subject": "Fatura de março", "body": "Olá Dave,\nsegue." }),
        );
        let built = message(&invoice, "X-Daygic-Key", &"k".repeat(40));
        assert!(built.starts_with("To: dave@example.test\r\nSubject: =?UTF-8?B?"));
        assert!(built.contains("Content-Type: text/plain; charset=\"UTF-8\""));
        assert!(built.contains(&format!("X-Daygic-Key: {}\r\n", "k".repeat(32))));
        assert!(built.ends_with(&format!(
            "\r\n\r\n{}\r\n",
            STANDARD.encode("Olá Dave,\r\nsegue.".as_bytes())
        )));
        assert!(!raw(&invoice, "X-Daygic-Key", "k").contains('+'));

        let injected = draft(
            json!({ "to": ["a@example.test"], "subject": "Hi\r\nBcc: x@example.test", "body": "" }),
        );
        assert!(
            message(&injected, "X-Daygic-Key", "k").contains("Subject: HiBcc: x@example.test\r\n"),
            "no header can be injected"
        );
    }
}
