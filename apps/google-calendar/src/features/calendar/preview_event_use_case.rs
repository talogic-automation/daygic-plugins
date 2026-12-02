//! Builds the preview of an event, with a clash warning when Google can be asked.

use chrono_tz::Tz;
use daygic_plugin_contract::capabilities::CalendarEventCreate;
use daygic_plugin_sdk::http::HttpSend;
use daygic_plugin_sdk::world::ActionPreview;

use super::calendar_choice_policy::calendar_of;
use super::event_payload_validator::event_times;
use super::event_preview_mapper::preview;
use super::event_times_algorithm::window;
use crate::integrations::google_calendar_api::CalendarApi;

/// The preview of an event. The clash warning needs Google; without it the preview still shows
/// the rest.
///
/// # Parameters
///
/// - `http`: sends the free/busy request.
/// - `event`: the payload.
/// - `default_calendar`: the default calendar setting.
/// - `zone`: the person's time zone.
///
/// # Returns
///
/// The preview.
pub fn preview_event(
    http: &impl HttpSend,
    event: &CalendarEventCreate,
    default_calendar: Option<&str>,
    zone: Tz,
) -> ActionPreview {
    let calendar = calendar_of(event.calendar_id.as_deref(), default_calendar);
    let times = event_times(event);
    let busy = times
        .and_then(|(start, end)| window(start, end, zone))
        .and_then(|(start, end)| CalendarApi::new(http).busy(&calendar, &start, &end).ok())
        .map(|periods| periods.len());
    preview(event, times, zone.name(), &calendar, busy)
}

#[cfg(test)]
mod tests {
    use super::*;
    use daygic_plugin_sdk::testing::FakeHttp;
    use serde_json::json;

    fn call() -> CalendarEventCreate {
        serde_json::from_value(json!({ "title": "Call with Dave", "start": "2026-12-04T15:00" }))
            .unwrap()
    }

    #[test]
    fn the_preview_warns_of_a_clash() {
        let google = FakeHttp::new(vec![(
            200,
            json!({ "calendars": { "primary": { "busy": [{ "start": "a", "end": "b" }] } } }),
        )]);
        let shown = preview_event(&google, &call(), None, chrono_tz::Europe::London);
        assert_eq!(shown.warnings, ["Clash: you are busy then (1 event)"]);
        assert!(google.sent()[0].url.ends_with("/calendar/v3/freeBusy"));
    }

    #[test]
    fn the_preview_still_works_offline() {
        let shown = preview_event(
            &FakeHttp::new(vec![]),
            &call(),
            None,
            chrono_tz::Europe::London,
        );
        assert!(shown
            .title
            .starts_with("Add to Google Calendar: Call with Dave, Fri 04 Dec 15:00–16:00"));
        assert!(shown.warnings.is_empty());
    }
}
