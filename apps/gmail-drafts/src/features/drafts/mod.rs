//! Email drafts in Gmail: save (never send), find a retry's draft by its key, undo, preview.

mod create_draft_use_case;
mod draft_message_mapper;
mod draft_payload_validator;
mod draft_preview_mapper;
mod drafts_handler;
mod undo_draft_use_case;

pub use drafts_handler::GmailDraftsPlugin;
