//! Reads one page of the Inbox or the Sent folder, read only, newest first.

use std::io::{Read, Write};

use daygic_plugin_sdk::world::ActionError;
use serde_json::json;

use super::mail_credential_contract::{MailCredential, MailQuery};
use crate::integrations::imap::{read_page, sent_folder, ImapError, ImapSession};

/// The page size when the query gives none.
const DEFAULT_LIMIT: usize = 25;

/// The largest page.
const MAX_LIMIT: usize = 100;

fn failure(error: ImapError) -> ActionError {
    match error {
        ImapError::Connection(why) => ActionError::Retryable(why),
        ImapError::Login(why) | ImapError::Refused(why) => ActionError::Permanent(why),
    }
}

/// One page of a folder: each message's header fields and its own words. The folder opens
/// with EXAMINE and messages are fetched with BODY.PEEK, so nothing in the mailbox changes.
///
/// # Parameters
///
/// - `open`: opens a session to the person's server.
/// - `credential`: the address and app password.
/// - `query`: the folder (`inbox` or `sent`), the cursor and the page size.
///
/// # Returns
///
/// `{"folder", "messages": [...], "nextCursor"}` as JSON text. Without a Sent folder the
/// folder is `null` and the page is empty.
///
/// # Errors
///
/// Returns an [`ActionError`]: retryable when the server cannot be reached, permanent when it
/// refuses the login or a command.
pub fn read_mail<S: Read + Write>(
    open: impl FnOnce() -> Result<ImapSession<S>, ImapError>,
    credential: &MailCredential,
    query: &MailQuery,
) -> Result<String, ActionError> {
    let mut session = open().map_err(failure)?;
    session
        .login(credential.username.trim(), &credential.password)
        .map_err(failure)?;
    let folder = match query.folder.as_str() {
        "inbox" => Some("INBOX".to_string()),
        "sent" => sent_folder(&session.folders().map_err(failure)?),
        other => {
            return Err(ActionError::Permanent(format!(
                "{other} is not a folder the plugin reads (inbox, sent)"
            )))
        }
    };
    let Some(name) = folder else {
        session.logout();
        return Ok(json!({ "folder": null, "messages": [], "nextCursor": null }).to_string());
    };
    let opened = session.examine(&name).map_err(failure)?;
    let uids = session.uids().map_err(failure)?;
    let limit = query.limit.unwrap_or(DEFAULT_LIMIT).clamp(1, MAX_LIMIT);
    let page =
        read_page(&mut session, &opened, &uids, query.cursor.as_deref(), limit).map_err(failure)?;
    session.logout();
    Ok(json!({
        "folder": name,
        "messages": page.headers,
        "nextCursor": page.next_cursor,
    })
    .to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::integrations::imap::FakeServer;
    use serde_json::Value;

    fn credential() -> MailCredential {
        MailCredential {
            username: "ed@example.test".into(),
            password: "app-password".into(),
        }
    }

    #[test]
    fn without_a_sent_folder_the_page_is_empty() {
        let server = FakeServer::new(&[
            "{tag} OK logged in\r\n",
            "* LIST (\\HasNoChildren) \"/\" \"INBOX\"\r\n{tag} OK done\r\n",
            "{tag} OK bye\r\n",
        ]);
        let query = MailQuery {
            folder: "sent".into(),
            ..MailQuery::default()
        };
        let page: Value = serde_json::from_str(
            &read_mail(|| ImapSession::start(server), &credential(), &query).unwrap(),
        )
        .unwrap();
        assert_eq!(page["folder"], Value::Null);
        assert_eq!(page["messages"], json!([]));
    }

    #[test]
    fn a_refused_login_is_permanent_and_an_unknown_folder_is_refused() {
        let refused = FakeServer::new(&["{tag} NO [AUTHENTICATIONFAILED] Invalid credentials\r\n"]);
        let query = MailQuery {
            folder: "inbox".into(),
            ..MailQuery::default()
        };
        assert!(matches!(
            read_mail(|| ImapSession::start(refused), &credential(), &query),
            Err(ActionError::Permanent(_))
        ));
        let other = FakeServer::new(&["{tag} OK logged in\r\n"]);
        let spam = MailQuery {
            folder: "spam".into(),
            ..MailQuery::default()
        };
        assert!(
            read_mail(|| ImapSession::start(other), &credential(), &spam)
                .unwrap_err()
                .eq(&ActionError::Permanent(
                    "spam is not a folder the plugin reads (inbox, sent)".into()
                ))
        );
    }
}
