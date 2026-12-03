//! Says which provider an address belongs to, and how to make its app password.

use daygic_plugin_sdk::world::ActionError;
use serde_json::json;

use super::choose_server_use_case::SETTING_PORT;
use super::mail_credential_contract::ProviderQuery;
use crate::integrations::imap::provider_for;

/// The provider of an address: its IMAP server, whether the plugin can reach it, and the steps
/// to make an app password.
///
/// # Parameters
///
/// - `query`: the address.
/// - `allowed`: the fixed `host:port` pairs in the manifest's `sockets`.
/// - `server`: the IMAP server the person typed in the settings, for an address on their own
///   domain.
///
/// # Returns
///
/// `{"provider": {...}, "allowed": bool}` as JSON text; the provider is `null` for an address
/// without a domain.
///
/// # Errors
///
/// None today; the result type matches the other queries.
pub fn read_provider(
    query: &ProviderQuery,
    allowed: &[&str],
    server: Option<&str>,
) -> Result<String, ActionError> {
    let mut provider = provider_for(&query.address);
    let mut reachable = provider.as_ref().is_some_and(|provider| {
        allowed.contains(&format!("{}:{}", provider.host, provider.port).as_str())
    });
    if let (Some(found), Some(server)) = (provider.as_mut(), server) {
        if !reachable && found.supported {
            found.host = server.to_string();
            found.port = SETTING_PORT;
            reachable = true;
        }
    }
    Ok(json!({ "provider": provider, "allowed": reachable }).to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::Value;

    #[test]
    fn a_known_provider_is_allowed_and_a_custom_domain_is_not_yet() {
        let allowed = ["imap.gmail.com:993"];
        let gmail: Value = serde_json::from_str(
            &read_provider(
                &ProviderQuery {
                    address: "ed@gmail.com".into(),
                },
                &allowed,
                None,
            )
            .unwrap(),
        )
        .unwrap();
        assert_eq!(gmail["provider"]["id"], json!("gmail"));
        assert_eq!(gmail["allowed"], json!(true));
        let custom: Value = serde_json::from_str(
            &read_provider(
                &ProviderQuery {
                    address: "ed@example.test".into(),
                },
                &allowed,
                None,
            )
            .unwrap(),
        )
        .unwrap();
        assert_eq!(custom["provider"]["host"], json!("imap.example.test"));
        assert_eq!(custom["allowed"], json!(false));
    }

    #[test]
    fn an_own_domain_is_allowed_with_the_server_in_the_settings() {
        let custom: Value = serde_json::from_str(
            &read_provider(
                &ProviderQuery {
                    address: "ed@example.test".into(),
                },
                &["imap.gmail.com:993"],
                Some("mail.example.test"),
            )
            .unwrap(),
        )
        .unwrap();
        assert_eq!(custom["provider"]["host"], json!("mail.example.test"));
        assert_eq!(custom["provider"]["port"], json!(993));
        assert_eq!(custom["allowed"], json!(true));
    }
}
