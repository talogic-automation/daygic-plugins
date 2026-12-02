//! A `calendar.event.create` payload to the event Google Calendar keeps, with the
//! idempotency key in its private extended properties.

use chrono::NaiveDateTime;
use daygic_plugin_contract::capabilities::CalendarEventCreate;
use serde_json::{json, Map, Value};

/// The key kept in the event: the first 32 characters of the idempotency key.
///
/// # Parameters
///
/// - `idempotency_key`: the Outbox key of the action.
///
/// # Returns
///
/// The key to keep.
pub fn event_key(idempotency_key: &str) -> String {
    idempotency_key.chars().take(32).collect()
}

fn trimmed(text: Option<&str>) -> Option<&str> {
    text.map(str::trim).filter(|text| !text.is_empty())
}

/// The new event, in `zone`, with the key in its private extended properties. Guests are added
/// only when the payload has them: the person adds them in the Outbox.
///
/// # Parameters
///
/// - `event`: the payload.
/// - `times`: its local start and end.
/// - `zone`: the IANA name of the zone the times are in.
/// - `key_property`: the private property that holds the key.
/// - `idempotency_key`: the Outbox key of the action.
///
/// # Returns
///
/// The event body for the Google Calendar API.
pub fn event_body(
    event: &CalendarEventCreate,
    times: (NaiveDateTime, NaiveDateTime),
    zone: &str,
    key_property: &str,
    idempotency_key: &str,
) -> Value {
    let at = |time: NaiveDateTime| json!({ "dateTime": time.format("%Y-%m-%dT%H:%M:%S").to_string(), "timeZone": zone });
    let mut body = Map::new();
    body.insert("summary".into(), json!(event.title.trim()));
    body.insert("start".into(), at(times.0));
    body.insert("end".into(), at(times.1));
    body.insert(
        "extendedProperties".into(),
        json!({ "private": { key_property: event_key(idempotency_key) } }),
    );
    if let Some(notes) = trimmed(event.notes.as_ref().map(|notes| notes.as_str())) {
        body.insert("description".into(), json!(notes));
    }
    if let Some(location) = trimmed(event.location.as_ref().map(|place| place.as_str())) {
        body.insert("location".into(), json!(location));
    }
    if !event.guests.is_empty() {
        let guests: Vec<Value> = event
            .guests
            .iter()
            .map(|email| json!({ "email": email.trim() }))
            .collect();
        body.insert("attendees".into(), json!(guests));
    }
    Value::Object(body)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::features::calendar::event_payload_validator::event_times;

    fn event(payload: Value) -> CalendarEventCreate {
        serde_json::from_value(payload).unwrap()
    }

    #[test]
    fn an_event_keeps_its_key_and_adds_guests_only_when_given() {
        let call = event(json!({ "title": "Call with Dave", "start": "2026-12-04T15:00" }));
        let body = event_body(
            &call,
            event_times(&call).unwrap(),
            "Europe/London",
            "daygicKey",
            "k".repeat(40).as_str(),
        );
        assert_eq!(
            body["start"],
            json!({ "dateTime": "2026-12-04T15:00:00", "timeZone": "Europe/London" })
        );
        assert_eq!(body["end"]["dateTime"], json!("2026-12-04T16:00:00"));
        assert_eq!(
            body["extendedProperties"]["private"]["daygicKey"],
            json!("k".repeat(32))
        );
        assert!(body.get("attendees").is_none());

        let with = event(json!({
            "title": "x",
            "start": "2026-12-04T15:00",
            "durationMinutes": 30,
            "guests": ["a@example.test"]
        }));
        let body = event_body(&with, event_times(&with).unwrap(), "UTC", "daygicKey", "k");
        assert_eq!(body["attendees"], json!([{ "email": "a@example.test" }]));
        assert_eq!(body["end"]["dateTime"], json!("2026-12-04T15:30:00"));
    }
}
