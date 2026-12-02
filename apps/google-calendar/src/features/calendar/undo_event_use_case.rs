//! Takes back an event the plugin made.

use daygic_plugin_sdk::http::HttpSend;
use daygic_plugin_sdk::world::ActionError;

use crate::integrations::google_calendar_api::CalendarApi;

/// Deletes the event, telling no guest.
///
/// # Parameters
///
/// - `http`: sends the request.
/// - `external_id`: what the action made, as `calendar/event`.
///
/// # Errors
///
/// Returns an [`ActionError`] as the Outbox reads it.
pub fn undo_event(http: &impl HttpSend, external_id: &str) -> Result<(), ActionError> {
    let (calendar, event) = external_id
        .rsplit_once('/')
        .unwrap_or(("primary", external_id));
    CalendarApi::new(http).delete(calendar, event)
}

#[cfg(test)]
mod tests {
    use super::*;
    use daygic_plugin_sdk::http::HttpMethod;
    use daygic_plugin_sdk::testing::FakeHttp;
    use serde_json::Value;

    #[test]
    fn undo_deletes_without_telling_guests() {
        let google = FakeHttp::new(vec![(204, Value::Null)]);
        undo_event(&google, "work@group.calendar.google.com/E1").unwrap();
        let sent = google.sent();
        assert_eq!(sent[0].method, HttpMethod::Delete);
        assert!(sent[0].url.ends_with(
            "/calendar/v3/calendars/work%40group.calendar.google.com/events/E1?sendUpdates=none"
        ));
    }
}
