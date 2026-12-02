//! The People API calls, sent through the host.

use daygic_plugin_sdk::http::{read_reply, HttpMethod, HttpRequest, HttpSend};
use daygic_plugin_sdk::world::ActionError;
use serde_json::Value;
use urlencoding::encode;

use super::people_api_contract::Person;
use super::people_api_mapper::people_of;

/// The People API root. Its host is the only one in the manifest.
const PEOPLE_API: &str = "https://people.googleapis.com/v1";

/// The service name in messages.
const SERVICE: &str = "Google Contacts";

/// The client data key that holds the idempotency key.
pub const KEY_DATA: &str = "daygicKey";

/// The People API, over `http`.
pub struct PeopleApi<'a, H: HttpSend> {
    http: &'a H,
}

impl<'a, H: HttpSend> PeopleApi<'a, H> {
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

    /// Sends a request. A 404 is `Ok(None)`: the contact is not there.
    fn call(
        &self,
        method: HttpMethod,
        path: &str,
        body: Option<Value>,
    ) -> Result<Option<Value>, ActionError> {
        let reply = self.http.send(&HttpRequest {
            method,
            url: format!("{PEOPLE_API}{path}"),
            body,
            text: None,
        })?;
        if reply.status == 404 {
            return Ok(None);
        }
        read_reply(reply, SERVICE).map(Some)
    }

    /// Searches the person's contacts by name or email.
    ///
    /// # Parameters
    ///
    /// - `query`: the name or email.
    ///
    /// # Returns
    ///
    /// Up to 10 contacts.
    ///
    /// # Errors
    ///
    /// Returns an [`ActionError`] as the Outbox reads it.
    pub fn search(&self, query: &str) -> Result<Vec<Person>, ActionError> {
        let path = format!(
            "/people:searchContacts?query={}&readMask=names,emailAddresses,clientData&pageSize=10",
            encode(query)
        );
        let reply = self
            .call(HttpMethod::Get, &path, None)?
            .unwrap_or(Value::Null);
        Ok(people_of(&reply, KEY_DATA))
    }

    /// Whether a contact is still there.
    ///
    /// # Parameters
    ///
    /// - `resource`: its resource name, as `people/c1`.
    ///
    /// # Returns
    ///
    /// `true` when it is there.
    ///
    /// # Errors
    ///
    /// Returns an [`ActionError`] as the Outbox reads it.
    pub fn exists(&self, resource: &str) -> Result<bool, ActionError> {
        let path = format!("/{}?personFields=names", resource_path(resource));
        Ok(self.call(HttpMethod::Get, &path, None)?.is_some())
    }

    /// Adds a contact.
    ///
    /// # Parameters
    ///
    /// - `body`: the person as the People API takes it.
    ///
    /// # Returns
    ///
    /// Its resource name.
    ///
    /// # Errors
    ///
    /// Returns an [`ActionError`] as the Outbox reads it.
    pub fn create(&self, body: Value) -> Result<String, ActionError> {
        self.call(HttpMethod::Post, "/people:createContact", Some(body))?
            .as_ref()
            .and_then(|reply| reply.get("resourceName"))
            .and_then(Value::as_str)
            .map(str::to_string)
            .ok_or_else(|| ActionError::Permanent("Google Contacts gave no contact id".into()))
    }

    /// Deletes a contact. One already gone is fine.
    ///
    /// # Parameters
    ///
    /// - `resource`: its resource name, as `people/c1`.
    ///
    /// # Errors
    ///
    /// Returns an [`ActionError`] as the Outbox reads it.
    pub fn delete(&self, resource: &str) -> Result<(), ActionError> {
        let path = format!("/{}:deleteContact", resource_path(resource));
        self.call(HttpMethod::Delete, &path, None).map(|_| ())
    }
}

/// A resource name as a path: `people/` kept, the id encoded.
fn resource_path(resource: &str) -> String {
    match resource.split_once('/') {
        Some((kind, id)) => format!("{}/{}", encode(kind), encode(id)),
        None => encode(resource).into_owned(),
    }
}
