//! Reads the person's task lists for the default list setting.

use daygic_plugin_sdk::http::HttpSend;
use daygic_plugin_sdk::world::ActionError;
use serde_json::json;

use crate::integrations::google_tasks_api::TasksApi;

/// The person's task lists, as the `google-tasks.lists.read` answer.
///
/// # Parameters
///
/// - `http`: sends the requests.
///
/// # Returns
///
/// `{"lists": [{"id", "title"}]}` as JSON text.
///
/// # Errors
///
/// Returns an [`ActionError`] as the Outbox reads it.
pub fn read_task_lists(http: &impl HttpSend) -> Result<String, ActionError> {
    let lists = TasksApi::new(http).lists()?;
    Ok(json!({ "lists": lists }).to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use daygic_plugin_sdk::testing::FakeHttp;

    #[test]
    fn answers_with_each_list() {
        let google = FakeHttp::new(vec![(
            200,
            json!({ "items": [{ "id": "L1", "title": "Mine" }, { "id": "broken" }] }),
        )]);
        assert_eq!(
            read_task_lists(&google).unwrap(),
            json!({ "lists": [{ "id": "L1", "title": "Mine" }] }).to_string()
        );
    }
}
