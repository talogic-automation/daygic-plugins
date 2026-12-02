//! The Google Calendar shapes the plugin reads.

use serde::Serialize;

/// An event Google keeps.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Event {
    /// The event id.
    pub id: String,
    /// A link to it in Google Calendar.
    pub link: Option<String>,
}

/// A time the person is busy, as RFC 3339 times.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct BusyPeriod {
    /// When it starts.
    pub start: String,
    /// When it ends.
    pub end: String,
}
