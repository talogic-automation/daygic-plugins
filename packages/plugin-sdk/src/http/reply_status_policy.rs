//! Which reply statuses may pass and which will not, as the Outbox reads them.

use serde_json::Value;

use super::http_contract::HttpReply;
use crate::world::ActionError;

/// Why a reply status is a failure, as the Outbox reads it; `None` for a 2xx.
fn failure(status: u16, service: &str) -> Option<ActionError> {
    match status {
        200..=299 => None,
        401 => Some(ActionError::Permanent(format!(
            "{service} refused the sign-in: turn the plugin off and on"
        ))),
        408 | 429 | 500..=599 => Some(ActionError::Retryable(format!(
            "{service} answered {status}"
        ))),
        status => Some(ActionError::Permanent(format!(
            "{service} refused it ({status})"
        ))),
    }
}

/// Reads a reply as the Outbox reads it.
///
/// The host already got a new token and sent the request again after a first 401, so a 401
/// here means the sign-in is gone.
///
/// # Parameters
///
/// - `reply`: the reply to read.
/// - `service`: the service name for messages, such as `Google Tasks`.
///
/// # Returns
///
/// The JSON body of a 2xx reply.
///
/// # Errors
///
/// Returns [`ActionError::Retryable`] for 408, 429 and 5xx, and [`ActionError::Permanent`]
/// for every other status.
pub fn read_reply(reply: HttpReply, service: &str) -> Result<Value, ActionError> {
    match failure(reply.status, service) {
        Some(error) => Err(error),
        None => Ok(reply.body),
    }
}

/// Reads a reply whose body is text, such as a file's content, as the Outbox reads it.
///
/// # Parameters
///
/// - `reply`: the reply to read.
/// - `service`: the service name for messages.
///
/// # Returns
///
/// The text body of a 2xx reply.
///
/// # Errors
///
/// The same as [`read_reply`].
pub fn read_text_reply(reply: HttpReply, service: &str) -> Result<String, ActionError> {
    match failure(reply.status, service) {
        Some(error) => Err(error),
        None => Ok(reply.text),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn reply(status: u16) -> HttpReply {
        HttpReply {
            status,
            body: json!({ "id": "x" }),
            text: r#"{"id":"x"}"#.into(),
        }
    }

    #[test]
    fn says_whether_to_try_again() {
        assert_eq!(read_reply(reply(200), "S"), Ok(json!({ "id": "x" })));
        assert!(matches!(
            read_reply(reply(503), "S"),
            Err(ActionError::Retryable(_))
        ));
        assert!(matches!(
            read_reply(reply(429), "S"),
            Err(ActionError::Retryable(_))
        ));
        assert!(matches!(
            read_reply(reply(400), "S"),
            Err(ActionError::Permanent(_))
        ));
        assert_eq!(
            read_reply(reply(401), "S"),
            Err(ActionError::Permanent(
                "S refused the sign-in: turn the plugin off and on".into()
            ))
        );
        assert_eq!(read_text_reply(reply(200), "S"), Ok(r#"{"id":"x"}"#.into()));
        assert!(matches!(
            read_text_reply(reply(503), "S"),
            Err(ActionError::Retryable(_))
        ));
    }
}
