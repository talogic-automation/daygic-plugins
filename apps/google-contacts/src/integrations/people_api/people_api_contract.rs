//! The People API shapes the plugin reads.

/// One contact a search found. It is shown to the person and never kept.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Person {
    /// Its resource name, as `people/c1`.
    pub resource_name: Option<String>,
    /// Its name.
    pub name: String,
    /// Its email addresses.
    pub emails: Vec<String>,
    /// The idempotency key in its client data, when daygic added it.
    pub daygic_key: Option<String>,
}
