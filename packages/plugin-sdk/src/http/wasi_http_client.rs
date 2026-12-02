//! HTTP through the host's `wasi:http`, with `waki`.

use std::time::Duration;

use serde_json::Value;
use waki::{Client, Method};

use super::http_contract::{HttpMethod, HttpReply, HttpRequest, HttpSend};
use crate::world::ActionError;

/// The longest a connection may take to open. The host limits the whole call.
const CONNECT_TIMEOUT: Duration = Duration::from_secs(10);

/// Sends requests through the host. The host allows only the manifest's hosts and adds the
/// sign-in header.
#[derive(Debug, Default, Clone, Copy)]
pub struct WasiHttp;

impl HttpSend for WasiHttp {
    fn send(&self, request: &HttpRequest) -> Result<HttpReply, ActionError> {
        let method = match request.method {
            HttpMethod::Get => Method::Get,
            HttpMethod::Post => Method::Post,
            HttpMethod::Patch => Method::Patch,
            HttpMethod::Delete => Method::Delete,
        };
        let mut builder = Client::new()
            .request(method, &request.url)
            .connect_timeout(CONNECT_TIMEOUT);
        if let Some(text) = &request.text {
            builder = builder
                .header("Content-Type", text.content_type.as_str())
                .body(text.text.as_bytes().to_vec());
        } else if let Some(body) = &request.body {
            builder = builder.json(body);
        }
        let response = builder.send().map_err(|_| ActionError::Offline)?;
        let status = response.status_code();
        let bytes = response.body().map_err(|_| ActionError::Offline)?;
        Ok(HttpReply {
            status,
            body: serde_json::from_slice(&bytes).unwrap_or(Value::Null),
            text: String::from_utf8_lossy(&bytes).into_owned(),
        })
    }
}
