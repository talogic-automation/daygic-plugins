//! Checks a JSON value against a JSON Schema given as text.

use serde_json::Value;

/// Checks `instance` against `schema`.
///
/// # Parameters
///
/// - `schema`: the JSON Schema text.
/// - `instance`: the JSON to check.
///
/// # Errors
///
/// Returns each rule `instance` breaks, as `<path>: <why>`, or why the schema itself cannot
/// be read.
pub fn check_against(schema: &str, instance: &Value) -> Result<(), Vec<String>> {
    let schema: Value = serde_json::from_str(schema).map_err(|error| vec![error.to_string()])?;
    let validator = jsonschema::validator_for(&schema).map_err(|error| vec![error.to_string()])?;
    let broken: Vec<String> = validator
        .iter_errors(instance)
        .map(|error| format!("{}: {error}", error.instance_path()))
        .collect();
    if broken.is_empty() {
        Ok(())
    } else {
        Err(broken)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn lists_each_broken_rule_with_its_path() {
        let schema = r#"{ "type": "object", "properties": { "n": { "minimum": 1 } } }"#;
        assert_eq!(check_against(schema, &json!({ "n": 1 })), Ok(()));
        let broken = check_against(schema, &json!({ "n": 0 })).unwrap_err();
        assert!(broken[0].starts_with("/n:"), "{broken:?}");
        assert!(check_against("not json", &json!({})).is_err());
    }
}
