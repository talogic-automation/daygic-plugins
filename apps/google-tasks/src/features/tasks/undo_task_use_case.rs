//! Takes back what an action made.

use daygic_plugin_sdk::http::HttpSend;
use daygic_plugin_sdk::world::ActionError;

use super::task_action_model::TaskAction;
use super::task_list_policy::split_id;
use crate::integrations::google_tasks_api::TasksApi;

/// Takes back an action: a completed task is open again, and an added task is deleted.
///
/// # Parameters
///
/// - `http`: sends the requests.
/// - `action`: the action that ran.
/// - `external_id`: what it made, as `list/task`.
///
/// # Errors
///
/// Returns an [`ActionError`] as the Outbox reads it.
pub fn undo_task(
    http: &impl HttpSend,
    action: &TaskAction,
    external_id: &str,
) -> Result<(), ActionError> {
    let api = TasksApi::new(http);
    let (list, task) = split_id(external_id, "@default");
    match action {
        TaskAction::Complete(_) => api.set_status(list, task, "needsAction").map(|_| ()),
        TaskAction::Create(_) => api.delete(list, task),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use daygic_plugin_sdk::http::HttpMethod;
    use daygic_plugin_sdk::testing::FakeHttp;
    use serde_json::{json, Value};

    #[test]
    fn opens_a_completed_task_and_deletes_an_added_one() {
        let google = FakeHttp::new(vec![(200, json!({ "id": "T1" })), (204, Value::Null)]);
        let complete =
            TaskAction::Complete(serde_json::from_value(json!({ "taskId": "L9/T1" })).unwrap());
        let create = TaskAction::Create(serde_json::from_value(json!({ "title": "x" })).unwrap());
        undo_task(&google, &complete, "L9/T1").unwrap();
        undo_task(&google, &create, "L9/T1").unwrap();
        let sent = google.sent();
        assert_eq!(sent[0].body, Some(json!({ "status": "needsAction" })));
        assert_eq!(sent[1].method, HttpMethod::Delete);
        assert!(sent[1].url.ends_with("/tasks/v1/lists/L9/tasks/T1"));
    }
}
