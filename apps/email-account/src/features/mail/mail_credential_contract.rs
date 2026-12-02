//! The credential the host gives the plugin, and the queries it answers.

use serde::Deserialize;

/// The address and app password the person typed in the host's form (`basic` sign-in).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct MailCredential {
    /// The email address, which is also the IMAP user.
    pub username: String,
    /// The app password.
    pub password: String,
}

/// The `email-account.mail.read` query: one page of a folder, newest first.
#[derive(Debug, Clone, PartialEq, Eq, Default, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct MailQuery {
    /// `inbox` or `sent`.
    pub folder: String,
    /// Where the last page stopped (`<uidvalidity>:<uid>`), or none for the newest.
    pub cursor: Option<String>,
    /// How many messages at most (25 by default, 100 at most).
    pub limit: Option<usize>,
}

/// The `email-account.provider.read` query: the provider of an address and its steps.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProviderQuery {
    /// The email address.
    pub address: String,
}
