//! Which reply statuses may pass and which will not, as the Outbox reads them.

use serde_json::Value;

use super::http_contract::HttpReply;
use crate::world::ActionError;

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
    match reply.status {
        200..=299 => Ok(reply.body),
        401 => Err(ActionError::Permanent(format!(
            "{service} refused the sign-in: turn the plugin off and on"
        ))),
        status @ (408 | 429 | 500..=599) => Err(ActionError::Retryable(format!(
            "{service} answered {status}"
        ))),
        status => Err(ActionError::Permanent(format!(
            "{service} refused it ({status})"
        ))),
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
    }
}
