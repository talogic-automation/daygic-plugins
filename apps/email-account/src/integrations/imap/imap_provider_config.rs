use serde::Serialize;

/// An email provider daygic knows, with its IMAP server and the steps to make an app password
/// (ADR 0024).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ImapProvider {
    /// Its id: `gmail`, `icloud`, `yahoo`, `fastmail`, `microsoft` or `custom`.
    pub id: &'static str,
    /// Its name on the screens.
    pub name: &'static str,
    /// The IMAP server, or a guess (`imap.<domain>`) for a custom domain.
    pub host: String,
    /// The IMAP port, with TLS from the start.
    pub port: u16,
    /// The page where the person makes an app password, if the provider has one.
    pub app_password_url: Option<&'static str>,
    /// The steps to follow, in order.
    pub steps: &'static [&'static str],
    /// Whether daygic can sign in to it now. Microsoft needs its own sign-in first.
    pub supported: bool,
}

/// One known provider: its domains, then the rest.
struct Known {
    domains: &'static [&'static str],
    id: &'static str,
    name: &'static str,
    host: &'static str,
    app_password_url: Option<&'static str>,
    steps: &'static [&'static str],
    supported: bool,
}

const IMAPS: u16 = 993;

const KNOWN: [Known; 5] = [
    Known {
        domains: &["gmail.com", "googlemail.com"],
        id: "gmail",
        name: "Gmail",
        host: "imap.gmail.com",
        app_password_url: Some("https://myaccount.google.com/apppasswords"),
        steps: &[
            "Turn on 2-Step Verification in your Google Account, if it is off.",
            "Open App passwords, type \"daygic\" as the name and press Create.",
            "Copy the 16-letter password, and paste it below.",
        ],
        supported: true,
    },
    Known {
        domains: &["icloud.com", "me.com", "mac.com"],
        id: "icloud",
        name: "iCloud Mail",
        host: "imap.mail.me.com",
        app_password_url: Some("https://account.apple.com/account/manage"),
        steps: &[
            "Sign in to your Apple Account and open Sign-In and Security.",
            "Choose App-Specific Passwords, add one named \"daygic\".",
            "Copy the password, and paste it below.",
        ],
        supported: true,
    },
    Known {
        domains: &["yahoo.com", "yahoo.co.uk", "yahoo.com.br", "ymail.com"],
        id: "yahoo",
        name: "Yahoo Mail",
        host: "imap.mail.yahoo.com",
        app_password_url: Some("https://login.yahoo.com/account/security"),
        steps: &[
            "Open Account Security in your Yahoo account.",
            "Choose Generate app password, name it \"daygic\".",
            "Copy the password, and paste it below.",
        ],
        supported: true,
    },
    Known {
        domains: &["fastmail.com", "fastmail.fm"],
        id: "fastmail",
        name: "Fastmail",
        host: "imap.fastmail.com",
        app_password_url: Some("https://app.fastmail.com/settings/security/apps"),
        steps: &[
            "Open Settings, then Privacy & Security, then Manage app passwords.",
            "Make a new app password for IMAP, named \"daygic\".",
            "Copy the password, and paste it below.",
        ],
        supported: true,
    },
    Known {
        domains: &["outlook.com", "hotmail.com", "live.com", "msn.com"],
        id: "microsoft",
        name: "Outlook.com",
        host: "outlook.office365.com",
        app_password_url: None,
        steps: &["Microsoft accounts need a Microsoft sign-in, which comes in a later version of daygic."],
        supported: false,
    },
];

const CUSTOM_STEPS: &[&str] = &[
    "Check the IMAP server and port with your email provider; daygic guessed them from your address.",
    "If your provider has app passwords, make one named \"daygic\"; otherwise use your email password.",
    "Paste the password below.",
];

/// The provider of an email address, recognised from its domain. An unknown domain is a custom
/// provider with the server guessed as `imap.<domain>`, which the person can change.
///
/// # Arguments
///
/// * `address` - the email address.
///
/// # Returns
///
/// The provider, or `None` when the address has no domain.
pub fn provider_for(address: &str) -> Option<ImapProvider> {
    let domain = address.trim().rsplit_once('@')?.1.to_lowercase();
    if domain.is_empty() || !domain.contains('.') {
        return None;
    }
    let provider = match KNOWN
        .iter()
        .find(|known| known.domains.contains(&domain.as_str()))
    {
        Some(known) => ImapProvider {
            id: known.id,
            name: known.name,
            host: known.host.to_string(),
            port: IMAPS,
            app_password_url: known.app_password_url,
            steps: known.steps,
            supported: known.supported,
        },
        None => ImapProvider {
            id: "custom",
            name: "Your email provider",
            host: format!("imap.{domain}"),
            port: IMAPS,
            app_password_url: None,
            steps: CUSTOM_STEPS,
            supported: true,
        },
    };
    Some(provider)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn known_providers_are_recognised_by_their_domain() {
        let gmail = provider_for(" Someone@GMAIL.com ").unwrap();
        assert_eq!(
            (gmail.id, gmail.host.as_str(), gmail.port),
            ("gmail", "imap.gmail.com", 993)
        );
        assert!(gmail.app_password_url.is_some() && gmail.supported);
        assert_eq!(provider_for("a@me.com").unwrap().id, "icloud");
        assert_eq!(provider_for("a@yahoo.com.br").unwrap().id, "yahoo");
        let outlook = provider_for("a@hotmail.com").unwrap();
        assert!(!outlook.supported, "Microsoft needs its own sign-in first");
    }

    #[test]
    fn a_custom_domain_gets_a_guessed_server_and_a_bad_address_none() {
        let custom = provider_for("me@example.org").unwrap();
        assert_eq!(
            (custom.id, custom.host.as_str()),
            ("custom", "imap.example.org")
        );
        assert_eq!(provider_for("no-domain"), None);
        assert_eq!(provider_for("me@localhost"), None);
    }
}
