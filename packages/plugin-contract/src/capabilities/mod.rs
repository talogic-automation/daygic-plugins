//! The standard capabilities: their JSON Schemas, and the payload types generated from them.

mod calendar_event_create_contract;
mod calendar_freebusy_read_contract;
mod capability_schemas_contract;
mod contacts_create_contract;
mod contacts_lookup_contract;
mod email_draft_create_contract;
mod tasks_complete_contract;
mod tasks_create_contract;

pub use calendar_event_create_contract::CalendarEventCreate;
pub use calendar_freebusy_read_contract::CalendarFreebusyRead;
pub use capability_schemas_contract::{schema_of, STANDARD_CAPABILITIES};
pub use contacts_create_contract::ContactsCreate;
pub use contacts_lookup_contract::ContactsLookup;
pub use email_draft_create_contract::EmailDraftCreate;
pub use tasks_complete_contract::TasksComplete;
pub use tasks_create_contract::TasksCreate;
