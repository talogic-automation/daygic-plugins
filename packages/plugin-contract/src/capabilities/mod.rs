//! The standard capabilities: their JSON Schemas, and the payload types generated from them.

mod capability_schemas_contract;
mod tasks_complete_contract;
mod tasks_create_contract;

pub use capability_schemas_contract::{schema_of, STANDARD_CAPABILITIES};
pub use tasks_complete_contract::TasksComplete;
pub use tasks_create_contract::TasksCreate;
