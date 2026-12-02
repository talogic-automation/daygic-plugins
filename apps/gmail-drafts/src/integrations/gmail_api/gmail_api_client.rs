//! The Gmail API calls, sent through the host. Only drafts: daygic never sends and never reads
//! mail.

use daygic_plugin_sdk::http::{read_reply, HttpMethod, HttpRequest, HttpSend};
use daygic_plugin_sdk::world::ActionError;
use serde_json::{json, Value};
use urlencoding::encode;

use super::gmail_api_contract::Draft;

/// The Gmail API root for the signed-in person. Its host is the only one in the manifest.
const GMAIL_API: &str = "https://gmail.googleapis.com/gmail/v1/users/me";

/// The service name in messages.
const SERVICE: &str = "Gmail";

/// The header that holds the idempotency key.
pub const KEY_HEADER: &str = "X-Daygic-Key";

/// The Gmail API, over `http`.
pub struct GmailApi<'a, H: HttpSend> {
    http: &'a H,
}

fn draft_of(value: &Value) -> Result<Draft, ActionError> {
    Ok(Draft {
        id: value
            .get("id")
            .and_then(Value::as_str)
            .ok_or_else(|| ActionError::Permanent("Gmail gave no draft id".into()))?
            .to_string(),
        message_id: value
            .pointer("/message/id")
            .and_then(Value::as_str)
            .map(str::to_string),
    })
}

impl<'a, H: HttpSend> GmailApi<'a, H> {
    /// The API over `http`.
    ///
    /// # Parameters
    ///
    /// - `http`: sends the requests (the host, or a fake in tests).
    ///
    /// # Returns
    ///
    /// The API.
    pub fn new(http: &'a H) -> Self {
        Self { http }
    }

    /// Sends a request. A 404 is `Ok(None)`: the draft is gone.
    fn call(
        &self,
        method: HttpMethod,
        path: &str,
        body: Option<Value>,
    ) -> Result<Option<Value>, ActionError> {
        let reply = self.http.send(&HttpRequest {
            method,
            url: format!("{GMAIL_API}{path}"),
            body,
            text: None,
        })?;
        if reply.status == 404 {
            return Ok(None);
        }
        read_reply(reply, SERVICE).map(Some)
    }

    /// Saves a draft from an RFC 2822 message in base64url.
    ///
    /// # Parameters
    ///
    /// - `raw`: the message, base64url.
    ///
    /// # Returns
    ///
    /// The new draft.
    ///
    /// # Errors
    ///
    /// Returns an [`ActionError`] as the Outbox reads it.
    pub fn create(&self, raw: &str) -> Result<Draft, ActionError> {
        let reply = self
            .call(
                HttpMethod::Post,
                "/drafts",
                Some(json!({ "message": { "raw": raw } })),
            )?
            .ok_or_else(|| ActionError::Permanent("Gmail refused it (404)".into()))?;
        draft_of(&reply)
    }

    /// The ids of the newest drafts.
    ///
    /// # Parameters
    ///
    /// - `count`: how many at most.
    ///
    /// # Returns
    ///
    /// The draft ids, newest first.
    ///
    /// # Errors
    ///
    /// Returns an [`ActionError`] as the Outbox reads it.
    pub fn recent(&self, count: usize) -> Result<Vec<String>, ActionError> {
        let reply = self
            .call(
                HttpMethod::Get,
                &format!("/drafts?maxResults={count}"),
                None,
            )?
            .unwrap_or(Value::Null);
        Ok(reply
            .get("drafts")
            .and_then(Value::as_array)
            .map(|drafts| {
                drafts
                    .iter()
                    .filter_map(|draft| draft.get("id")?.as_str().map(str::to_string))
                    .collect()
            })
            .unwrap_or_default())
    }

    /// A draft and the value of its key header.
    ///
    /// # Parameters
    ///
    /// - `id`: the draft id.
    ///
    /// # Returns
    ///
    /// The draft and its key, or `None` when the draft is gone.
    ///
    /// # Errors
    ///
    /// Returns an [`ActionError`] as the Outbox reads it.
    pub fn keyed(&self, id: &str) -> Result<Option<(Draft, Option<String>)>, ActionError> {
        let path = format!(
            "/drafts/{}?format=metadata&metadataHeaders={KEY_HEADER}",
            encode(id)
        );
        let Some(reply) = self.call(HttpMethod::Get, &path, None)? else {
            return Ok(None);
        };
        let key = reply
            .pointer("/message/payload/headers")
            .and_then(Value::as_array)
            .and_then(|headers| {
                headers
                    .iter()
                    .find(|header| {
                        header
                            .get("name")
                            .and_then(Value::as_str)
                            .is_some_and(|name| name.eq_ignore_ascii_case(KEY_HEADER))
                    })
                    .and_then(|header| header.get("value")?.as_str().map(str::to_string))
            });
        Ok(Some((draft_of(&reply)?, key)))
    }

    /// Deletes a draft. One already gone (sent or deleted by the person) is fine.
    ///
    /// # Parameters
    ///
    /// - `id`: the draft id.
    ///
    /// # Errors
    ///
    /// Returns an [`ActionError`] as the Outbox reads it.
    pub fn delete(&self, id: &str) -> Result<(), ActionError> {
        self.call(HttpMethod::Delete, &format!("/drafts/{}", encode(id)), None)
            .map(|_| ())
    }
}
