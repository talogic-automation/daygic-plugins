//! The HTTP request and reply a plugin sends and reads, and the trait that sends them.

use serde_json::Value;

use crate::world::ActionError;

/// An HTTP method a plugin may use.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HttpMethod {
    /// `GET`.
    Get,
    /// `POST`.
    Post,
    /// `PATCH`.
    Patch,
    /// `DELETE`.
    Delete,
}

/// A body that is not JSON, such as plain text or a multipart upload.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TextBody {
    /// Its `Content-Type` header.
    pub content_type: String,
    /// The body.
    pub text: String,
}

/// A request with an optional JSON or text body. The host adds the sign-in header.
#[derive(Debug, Clone, PartialEq)]
pub struct HttpRequest {
    /// The method.
    pub method: HttpMethod,
    /// The full URL. Its host must be in the manifest's `network_hosts`.
    pub url: String,
    /// The JSON body, when there is one.
    pub body: Option<Value>,
    /// A text body, sent instead of `body` when it is given.
    pub text: Option<TextBody>,
}

/// A reply: its status, and its body as JSON and as text.
#[derive(Debug, Clone, PartialEq)]
pub struct HttpReply {
    /// The HTTP status.
    pub status: u16,
    /// The body as JSON, or `Value::Null` when it is empty or not JSON.
    pub body: Value,
    /// The body as text (UTF-8, with any bad bytes replaced).
    pub text: String,
}

/// Sends HTTP requests: through the host in a plugin, or a fake in tests.
pub trait HttpSend {
    /// Sends `request` and waits for the reply.
    ///
    /// # Parameters
    ///
    /// - `request`: the request to send.
    ///
    /// # Returns
    ///
    /// The reply, whatever its status.
    ///
    /// # Errors
    ///
    /// Returns [`ActionError::Offline`] when the service cannot be reached.
    fn send(&self, request: &HttpRequest) -> Result<HttpReply, ActionError>;
}
