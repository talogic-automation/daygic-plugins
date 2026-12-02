//! Checks that the address and app password sign in, when the person turns the plugin on.

use std::io::{Read, Write};

use super::mail_credential_contract::MailCredential;
use crate::integrations::imap::{ImapError, ImapSession};

/// Signs in and out again, changing nothing.
///
/// # Parameters
///
/// - `open`: opens a session to the person's server.
/// - `credential`: the address and app password.
///
/// # Errors
///
/// Returns, in words the person can act on, why the login failed.
pub fn check_login<S: Read + Write>(
    open: impl FnOnce() -> Result<ImapSession<S>, ImapError>,
    credential: &MailCredential,
) -> Result<(), String> {
    let mut session = open().map_err(|error| error.to_string())?;
    session
        .login(credential.username.trim(), &credential.password)
        .map_err(|error| error.to_string())?;
    session.logout();
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::integrations::imap::FakeServer;

    fn credential() -> MailCredential {
        MailCredential {
            username: "ed@example.test".into(),
            password: "app-password".into(),
        }
    }

    #[test]
    fn a_good_login_signs_out_again() {
        let server = FakeServer::new(&["{tag} OK logged in\r\n", "{tag} OK bye\r\n"]);
        assert_eq!(
            check_login(|| ImapSession::start(server), &credential()),
            Ok(())
        );
    }

    #[test]
    fn a_refused_login_says_what_to_do() {
        let server = FakeServer::new(&[
            "{tag} NO [AUTHENTICATIONFAILED] Application-specific password required\r\n",
        ]);
        let why = check_login(|| ImapSession::start(server), &credential()).unwrap_err();
        assert!(why.contains("app password"), "{why}");
    }
}
