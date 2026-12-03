//! Which IMAP server the plugin reaches for an address: a known provider's server from the
//! manifest's sockets, or, for an address on the person's own domain, the server they typed in
//! the settings (the `{server}:993` socket).

use crate::integrations::imap::provider_for;

/// The port of the server typed in the settings: IMAP with TLS from the start.
pub const SETTING_PORT: u16 = 993;

/// The server for `address`.
///
/// # Parameters
///
/// - `address`: the email address.
/// - `known`: the fixed `host:port` pairs in the manifest's `sockets`.
/// - `server`: the IMAP server the person typed in the settings, if any.
///
/// # Returns
///
/// The host and port to connect to.
///
/// # Errors
///
/// Returns, in words, why no server can be reached.
pub fn server_of(
    address: &str,
    known: &[&str],
    server: Option<&str>,
) -> Result<(String, u16), String> {
    let provider = provider_for(address).ok_or("the address has no domain")?;
    if !provider.supported {
        return Err(format!(
            "{} needs its own sign-in, which comes later",
            provider.name
        ));
    }
    if known.contains(&format!("{}:{}", provider.host, provider.port).as_str()) {
        return Ok((provider.host, provider.port));
    }
    match server {
        Some(server) => Ok((server.to_string(), SETTING_PORT)),
        None => Err(format!(
            "{} is not a server the plugin knows: type your IMAP server in the plugin's settings",
            provider.host
        )),
    }
}

/// The server in the settings: trimmed, in lower case, and only when it is a host name.
///
/// # Parameters
///
/// - `settings`: the plugin settings as JSON.
///
/// # Returns
///
/// The server, or `None`.
pub fn server_setting(settings: &str) -> Option<String> {
    let settings: serde_json::Value = serde_json::from_str(settings).ok()?;
    let server = settings["server"].as_str()?.trim().to_lowercase();
    let host_name = !server.is_empty()
        && server.len() <= 253
        && server
            .chars()
            .all(|letter| letter.is_ascii_alphanumeric() || letter == '.' || letter == '-');
    host_name.then_some(server)
}

#[cfg(test)]
mod tests {
    use super::*;

    const KNOWN: [&str; 1] = ["imap.gmail.com:993"];

    #[test]
    fn a_known_provider_uses_its_server_and_an_own_domain_the_setting() {
        assert_eq!(
            server_of("ed@gmail.com", &KNOWN, Some("mail.example.test")),
            Ok(("imap.gmail.com".to_string(), 993))
        );
        assert_eq!(
            server_of("ed@example.test", &KNOWN, Some("mail.example.test")),
            Ok(("mail.example.test".to_string(), 993))
        );
        assert!(server_of("ed@example.test", &KNOWN, None)
            .unwrap_err()
            .contains("type your IMAP server"));
        assert!(server_of("ed@outlook.com", &KNOWN, Some("x"))
            .unwrap_err()
            .contains("own sign-in"));
    }

    #[test]
    fn the_setting_must_be_a_host_name() {
        assert_eq!(
            server_setting(r#"{"server":" Mail.Example.test "}"#).as_deref(),
            Some("mail.example.test")
        );
        assert_eq!(server_setting(r#"{"server":"evil.test:25"}"#), None);
        assert_eq!(server_setting(r#"{"server":""}"#), None);
        assert_eq!(server_setting("{}"), None);
    }
}
