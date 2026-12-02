//! The host's calls into the plugin. It has no Outbox actions: it only reads.

use daygic_plugin_sdk::world::{host, ActionError, ActionPreview, ActionRequest, Executed, Guest};
use serde::de::DeserializeOwned;

use super::check_login_use_case::check_login;
use super::mail_credential_contract::{MailCredential, MailQuery};
use super::read_mail_use_case::read_mail;
use super::read_provider_use_case::read_provider;
use crate::integrations::imap::{connect, provider_for};

/// The mail page query.
const MAIL_READ: &str = "email-account.mail.read";

/// The provider query.
const PROVIDER_READ: &str = "email-account.provider.read";

/// The servers in the manifest's `sockets`, which the host allows.
const SERVERS: [&str; 5] = [
    "imap.gmail.com:993",
    "imap.mail.me.com:993",
    "imap.mail.yahoo.com:993",
    "imap.fastmail.com:993",
    "outlook.office365.com:993",
];

fn credential() -> Result<MailCredential, String> {
    let text = host::credential()
        .ok_or("the host gave no credential: the manifest must expose it to the plugin")?;
    serde_json::from_str(&text).map_err(|error| format!("the credential is not valid: {error}"))
}

fn server_of(address: &str) -> Result<(String, u16), String> {
    let provider = provider_for(address).ok_or("the address has no domain")?;
    if !provider.supported {
        return Err(format!(
            "{} needs its own sign-in, which comes later",
            provider.name
        ));
    }
    if !SERVERS.contains(&format!("{}:{}", provider.host, provider.port).as_str()) {
        return Err(format!(
            "{} is not one of the servers this plugin may reach yet",
            provider.host
        ));
    }
    Ok((provider.host, provider.port))
}

fn query_of<T: DeserializeOwned>(capability: &str, input_json: &str) -> Result<T, ActionError> {
    serde_json::from_str(input_json).map_err(|error| {
        ActionError::Permanent(format!("the {capability} payload is not valid: {error}"))
    })
}

/// The email account plugin.
pub struct EmailAccountPlugin;

impl Guest for EmailAccountPlugin {
    fn connect() -> Result<(), String> {
        let credential = credential()?;
        let (host, port) = server_of(&credential.username)?;
        check_login(|| connect(&host, port), &credential)
    }

    fn disconnect() -> Result<(), String> {
        Ok(())
    }

    fn validate(action: ActionRequest) -> Result<(), String> {
        Err(format!(
            "the email account only reads; it cannot do {}",
            action.capability
        ))
    }

    fn preview(action: ActionRequest) -> Result<ActionPreview, String> {
        Err(format!(
            "the email account only reads; it cannot do {}",
            action.capability
        ))
    }

    fn execute(action: ActionRequest, _idempotency_key: String) -> Result<Executed, ActionError> {
        Err(ActionError::Permanent(format!(
            "the email account only reads; it cannot do {}",
            action.capability
        )))
    }

    fn undo(_action: ActionRequest, _external_id: String) -> Result<(), String> {
        Err("the email account only reads; there is nothing to undo".into())
    }

    fn query(capability: String, input_json: String) -> Result<String, ActionError> {
        match capability.as_str() {
            MAIL_READ => {
                let query: MailQuery = query_of(&capability, &input_json)?;
                let credential = credential().map_err(ActionError::Permanent)?;
                let (host, port) =
                    server_of(&credential.username).map_err(ActionError::Permanent)?;
                read_mail(|| connect(&host, port), &credential, &query)
            }
            PROVIDER_READ => read_provider(&query_of(&capability, &input_json)?, &SERVERS),
            other => Err(ActionError::Permanent(format!(
                "the email account cannot answer {other}"
            ))),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use daygic_plugin_contract::manifest::{validate_manifest, PluginManifest};
    use serde_json::json;

    #[test]
    fn the_manifest_reads_the_credential_and_lists_each_server() {
        let manifest_json = serde_json::from_str(include_str!("../../../plugin.json")).unwrap();
        let manifest: PluginManifest = validate_manifest(&manifest_json).unwrap();
        assert_eq!(manifest.version.as_str(), env!("CARGO_PKG_VERSION"));
        let capabilities: Vec<&str> = manifest.capabilities.iter().map(|c| c.as_str()).collect();
        assert_eq!(capabilities, [MAIL_READ, PROVIDER_READ]);
        assert!(manifest.network_hosts.is_empty(), "no HTTP at all");
        let sockets: Vec<&str> = manifest.sockets.iter().map(|s| s.as_str()).collect();
        assert_eq!(sockets, SERVERS);
        let auth = serde_json::to_value(&manifest.auth).unwrap();
        assert_eq!(auth["kind"], json!("basic"));
        assert_eq!(
            auth["expose_to_plugin"],
            json!(true),
            "IMAP carries the password"
        );
    }

    #[test]
    fn only_known_servers_are_reached() {
        assert_eq!(
            server_of("ed@gmail.com"),
            Ok(("imap.gmail.com".to_string(), 993))
        );
        assert!(server_of("ed@example.test")
            .unwrap_err()
            .contains("not one of the servers"));
        assert!(server_of("ed@outlook.com")
            .unwrap_err()
            .contains("own sign-in"));
    }
}
