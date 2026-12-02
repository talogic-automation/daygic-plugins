//! Says which provider an address belongs to, and how to make its app password.

use daygic_plugin_sdk::world::ActionError;
use serde_json::json;

use super::mail_credential_contract::ProviderQuery;
use crate::integrations::imap::provider_for;

/// The provider of an address: its IMAP server, whether the plugin can reach it, and the steps
/// to make an app password.
///
/// # Parameters
///
/// - `query`: the address.
/// - `allowed`: the `host:port` pairs in the manifest's `sockets`.
///
/// # Returns
///
/// `{"provider": {...}, "allowed": bool}` as JSON text; the provider is `null` for an address
/// without a domain.
///
/// # Errors
///
/// None today; the result type matches the other queries.
pub fn read_provider(query: &ProviderQuery, allowed: &[&str]) -> Result<String, ActionError> {
    let provider = provider_for(&query.address);
    let reachable = provider.as_ref().is_some_and(|provider| {
        allowed.contains(&format!("{}:{}", provider.host, provider.port).as_str())
    });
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
            )
            .unwrap(),
        )
        .unwrap();
        assert_eq!(custom["provider"]["host"], json!("imap.example.test"));
        assert_eq!(custom["allowed"], json!(false));
    }
}
