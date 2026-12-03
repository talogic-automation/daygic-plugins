//! Email, read only: check the login, read a page of the Inbox or the Sent folder, and say
//! which provider an address belongs to. Nothing in the mailbox changes.

mod check_login_use_case;
mod choose_server_use_case;
mod mail_credential_contract;
mod mail_handler;
mod read_mail_use_case;
mod read_provider_use_case;

pub use mail_handler::EmailAccountPlugin;
