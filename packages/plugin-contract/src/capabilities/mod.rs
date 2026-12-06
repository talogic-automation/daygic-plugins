//! The standard capabilities: their JSON Schemas, their owners, and the payload types generated
//! from them.

mod calendar_event_create_contract;
mod calendar_freebusy_read_contract;
mod capability_owner_contract;
mod capability_schemas_contract;
mod contacts_create_contract;
mod contacts_lookup_contract;
mod drive_file_create_contract;
mod drive_file_move_contract;
mod drive_file_share_contract;
mod drive_file_trash_contract;
mod drive_file_update_contract;
mod drive_read_contract;
mod drive_search_contract;
mod email_draft_create_contract;
mod tasks_complete_contract;
mod tasks_create_contract;

pub use calendar_event_create_contract::CalendarEventCreate;
pub use calendar_freebusy_read_contract::CalendarFreebusyRead;
pub use capability_owner_contract::{own_capability_owner, standard_owner, CapabilityOwner};
pub use capability_schemas_contract::{schema_of, STANDARD_CAPABILITIES};
pub use contacts_create_contract::ContactsCreate;
pub use contacts_lookup_contract::ContactsLookup;
pub use drive_file_create_contract::DriveFileCreate;
pub use drive_file_move_contract::DriveFileMove;
pub use drive_file_share_contract::DriveFileShare;
pub use drive_file_trash_contract::DriveFileTrash;
pub use drive_file_update_contract::DriveFileUpdate;
pub use drive_read_contract::DriveRead;
pub use drive_search_contract::DriveSearch;
pub use email_draft_create_contract::EmailDraftCreate;
pub use tasks_complete_contract::TasksComplete;
pub use tasks_create_contract::TasksCreate;
