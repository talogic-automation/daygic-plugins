//! The Gmail API (`gmail.googleapis.com`), drafts only: daygic never sends and never reads mail.

mod gmail_api_client;
mod gmail_api_contract;

pub use gmail_api_client::{GmailApi, KEY_HEADER};
pub use gmail_api_contract::Draft;
