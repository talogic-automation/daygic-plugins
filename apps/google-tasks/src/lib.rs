//! The Google Tasks plugin for daygic (ADR 0015 and ADR 0037 in daygic): `tasks.create` and
//! `tasks.complete` in the person's Google Tasks, and `google-tasks.lists.read` for the default
//! list setting. The host signs in with Google and adds the token to each request. A marker in
//! each task's notes keeps a retry from making a second task.

mod features;
mod integrations;

use features::GoogleTasksPlugin;

daygic_plugin_sdk::world::export_plugin!(GoogleTasksPlugin);
