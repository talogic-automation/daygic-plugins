//! Answers a contact lookup. Every match is returned, none is picked, and nothing is kept.

use daygic_plugin_contract::capabilities::ContactsLookup;
use daygic_plugin_sdk::http::HttpSend;
use daygic_plugin_sdk::world::ActionError;
use serde_json::json;

use crate::integrations::people_api::PeopleApi;

/// The contacts that match the query, each with its name and email addresses.
///
/// # Parameters
///
/// - `http`: sends the request.
/// - `lookup`: the query.
///
/// # Returns
///
/// `{"matches": [{"name", "emails"}]}` as JSON text. A blank query matches nothing and sends
/// no request.
///
/// # Errors
///
/// Returns an [`ActionError`] as the Outbox reads it.
pub fn lookup_contacts(
    http: &impl HttpSend,
    lookup: &ContactsLookup,
) -> Result<String, ActionError> {
    let query = lookup.query.trim();
    if query.is_empty() {
        return Ok(json!({ "matches": [] }).to_string());
    }
    let matches: Vec<_> = PeopleApi::new(http)
        .search(query)?
        .into_iter()
        .map(|person| json!({ "name": person.name, "emails": person.emails }))
        .collect();
    Ok(json!({ "matches": matches }).to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use daygic_plugin_sdk::testing::FakeHttp;

    #[test]
    fn a_lookup_shows_every_match_and_keeps_nothing() {
        let google = FakeHttp::new(vec![(
            200,
            json!({ "results": [
                { "person": { "names": [{ "displayName": "Dave Smith" }], "emailAddresses": [{ "value": "dave@example.test" }] } },
                { "person": { "names": [{ "displayName": "Dave Jones" }], "emailAddresses": [{ "value": "dj@example.test" }] } }
            ] }),
        )]);
        let lookup = serde_json::from_value(json!({ "query": "Dave" })).unwrap();
        assert_eq!(
            lookup_contacts(&google, &lookup).unwrap(),
            json!({ "matches": [
                { "name": "Dave Smith", "emails": ["dave@example.test"] },
                { "name": "Dave Jones", "emails": ["dj@example.test"] }
            ] })
            .to_string()
        );
        assert!(google.sent()[0].url.ends_with(
            "/v1/people:searchContacts?query=Dave&readMask=names,emailAddresses,clientData&pageSize=10"
        ));

        let blank = FakeHttp::new(vec![]);
        let nothing = serde_json::from_value(json!({ "query": "  " })).unwrap();
        assert_eq!(
            lookup_contacts(&blank, &nothing).unwrap(),
            json!({ "matches": [] }).to_string()
        );
        assert!(blank.sent().is_empty());
    }
}
