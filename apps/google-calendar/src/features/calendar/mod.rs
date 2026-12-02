//! Events in Google Calendar: add (never inviting anyone), undo, preview with a clash warning,
//! and free/busy reads.

mod calendar_choice_policy;
mod calendar_handler;
mod create_event_use_case;
mod event_body_mapper;
mod event_payload_validator;
mod event_preview_mapper;
mod event_times_algorithm;
mod preview_event_use_case;
mod read_free_busy_use_case;
mod undo_event_use_case;

pub use calendar_handler::GoogleCalendarPlugin;
