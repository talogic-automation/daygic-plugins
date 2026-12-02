//! Adds an event, once, and sends no invitation.

use chrono_tz::Tz;
use daygic_plugin_contract::capabilities::CalendarEventCreate;
use daygic_plugin_sdk::http::HttpSend;
use daygic_plugin_sdk::world::{ActionError, Executed};

use super::calendar_choice_policy::calendar_of;
use super::event_body_mapper::{event_body, event_key};
use super::event_payload_validator::event_times;
use crate::integrations::google_calendar_api::{CalendarApi, KEY_PROPERTY};

/// Adds the event, or finds the event an earlier try made with the same key, so a retry never
/// makes a second event.
///
/// # Parameters
///
/// - `http`: sends the requests.
/// - `event`: the payload.
/// - `default_calendar`: the default calendar setting.
/// - `zone`: the person's time zone.
/// - `idempotency_key`: the Outbox key of the action.
///
/// # Returns
///
/// The event as `calendar/event` and its link.
///
/// # Errors
///
/// Returns an [`ActionError`] as the Outbox reads it.
pub fn create_event(
    http: &impl HttpSend,
    event: &CalendarEventCreate,
    default_calendar: Option<&str>,
    zone: Tz,
    idempotency_key: &str,
) -> Result<Executed, ActionError> {
    let times = event_times(event)
        .ok_or_else(|| ActionError::Permanent("the event has no start".into()))?;
    let api = CalendarApi::new(http);
    let calendar = calendar_of(event.calendar_id.as_deref(), default_calendar);
    match api.find_by_key(&calendar, &event_key(idempotency_key))? {
        Some(existing) => Ok(existing),
        None => api.insert(
            &calendar,
            event_body(event, times, zone.name(), KEY_PROPERTY, idempotency_key),
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use daygic_plugin_sdk::http::HttpMethod;
    use daygic_plugin_sdk::testing::FakeHttp;
    use serde_json::json;

    fn call() -> CalendarEventCreate {
        serde_json::from_value(json!({ "title": "Call with Dave", "start": "2026-12-04T15:00" }))
            .unwrap()
    }

    const LONDON: Tz = chrono_tz::Europe::London;

    #[test]
    fn creates_an_event_with_its_key_and_sends_no_invitation() {
        let google = FakeHttp::new(vec![
            (200, json!({ "items": [] })),
            (
                200,
                json!({ "id": "E1", "htmlLink": "https://calendar.google.com/event?eid=E1" }),
            ),
        ]);
        let made = create_event(&google, &call(), None, LONDON, &"a".repeat(64)).unwrap();
        assert_eq!(
            made,
            Executed {
                external_id: "primary/E1".into(),
                link: Some("https://calendar.google.com/event?eid=E1".into())
            }
        );
        let sent = google.sent();
        assert_eq!(sent[0].method, HttpMethod::Get);
        assert!(sent[0].url.ends_with(
            "/calendar/v3/calendars/primary/events?privateExtendedProperty=daygicKey%3Daaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa&maxResults=5"
        ));
        assert_eq!(sent[1].method, HttpMethod::Post);
        assert!(sent[1]
            .url
            .ends_with("/calendar/v3/calendars/primary/events?sendUpdates=none"));
        let body = sent[1].body.as_ref().unwrap();
        assert_eq!(body["start"]["timeZone"], json!("Europe/London"));
        assert!(body.get("attendees").is_none());
    }

    #[test]
    fn a_retry_finds_the_event_it_made() {
        let google = FakeHttp::new(vec![(200, json!({ "items": [{ "id": "E1" }] }))]);
        assert_eq!(
            create_event(&google, &call(), Some("work"), LONDON, "k")
                .unwrap()
                .external_id,
            "work/E1"
        );
        assert_eq!(google.sent().len(), 1, "no insert");
    }

    #[test]
    fn failures_say_whether_to_try_again() {
        let busy = FakeHttp::new(vec![(503, json!({}))]);
        assert!(matches!(
            create_event(&busy, &call(), None, LONDON, "k"),
            Err(ActionError::Retryable(_))
        ));
        let refused = FakeHttp::new(vec![(403, json!({}))]);
        assert!(matches!(
            create_event(&refused, &call(), None, LONDON, "k"),
            Err(ActionError::Permanent(_))
        ));
        assert_eq!(
            create_event(&FakeHttp::new(vec![]), &call(), None, LONDON, "k"),
            Err(ActionError::Offline)
        );
    }
}
