//! The bindings of the `daygic-plugin` WIT world: the types, the host calls and the trait a
//! plugin implements.

pub mod plugin_world_contract;

pub use plugin_world_contract::daygic::plugin::host;
pub use plugin_world_contract::daygic::plugin::types::{
    ActionError, ActionPreview, ActionRequest, DiffLine, Executed, FieldRow,
};
pub use plugin_world_contract::export_plugin;
pub use plugin_world_contract::exports::daygic::plugin::plugin::Guest;
