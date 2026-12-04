//! Reads the status of tasks daygic made, so a task completed or opened again in Google Tasks
//! follows in daygic (daygic#113). Read only.

use daygic_plugin_sdk::http::HttpSend;
use daygic_plugin_sdk::world::ActionError;
use serde::Deserialize;
use serde_json::json;

use super::task_list_policy::split_id;
use crate::integrations::google_tasks_api::TasksApi;

/// The most tasks one query reads: one request each, within the host's 30 s call limit.
const MAX_TASKS: usize = 40;

/// The `google-tasks.tasks.status` query.
#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct StatusQuery {
    /// The tasks, as `list/task` ids the plugin gave when it made them.
    pub task_ids: Vec<String>,
}

/// The status of each task: `needsAction`, `completed`, or `missing` when Google Tasks has no
/// such task (deleted, or in a list the person cannot see).
///
/// # Parameters
///
/// - `http`: sends the requests.
/// - `query`: the tasks, 40 at most.
///
/// # Returns
///
/// `{"tasks": [{"id", "status"}]}` as JSON text.
///
/// # Errors
///
/// Returns [`ActionError::Permanent`] for more than 40 tasks, and the error of a request that
/// can be tried again (offline, a limit).
pub fn read_task_status(http: &impl HttpSend, query: &StatusQuery) -> Result<String, ActionError> {
    if query.task_ids.len() > MAX_TASKS {
        return Err(ActionError::Permanent(format!(
            "at most {MAX_TASKS} tasks in one status query"
        )));
    }
    let api = TasksApi::new(http);
    let mut tasks = Vec::new();
    for id in &query.task_ids {
        let (list, task) = split_id(id, "@default");
        let status = match api.status(list, task) {
            Ok(status) => status,
            Err(ActionError::Permanent(_)) => "missing".to_string(),
            Err(error) => return Err(error),
        };
        tasks.push(json!({ "id": id, "status": status }));
    }
    Ok(json!({ "tasks": tasks }).to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use daygic_plugin_sdk::testing::FakeHttp;
    use serde_json::Value;

    #[test]
    fn answers_each_status_and_a_missing_task() {
        let google = FakeHttp::new(vec![
            (200, json!({ "id": "T1", "status": "completed" })),
            (404, json!({ "error": { "message": "Not Found" } })),
        ]);
        let query = StatusQuery {
            task_ids: vec!["L1/T1".into(), "L1/T2".into()],
        };
        let answer: Value = serde_json::from_str(&read_task_status(&google, &query).unwrap()).unwrap();
        assert_eq!(
            answer,
            json!({ "tasks": [
                { "id": "L1/T1", "status": "completed" },
                { "id": "L1/T2", "status": "missing" }
            ]})
        );
        let sent = google.sent();
        assert!(sent[0].url.ends_with("/lists/L1/tasks/T1"));
        assert!(sent[0].body.is_none(), "read only");
    }

    #[test]
    fn refuses_too_many_tasks() {
        let google = FakeHttp::new(vec![]);
        let query = StatusQuery {
            task_ids: (0..41).map(|index| format!("L/T{index}")).collect(),
        };
        assert!(matches!(
            read_task_status(&google, &query),
            Err(ActionError::Permanent(_))
        ));
        assert!(google.sent().is_empty());
    }
}
