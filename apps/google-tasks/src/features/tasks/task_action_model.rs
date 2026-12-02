//! A Google Tasks action, read from its capability and payload.

use daygic_plugin_contract::capabilities::{TasksComplete, TasksCreate};

/// What the plugin was asked to do.
#[derive(Debug, Clone)]
pub enum TaskAction {
    /// `tasks.create`.
    Create(TasksCreate),
    /// `tasks.complete`.
    Complete(TasksComplete),
}
