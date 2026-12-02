//! The JSON Schema of each standard capability, as the host and the night run read it.

/// Every standard capability and its JSON Schema, as `(name, schema)`.
pub const STANDARD_CAPABILITIES: [(&str, &str); 14] = [
    (
        "tasks.create",
        include_str!("../../schemas/capabilities/tasks.create.schema.json"),
    ),
    (
        "tasks.complete",
        include_str!("../../schemas/capabilities/tasks.complete.schema.json"),
    ),
    (
        "calendar.event.create",
        include_str!("../../schemas/capabilities/calendar.event.create.schema.json"),
    ),
    (
        "calendar.freebusy.read",
        include_str!("../../schemas/capabilities/calendar.freebusy.read.schema.json"),
    ),
    (
        "email.draft.create",
        include_str!("../../schemas/capabilities/email.draft.create.schema.json"),
    ),
    (
        "contacts.lookup",
        include_str!("../../schemas/capabilities/contacts.lookup.schema.json"),
    ),
    (
        "contacts.create",
        include_str!("../../schemas/capabilities/contacts.create.schema.json"),
    ),
    (
        "drive.search",
        include_str!("../../schemas/capabilities/drive.search.schema.json"),
    ),
    (
        "drive.read",
        include_str!("../../schemas/capabilities/drive.read.schema.json"),
    ),
    (
        "drive.file.create",
        include_str!("../../schemas/capabilities/drive.file.create.schema.json"),
    ),
    (
        "drive.file.update",
        include_str!("../../schemas/capabilities/drive.file.update.schema.json"),
    ),
    (
        "drive.file.move",
        include_str!("../../schemas/capabilities/drive.file.move.schema.json"),
    ),
    (
        "drive.file.share",
        include_str!("../../schemas/capabilities/drive.file.share.schema.json"),
    ),
    (
        "drive.file.trash",
        include_str!("../../schemas/capabilities/drive.file.trash.schema.json"),
    ),
];

/// The JSON Schema of a standard capability.
///
/// # Parameters
///
/// - `capability`: the dotted capability name, such as `tasks.create`.
///
/// # Returns
///
/// The schema text, or `None` when `capability` is not a standard capability.
pub fn schema_of(capability: &str) -> Option<&'static str> {
    STANDARD_CAPABILITIES
        .iter()
        .find(|(name, _)| *name == capability)
        .map(|(_, schema)| *schema)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::Value;

    #[test]
    fn every_schema_names_itself_and_has_a_version() {
        for (name, text) in STANDARD_CAPABILITIES {
            let schema: Value = serde_json::from_str(text).unwrap();
            let id = schema["$id"].as_str().unwrap();
            assert!(id.ends_with(&format!("/{name}.schema.json")), "{id}");
            assert!(schema["x-daygic"]["version"].as_u64().is_some(), "{name}");
            assert!(
                matches!(
                    schema["x-daygic"]["kind"].as_str(),
                    Some("action" | "query")
                ),
                "{name}"
            );
        }
        assert!(schema_of("tasks.create").is_some());
        assert!(schema_of("tasks.delete").is_none());
    }
}
