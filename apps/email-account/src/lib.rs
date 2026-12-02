//! The email account plugin for daygic (ADR 0024, ADR 0035 and ADR 0037 in daygic): reads the
//! Inbox and the Sent folder over IMAP for "Read my history", read only. The host opens the TLS
//! connection and checks the certificate, allows only the known providers' servers, and gives
//! the plugin the address and app password, which IMAP itself carries.

mod features;
mod integrations;

use features::EmailAccountPlugin;

daygic_plugin_sdk::world::export_plugin!(EmailAccountPlugin);
