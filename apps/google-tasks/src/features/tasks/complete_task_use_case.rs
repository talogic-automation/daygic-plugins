//! Marks a to-do done.

use daygic_plugin_contract::capabilities::TasksComplete;
use daygic_plugin_sdk::http::HttpSend;
use daygic_plugin_sdk::world::{ActionError, Executed};

use super::task_list_policy::{list_of, split_id};
use crate::integrations::google_tasks_api::TasksApi;

/// Marks the task done.
///
/// # Parameters
///
/// - `http`: sends the requests.
/// - `complete`: the payload.
/// - `default_list`: the default list setting, for a bare task id.
///
/// # Returns
///
/// The task as `list/task` and its link.
///
/// # Errors
///
/// Returns an [`ActionError`] as the Outbox reads it.
pub fn complete_task(
    http: &impl HttpSend,
    complete: &TasksComplete,
    default_list: Option<&str>,
) -> Result<Executed, ActionError> {
    let fallback = list_of(complete.list_id.as_deref(), default_list);
    let (list, task) = split_id(complete.task_id.trim(), &fallback);
    let done = TasksApi::new(http).set_status(list, task, "completed")?;
    Ok(Executed {
        external_id: format!("{list}/{}", done.id),
        link: done.link,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use daygic_plugin_sdk::http::HttpMethod;
    use daygic_plugin_sdk::testing::FakeHttp;
    use serde_json::json;

    #[test]
    fn completes_the_named_task() {
        let google = FakeHttp::new(vec![(200, json!({ "id": "T1" }))]);
        let complete = serde_json::from_value(json!({ "taskId": "L9/T1" })).unwrap();
        assert_eq!(
            complete_task(&google, &complete, None).unwrap().external_id,
            "L9/T1"
        );
        let sent = google.sent();
        assert_eq!(sent[0].method, HttpMethod::Patch);
        assert!(sent[0].url.ends_with("/tasks/v1/lists/L9/tasks/T1"));
        assert_eq!(sent[0].body, Some(json!({ "status": "completed" })));
    }
}
