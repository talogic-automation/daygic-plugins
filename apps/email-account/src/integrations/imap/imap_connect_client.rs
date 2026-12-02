//! Connects to an IMAP server through a TLS connection the host opens.

use daygic_plugin_sdk::tls::{connect_tls, HostTlsStream};

use super::imap_session_client::{ImapError, ImapSession};

/// Connects to an IMAP server with TLS from the start (port 993) and reads its greeting. The
/// host checks the certificate and allows only the manifest's `sockets`.
///
/// # Parameters
///
/// - `host`: the server's name.
/// - `port`: its port.
///
/// # Returns
///
/// A session, before the login.
///
/// # Errors
///
/// [`ImapError::Connection`] with a plain message when the server cannot be reached, is not
/// in the plugin's servers, or its certificate is not valid for `host`.
pub fn connect(host: &str, port: u16) -> Result<ImapSession<HostTlsStream>, ImapError> {
    let stream = connect_tls(host, port).map_err(|error| {
        ImapError::Connection(format!("{host}:{port} cannot be reached: {error}"))
    })?;
    ImapSession::start(stream)
}
