//! The Gmail shapes the plugin reads.

/// A draft Gmail keeps.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Draft {
    /// The draft id.
    pub id: String,
    /// The id of the draft's message, for the link.
    pub message_id: Option<String>,
}

impl Draft {
    /// A link that opens the draft in Gmail.
    ///
    /// # Returns
    ///
    /// The link, when Gmail gave the message id.
    pub fn link(&self) -> Option<String> {
        self.message_id
            .as_ref()
            .map(|id| format!("https://mail.google.com/mail/u/0/#drafts?compose={id}"))
    }
}
