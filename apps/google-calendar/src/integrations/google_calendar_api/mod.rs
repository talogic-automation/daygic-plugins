//! The Google Calendar API (`www.googleapis.com/calendar/v3`): events and free/busy times.

mod google_calendar_api_client;
mod google_calendar_api_contract;

pub use google_calendar_api_client::{CalendarApi, KEY_PROPERTY};
