//! Changes to files in Google Drive, only as Outbox actions: save a new text file, change a
//! text file, move, share (no email) and the bin. Never delete. Each has a clear preview and
//! an undo.

mod drive_handler;
mod file_action_model;
mod file_payload_validator;
mod file_preview_mapper;
mod folder_choice_policy;
mod line_diff_algorithm;
mod preview_file_action_use_case;
mod run_file_action_use_case;
mod undo_file_action_use_case;

pub use drive_handler::GoogleDrivePlugin;
