//! The Google Tasks API calls, sent through the host.

use daygic_plugin_sdk::http::{read_reply, HttpMethod, HttpRequest, HttpSend};
use daygic_plugin_sdk::world::ActionError;
use serde_json::{json, Value};
use urlencoding::encode;

use super::google_tasks_api_contract::{Task, TaskList};

/// The Google Tasks API root. It is the only host in the manifest.
const TASKS_API: &str = "https://tasks.googleapis.com/tasks/v1";

/// The service name in messages.
const SERVICE: &str = "Google Tasks";

/// The Google Tasks API, over `http`.
pub struct TasksApi<'a, H: HttpSend> {
    http: &'a H,
}

fn task_of(value: &Value) -> Result<Task, ActionError> {
    Ok(Task {
        id: value
            .get("id")
            .and_then(Value::as_str)
            .ok_or_else(|| ActionError::Permanent("Google Tasks gave no task id".into()))?
            .to_string(),
        link: value
            .get("webViewLink")
            .and_then(Value::as_str)
            .map(str::to_string),
    })
}

fn items(reply: &Value) -> &[Value] {
    reply
        .get("items")
        .and_then(Value::as_array)
        .map(Vec::as_slice)
        .unwrap_or_default()
}

impl<'a, H: HttpSend> TasksApi<'a, H> {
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
            url: format!("{TASKS_API}{path}"),
            body,
            text: None,
        })?;
        read_reply(reply, SERVICE)
    }

    /// The person's task lists.
    ///
    /// # Returns
    ///
    /// Up to 100 lists.
    ///
    /// # Errors
    ///
    /// Returns an [`ActionError`] as the Outbox reads it.
    pub fn lists(&self) -> Result<Vec<TaskList>, ActionError> {
        let reply = self.call(HttpMethod::Get, "/users/@me/lists?maxResults=100", None)?;
        Ok(items(&reply)
            .iter()
            .filter_map(|item| {
                Some(TaskList {
                    id: item.get("id")?.as_str()?.to_string(),
                    title: item.get("title")?.as_str()?.to_string(),
                })
            })
            .collect())
    }

    /// The task in `list` whose notes hold `marker`, done or not.
    ///
    /// # Parameters
    ///
    /// - `list`: the list id.
    /// - `marker`: the text to find in the notes.
    ///
    /// # Returns
    ///
    /// The task, or `None` when no task holds the marker.
    ///
    /// # Errors
    ///
    /// Returns an [`ActionError`] as the Outbox reads it.
    pub fn find_marked(&self, list: &str, marker: &str) -> Result<Option<Task>, ActionError> {
        let path = format!(
            "/lists/{}/tasks?showCompleted=true&showHidden=true&maxResults=100",
            encode(list)
        );
        let reply = self.call(HttpMethod::Get, &path, None)?;
        items(&reply)
            .iter()
            .find(|item| {
                item.get("notes")
                    .and_then(Value::as_str)
                    .is_some_and(|notes| notes.contains(marker))
            })
            .map(task_of)
            .transpose()
    }

    /// Adds a task to `list`.
    ///
    /// # Parameters
    ///
    /// - `list`: the list id.
    /// - `body`: the task as Google Tasks takes it.
    ///
    /// # Returns
    ///
    /// The new task.
    ///
    /// # Errors
    ///
    /// Returns an [`ActionError`] as the Outbox reads it.
    pub fn insert(&self, list: &str, body: Value) -> Result<Task, ActionError> {
        let reply = self.call(
            HttpMethod::Post,
            &format!("/lists/{}/tasks", encode(list)),
            Some(body),
        )?;
        task_of(&reply)
    }

    /// Sets a task's status.
    ///
    /// # Parameters
    ///
    /// - `list`: the list id.
    /// - `task`: the task id.
    /// - `status`: `completed` or `needsAction`.
    ///
    /// # Returns
    ///
    /// The changed task.
    ///
    /// # Errors
    ///
    /// Returns an [`ActionError`] as the Outbox reads it.
    pub fn set_status(&self, list: &str, task: &str, status: &str) -> Result<Task, ActionError> {
        let path = format!("/lists/{}/tasks/{}", encode(list), encode(task));
        let reply = self.call(HttpMethod::Patch, &path, Some(json!({ "status": status })))?;
        task_of(&reply)
    }

    /// The status of a task: `needsAction` or `completed`.
    ///
    /// # Parameters
    ///
    /// - `list`: the list id.
    /// - `task`: the task id.
    ///
    /// # Returns
    ///
    /// The status, as Google Tasks gives it.
    ///
    /// # Errors
    ///
    /// Returns an [`ActionError`] as the Outbox reads it.
    pub fn status(&self, list: &str, task: &str) -> Result<String, ActionError> {
        let path = format!("/lists/{}/tasks/{}", encode(list), encode(task));
        let reply = self.call(HttpMethod::Get, &path, None)?;
        reply
            .get("status")
            .and_then(Value::as_str)
            .map(str::to_string)
            .ok_or_else(|| ActionError::Permanent("Google Tasks gave no task status".into()))
    }

    /// Deletes a task.
    ///
    /// # Parameters
    ///
    /// - `list`: the list id.
    /// - `task`: the task id.
    ///
    /// # Errors
    ///
    /// Returns an [`ActionError`] as the Outbox reads it.
    pub fn delete(&self, list: &str, task: &str) -> Result<(), ActionError> {
        let path = format!("/lists/{}/tasks/{}", encode(list), encode(task));
        self.call(HttpMethod::Delete, &path, None).map(|_| ())
    }
}
