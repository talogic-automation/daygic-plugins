//! A People API `searchContacts` answer to the contacts it found.

use serde_json::Value;

use super::people_api_contract::Person;

fn person_of(person: &Value, key_data: &str) -> Person {
    let text = |pointer: &str| person.pointer(pointer).and_then(Value::as_str);
    Person {
        resource_name: text("/resourceName").map(str::to_string),
        name: text("/names/0/displayName")
            .or_else(|| text("/names/0/unstructuredName"))
            .unwrap_or_default()
            .to_string(),
        emails: person
            .get("emailAddresses")
            .and_then(Value::as_array)
            .map(|emails| {
                emails
                    .iter()
                    .filter_map(|email| email.get("value")?.as_str().map(str::to_string))
                    .collect()
            })
            .unwrap_or_default(),
        daygic_key: person
            .get("clientData")
            .and_then(Value::as_array)
            .and_then(|data| {
                data.iter()
                    .find(|item| item.get("key").and_then(Value::as_str) == Some(key_data))
                    .and_then(|item| item.get("value")?.as_str().map(str::to_string))
            }),
    }
}

/// Every contact of a search answer.
///
/// # Parameters
///
/// - `reply`: the `searchContacts` answer.
/// - `key_data`: the client data key that holds the idempotency key.
///
/// # Returns
///
/// The contacts, in Google's order.
pub fn people_of(reply: &Value, key_data: &str) -> Vec<Person> {
    reply
        .get("results")
        .and_then(Value::as_array)
        .map(|results| {
            results
                .iter()
                .filter_map(|result| result.get("person"))
                .map(|person| person_of(person, key_data))
                .collect()
        })
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn reads_every_match_and_its_key() {
        let reply = json!({ "results": [
            { "person": { "resourceName": "people/c1", "names": [{ "displayName": "Dave Smith" }], "emailAddresses": [{ "value": "dave@example.test" }, { "value": "d@work.test" }] } },
            { "person": { "resourceName": "people/c2", "names": [{ "displayName": "Dave Jones" }], "clientData": [{ "key": "daygicKey", "value": "abc" }] } }
        ]});
        let people = people_of(&reply, "daygicKey");
        assert_eq!(
            people.len(),
            2,
            "several matches are all shown, never one picked"
        );
        assert_eq!(people[0].emails, ["dave@example.test", "d@work.test"]);
        assert_eq!(people[0].daygic_key, None);
        assert_eq!(people[1].daygic_key.as_deref(), Some("abc"));
        assert_eq!(people[1].resource_name.as_deref(), Some("people/c2"));
    }
}
