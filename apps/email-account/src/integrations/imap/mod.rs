//! Email over IMAP, read only (ADR 0024 and ADR 0035 in daygic): the providers daygic knows, a
//! TLS connection the host opens, a session that lists the folders (and finds the sent one),
//! opens a folder with EXAMINE and fetches the first bytes of each message with BODY.PEEK so
//! the mailbox never changes, the message's own words without quotes or the signature, and a
//! newest-first reader with a cursor.

mod imap_connect_client;
mod imap_provider_config;
mod imap_session_client;
mod mail_header_mapper;
mod mail_text_mapper;
mod mailbox_list_mapper;
mod mailbox_reader_client;

pub use imap_connect_client::connect;
pub use imap_provider_config::provider_for;
#[cfg(test)]
pub use imap_session_client::fake::FakeServer;
pub use imap_session_client::{ImapError, ImapSession};
pub use mailbox_list_mapper::sent_folder;
pub use mailbox_reader_client::read_page;
