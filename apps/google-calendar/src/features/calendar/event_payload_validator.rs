//! Checks an event action or a free/busy query before the plugin uses it.

use chrono::NaiveDateTime;
use daygic_plugin_contract::capabilities::{CalendarEventCreate, CalendarFreebusyRead};
use daygic_plugin_sdk::world::ActionRequest;

use super::event_times_algorithm::times;

/// The local start and end of an event.
///
/// # Parameters
///
/// - `event`: the payload.
///
/// # Returns
///
/// `(start, end)`, or `None` when a time cannot be read.
pub fn event_times(event: &CalendarEventCreate) -> Option<(NaiveDateTime, NaiveDateTime)> {
    times(
        event.start.as_str(),
        event.end.as_ref().map(|end| end.as_str()),
        event
            .duration_minutes
            .and_then(|minutes| i64::try_from(minutes.get()).ok()),
    )
}

/// The local start and end of a free/busy query.
///
/// # Parameters
///
/// - `query`: the payload.
///
/// # Returns
///
/// `(start, end)`, or `None` when a time cannot be read.
pub fn query_times(query: &CalendarFreebusyRead) -> Option<(NaiveDateTime, NaiveDateTime)> {
    times(
        query.start.as_str(),
        query.end.as_ref().map(|end| end.as_str()),
        query
            .duration_minutes
            .and_then(|minutes| i64::try_from(minutes.get()).ok()),
    )
}

/// Reads and checks a `calendar.event.create` action: a title, a start, an end after it, and
/// guests that look like email addresses.
///
/// # Parameters
///
/// - `action`: the action from the host.
///
/// # Returns
///
/// The event payload.
///
/// # Errors
///
/// Returns why the plugin cannot make the event.
pub fn read_event(action: &ActionRequest) -> Result<CalendarEventCreate, String> {
    if action.capability != "calendar.event.create" {
        return Err(format!("Google Calendar cannot do {}", action.capability));
    }
    let event: CalendarEventCreate = serde_json::from_str(&action.payload_json)
        .map_err(|error| format!("the calendar.event.create payload is not valid: {error}"))?;
    if event.title.trim().is_empty() {
        return Err("the event has no title".into());
    }
    let (start, end) = event_times(&event).ok_or("the event has no start as YYYY-MM-DDTHH:MM")?;
    if end <= start {
        return Err("the event ends before it starts".into());
    }
    if let Some(bad) = event
        .guests
        .iter()
        .find(|guest| !guest.contains('@') || guest.trim().contains(' '))
    {
        return Err(format!("{bad} is not an email address"));
    }
    Ok(event)
}

/// Reads and checks a `calendar.freebusy.read` query: a start, and an end after it.
///
/// # Parameters
///
/// - `input_json`: the query payload as JSON.
///
/// # Returns
///
/// The query payload.
///
/// # Errors
///
/// Returns why the plugin cannot read the window.
pub fn read_free_busy(input_json: &str) -> Result<CalendarFreebusyRead, String> {
    let query: CalendarFreebusyRead = serde_json::from_str(input_json)
        .map_err(|error| format!("the calendar.freebusy.read payload is not valid: {error}"))?;
    let (start, end) = query_times(&query).ok_or("the window has no start as YYYY-MM-DDTHH:MM")?;
    if end <= start {
        return Err("the window ends before it starts".into());
    }
    Ok(query)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::{json, Value};

    fn action(payload: Value) -> ActionRequest {
        ActionRequest {
            capability: "calendar.event.create".into(),
            payload_json: payload.to_string(),
        }
    }

    #[test]
    fn checks_events_and_free_busy_reads() {
        assert!(read_event(&action(
            json!({ "title": "x", "start": "2026-12-04T15:00" })
        ))
        .is_ok());
        assert!(read_event(&action(json!({ "title": "x", "start": "Friday at 3" }))).is_err());
        assert!(read_event(&action(json!({ "start": "2026-12-04T15:00" }))).is_err());
        assert!(read_event(&action(
            json!({ "title": " ", "start": "2026-12-04T15:00" })
        ))
        .is_err());
        assert_eq!(
            read_event(&action(
                json!({ "title": "x", "start": "2026-12-04T15:00", "end": "2026-12-04T14:00" })
            ))
            .unwrap_err(),
            "the event ends before it starts"
        );
        assert!(read_event(&action(
            json!({ "title": "x", "start": "2026-12-04T15:00", "guests": ["not an email"] })
        ))
        .is_err());
        assert!(read_event(&ActionRequest {
            capability: "tasks.create".into(),
            payload_json: "{}".into()
        })
        .is_err());
        assert!(read_free_busy(
            &json!({ "start": "2026-12-04T15:00", "end": "2026-12-04T17:00" }).to_string()
        )
        .is_ok());
        assert!(read_free_busy(&json!({ "end": "2026-12-04T17:00" }).to_string()).is_err());
    }
}
