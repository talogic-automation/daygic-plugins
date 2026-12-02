//! Answers a free/busy query. Nothing is kept.

use chrono_tz::Tz;
use daygic_plugin_contract::capabilities::CalendarFreebusyRead;
use daygic_plugin_sdk::http::HttpSend;
use daygic_plugin_sdk::world::ActionError;
use serde_json::json;

use super::calendar_choice_policy::calendar_of;
use super::event_payload_validator::query_times;
use super::event_times_algorithm::window;
use crate::integrations::google_calendar_api::CalendarApi;

/// The times the person is busy in the query's window.
///
/// # Parameters
///
/// - `http`: sends the request.
/// - `query`: the payload.
/// - `default_calendar`: the default calendar setting.
/// - `zone`: the person's time zone.
///
/// # Returns
///
/// `{"busy": [{"start", "end"}]}` as JSON text.
///
/// # Errors
///
/// Returns an [`ActionError`] as the Outbox reads it.
pub fn read_free_busy(
    http: &impl HttpSend,
    query: &CalendarFreebusyRead,
    default_calendar: Option<&str>,
    zone: Tz,
) -> Result<String, ActionError> {
    let (start, end) = query_times(query)
        .and_then(|(start, end)| window(start, end, zone))
        .ok_or_else(|| ActionError::Permanent("the window is not a local time".into()))?;
    let calendar = calendar_of(query.calendar_id.as_deref(), default_calendar);
    let busy = CalendarApi::new(http).busy(&calendar, &start, &end)?;
    Ok(json!({ "busy": busy }).to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use daygic_plugin_sdk::testing::FakeHttp;

    #[test]
    fn answers_with_each_busy_period() {
        let google = FakeHttp::new(vec![(
            200,
            json!({ "calendars": { "primary": { "busy": [{ "start": "s", "end": "e" }] } } }),
        )]);
        let query = serde_json::from_value(
            json!({ "start": "2026-07-01T09:00", "end": "2026-07-01T17:00" }),
        )
        .unwrap();
        assert_eq!(
            read_free_busy(&google, &query, None, chrono_tz::Europe::London).unwrap(),
            json!({ "busy": [{ "start": "s", "end": "e" }] }).to_string()
        );
        assert_eq!(
            google.sent()[0].body,
            Some(json!({
                "timeMin": "2026-07-01T09:00:00+01:00",
                "timeMax": "2026-07-01T17:00:00+01:00",
                "items": [{ "id": "primary" }]
            }))
        );
    }
}
