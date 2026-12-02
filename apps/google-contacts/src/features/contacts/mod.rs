//! Google Contacts: look up at action time (nothing kept) and, when the person turns it on,
//! add a contact, once, with undo.

mod contact_body_mapper;
mod contact_payload_validator;
mod contact_preview_mapper;
mod contacts_handler;
mod create_contact_use_case;
mod lookup_contacts_use_case;
mod undo_contact_use_case;

pub use contacts_handler::GoogleContactsPlugin;
