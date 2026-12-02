//! The Google Calendar API calls, sent through the host.

use daygic_plugin_sdk::http::{read_reply, HttpMethod, HttpRequest, HttpSend};
use daygic_plugin_sdk::world::{ActionError, Executed};
use serde_json::{json, Value};
use urlencoding::encode;

use super::google_calendar_api_contract::{BusyPeriod, Event};

/// The Google Calendar API root. Its host is the only one in the manifest.
const CALENDAR_API: &str = "https://www.googleapis.com/calendar/v3";

/// The service name in messages.
const SERVICE: &str = "Google Calendar";

/// The private extended property that holds the idempotency key.
pub const KEY_PROPERTY: &str = "daygicKey";

/// The Google Calendar API, over `http`.
pub struct CalendarApi<'a, H: HttpSend> {
    http: &'a H,
}

fn event_of(value: &Value) -> Result<Event, ActionError> {
    Ok(Event {
        id: value
            .get("id")
            .and_then(Value::as_str)
            .ok_or_else(|| ActionError::Permanent("Google Calendar gave no event id".into()))?
            .to_string(),
        link: value
            .get("htmlLink")
            .and_then(Value::as_str)
            .map(str::to_string),
    })
}

fn executed(calendar: &str, event: Event) -> Executed {
    Executed {
        external_id: format!("{calendar}/{}", event.id),
        link: event.link,
    }
}

impl<'a, H: HttpSend> CalendarApi<'a, H> {
    /// The API over `http`.
    ///
    /// # Parameters
    ///
    /// - `http`: sends the requests (the host, or a fake in tests).
    ///
    /// # Returns
    ///
    /// The API.
    pub fn new(http: &'a H) -> Self {
        Self { http }
    }

    fn call(
        &self,
        method: HttpMethod,
        path: &str,
        body: Option<Value>,
    ) -> Result<Value, ActionError> {
        let reply = self.http.send(&HttpRequest {
            method,
            url: format!("{CALENDAR_API}{path}"),
            body,
            text: None,
        })?;
        read_reply(reply, SERVICE)
    }

    /// The event in `calendar` whose private property holds `key`.
    ///
    /// # Parameters
    ///
    /// - `calendar`: the calendar id.
    /// - `key`: the idempotency key kept in the event.
    ///
    /// # Returns
    ///
    /// The event as `calendar/event` and its link, or `None` when no event holds the key.
    ///
    /// # Errors
    ///
    /// Returns an [`ActionError`] as the Outbox reads it.
    pub fn find_by_key(&self, calendar: &str, key: &str) -> Result<Option<Executed>, ActionError> {
        let path = format!(
            "/calendars/{}/events?privateExtendedProperty={}&maxResults=5",
            encode(calendar),
            encode(&format!("{KEY_PROPERTY}={key}"))
        );
        let reply = self.call(HttpMethod::Get, &path, None)?;
        reply
            .get("items")
            .and_then(Value::as_array)
            .and_then(|items| items.first())
            .map(|item| event_of(item).map(|event| executed(calendar, event)))
            .transpose()
    }

    /// Adds an event to `calendar`, sending no invitation (`sendUpdates=none`).
    ///
    /// # Parameters
    ///
    /// - `calendar`: the calendar id.
    /// - `body`: the event as Google Calendar takes it.
    ///
    /// # Returns
    ///
    /// The event as `calendar/event` and its link.
    ///
    /// # Errors
    ///
    /// Returns an [`ActionError`] as the Outbox reads it.
    pub fn insert(&self, calendar: &str, body: Value) -> Result<Executed, ActionError> {
        let path = format!("/calendars/{}/events?sendUpdates=none", encode(calendar));
        let reply = self.call(HttpMethod::Post, &path, Some(body))?;
        Ok(executed(calendar, event_of(&reply)?))
    }

    /// Deletes an event, telling no guest (`sendUpdates=none`).
    ///
    /// # Parameters
    ///
    /// - `calendar`: the calendar id.
    /// - `event`: the event id.
    ///
    /// # Errors
    ///
    /// Returns an [`ActionError`] as the Outbox reads it.
    pub fn delete(&self, calendar: &str, event: &str) -> Result<(), ActionError> {
        let path = format!(
            "/calendars/{}/events/{}?sendUpdates=none",
            encode(calendar),
            encode(event)
        );
        self.call(HttpMethod::Delete, &path, None).map(|_| ())
    }

    /// The times `calendar` is busy between `start` and `end`.
    ///
    /// # Parameters
    ///
    /// - `calendar`: the calendar id.
    /// - `start`: the window start, RFC 3339.
    /// - `end`: the window end, RFC 3339.
    ///
    /// # Returns
    ///
    /// The busy periods.
    ///
    /// # Errors
    ///
    /// Returns an [`ActionError`] as the Outbox reads it.
    pub fn busy(
        &self,
        calendar: &str,
        start: &str,
        end: &str,
    ) -> Result<Vec<BusyPeriod>, ActionError> {
        let body = json!({ "timeMin": start, "timeMax": end, "items": [{ "id": calendar }] });
        let reply = self.call(HttpMethod::Post, "/freeBusy", Some(body))?;
        Ok(reply
            .get("calendars")
            .and_then(Value::as_object)
            .and_then(|calendars| calendars.values().next())
            .and_then(|entry| entry.get("busy"))
            .and_then(Value::as_array)
            .map(|periods| {
                periods
                    .iter()
                    .filter_map(|period| {
                        Some(BusyPeriod {
                            start: period.get("start")?.as_str()?.to_string(),
                            end: period.get("end")?.as_str()?.to_string(),
                        })
                    })
                    .collect()
            })
            .unwrap_or_default())
    }
}
