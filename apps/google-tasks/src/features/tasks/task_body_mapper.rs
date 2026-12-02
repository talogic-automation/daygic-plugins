//! A `tasks.create` payload to the task Google Tasks keeps, with the idempotency marker.

use chrono::NaiveDate;
use daygic_plugin_contract::capabilities::TasksCreate;
use serde_json::{json, Map, Value};

/// The marker of an idempotency key, kept at the end of a task's notes.
///
/// # Parameters
///
/// - `idempotency_key`: the Outbox key of the action.
///
/// # Returns
///
/// `daygic:` and the first 16 characters of the key.
pub fn marker(idempotency_key: &str) -> String {
    format!(
        "daygic:{}",
        idempotency_key.chars().take(16).collect::<String>()
    )
}

/// The due time Google Tasks keeps (the date only), from `YYYY-MM-DD` or `YYYY-MM-DDTHH:MM`.
fn due_date(due: &str) -> Option<String> {
    let date = due.get(..10)?;
    NaiveDate::parse_from_str(date, "%Y-%m-%d").ok()?;
    Some(format!("{date}T00:00:00.000Z"))
}

fn trimmed(text: Option<&str>) -> Option<&str> {
    text.map(str::trim).filter(|text| !text.is_empty())
}

/// The new task of a `tasks.create` payload: the title, the notes with the marker, and the due
/// date when the payload's due is a date. Other due text goes into the notes.
///
/// # Parameters
///
/// - `create`: the payload.
/// - `idempotency_key`: the Outbox key of the action.
///
/// # Returns
///
/// The task body for the Google Tasks API.
pub fn task_body(create: &TasksCreate, idempotency_key: &str) -> Value {
    let mut notes: Vec<String> = trimmed(create.notes.as_deref().map(String::as_str))
        .map(str::to_string)
        .into_iter()
        .collect();
    let due = trimmed(create.due.as_deref().map(String::as_str));
    let date = due.and_then(due_date);
    if let (Some(due), None) = (due, &date) {
        notes.push(format!("Due: {due}"));
    }
    notes.push(marker(idempotency_key));
    let mut body = Map::new();
    body.insert("title".into(), json!(create.title.trim()));
    body.insert("notes".into(), json!(notes.join("\n\n")));
    if let Some(date) = date {
        body.insert("due".into(), json!(date));
    }
    Value::Object(body)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn create(payload: Value) -> TasksCreate {
        serde_json::from_value(payload).unwrap()
    }

    #[test]
    fn a_task_keeps_its_marker_and_a_date_due() {
        let body = task_body(
            &create(json!({ "title": "Call Dave", "due": "2026-11-30T09:00" })),
            "abcdef0123456789ffff",
        );
        assert_eq!(
            body,
            json!({ "title": "Call Dave", "notes": "daygic:abcdef0123456789", "due": "2026-11-30T00:00:00.000Z" })
        );
        let spoken = task_body(
            &create(json!({ "title": "Pay rent", "due": "tomorrow", "notes": "From the call" })),
            "k",
        );
        assert_eq!(
            spoken["notes"],
            json!("From the call\n\nDue: tomorrow\n\ndaygic:k")
        );
        assert!(spoken.get("due").is_none());
    }
}
