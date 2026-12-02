//! The Google Tasks shapes the plugin reads.

use serde::Serialize;

/// A task list, for the default list setting.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct TaskList {
    /// The list id.
    pub id: String,
    /// Its title.
    pub title: String,
}

/// A task Google keeps.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Task {
    /// The task id.
    pub id: String,
    /// A link to it in Google Tasks.
    pub link: Option<String>,
}
