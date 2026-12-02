//! HTTP for plugins: requests with JSON bodies through the host's `wasi:http`, and the rule
//! that turns a reply status into an Outbox error.

mod http_contract;
mod reply_status_policy;
mod wasi_http_client;

pub use http_contract::{HttpMethod, HttpReply, HttpRequest, HttpSend, TextBody};
pub use reply_status_policy::{read_reply, read_text_reply};
pub use wasi_http_client::WasiHttp;
