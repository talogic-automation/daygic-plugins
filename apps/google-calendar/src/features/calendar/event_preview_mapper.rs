//! An event action to the preview the Outbox shows before the person approves.

use chrono::NaiveDateTime;
use daygic_plugin_contract::capabilities::CalendarEventCreate;
use daygic_plugin_sdk::world::{ActionPreview, FieldRow};

fn row(label: &str, value: Option<&str>) -> Option<FieldRow> {
    let value = value.map(str::trim).filter(|value| !value.is_empty())?;
    Some(FieldRow {
        label: label.into(),
        value: value.into(),
        before: None,
    })
}

/// The preview of an event: the title, when, the zone, the guests, and a clash warning.
///
/// # Parameters
///
/// - `event`: the payload.
/// - `times`: its local start and end, when they can be read.
/// - `zone`: the IANA name of the zone.
/// - `calendar`: the calendar it goes to.
/// - `busy`: how many busy periods the person has then, when Google could be asked.
///
/// # Returns
///
/// The preview.
pub fn preview(
    event: &CalendarEventCreate,
    times: Option<(NaiveDateTime, NaiveDateTime)>,
    zone: &str,
    calendar: &str,
    busy: Option<usize>,
) -> ActionPreview {
    let title = event.title.trim();
    let when = times.map(|(start, end)| {
        format!(
            "{} {}–{}",
            start.format("%a %d %b"),
            start.format("%H:%M"),
            end.format("%H:%M")
        )
    });
    let headline = match &when {
        Some(when) => format!("Add to Google Calendar: {title}, {when} ({zone})"),
        None => format!("Add to Google Calendar: {title}"),
    };
    let guests = event
        .guests
        .iter()
        .map(|guest| guest.trim())
        .collect::<Vec<_>>()
        .join(", ");
    let fields = [
        row("Title", Some(title)),
        row("When", when.as_deref()),
        row("Time zone", Some(zone)),
        row(
            "Location",
            event.location.as_ref().map(|place| place.as_str()),
        ),
        row("Notes", event.notes.as_ref().map(|notes| notes.as_str())),
        row("Guests", Some(&guests)),
        row("Calendar", Some(calendar)),
    ];
    let mut warnings = Vec::new();
    if !guests.is_empty() {
        warnings.push(format!(
            "Guests: {guests} (no invitation is sent; undo deletes it for them too, without telling them)"
        ));
    }
    if let Some(count) = busy.filter(|count| *count > 0) {
        warnings.push(format!(
            "Clash: you are busy then ({count} event{})",
            if count == 1 { "" } else { "s" }
        ));
    }
    ActionPreview {
        title: headline,
        fields: fields.into_iter().flatten().collect(),
        diff: Vec::new(),
        warnings,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::features::calendar::event_payload_validator::event_times;
    use serde_json::json;

    #[test]
    fn the_preview_says_when_who_and_any_clash() {
        let call: CalendarEventCreate = serde_json::from_value(
            json!({ "title": "Call", "start": "2026-12-04T15:00", "guests": ["a@example.test"] }),
        )
        .unwrap();
        let shown = preview(
            &call,
            event_times(&call),
            "Europe/London",
            "primary",
            Some(2),
        );
        assert_eq!(
            shown.title,
            "Add to Google Calendar: Call, Fri 04 Dec 15:00–16:00 (Europe/London)"
        );
        assert!(shown.warnings[0].starts_with("Guests: a@example.test (no invitation is sent"));
        assert_eq!(shown.warnings[1], "Clash: you are busy then (2 events)");

        let alone: CalendarEventCreate =
            serde_json::from_value(json!({ "title": "Call", "start": "2026-12-04T15:00" }))
                .unwrap();
        assert!(
            preview(&alone, event_times(&alone), "UTC", "primary", Some(0))
                .warnings
                .is_empty()
        );
    }
}
