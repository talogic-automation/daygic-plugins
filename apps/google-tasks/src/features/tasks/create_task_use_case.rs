//! Adds a to-do, once.

use daygic_plugin_contract::capabilities::TasksCreate;
use daygic_plugin_sdk::http::HttpSend;
use daygic_plugin_sdk::world::{ActionError, Executed};

use super::task_body_mapper::{marker, task_body};
use super::task_list_policy::list_of;
use crate::integrations::google_tasks_api::TasksApi;

/// Adds the task, or finds the task an earlier try made with the same key, so a retry never
/// makes a second task.
///
/// # Parameters
///
/// - `http`: sends the requests.
/// - `create`: the payload.
/// - `default_list`: the default list setting.
/// - `idempotency_key`: the Outbox key of the action.
///
/// # Returns
///
/// The task as `list/task` and its link.
///
/// # Errors
///
/// Returns an [`ActionError`] as the Outbox reads it.
pub fn create_task(
    http: &impl HttpSend,
    create: &TasksCreate,
    default_list: Option<&str>,
    idempotency_key: &str,
) -> Result<Executed, ActionError> {
    let api = TasksApi::new(http);
    let list = list_of(create.list_id.as_deref(), default_list);
    let task = match api.find_marked(&list, &marker(idempotency_key))? {
        Some(existing) => existing,
        None => api.insert(&list, task_body(create, idempotency_key))?,
    };
    Ok(Executed {
        external_id: format!("{list}/{}", task.id),
        link: task.link,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use daygic_plugin_sdk::http::HttpMethod;
    use daygic_plugin_sdk::testing::FakeHttp;
    use serde_json::json;

    fn create(title: &str) -> TasksCreate {
        serde_json::from_value(json!({ "title": title, "due": "2026-11-30T09:00" })).unwrap()
    }

    #[test]
    fn creates_a_task_with_its_marker_in_the_default_list() {
        let google = FakeHttp::new(vec![
            (
                200,
                json!({ "items": [{ "id": "other", "notes": "daygic:0000000000000000" }] }),
            ),
            (
                200,
                json!({ "id": "T1", "webViewLink": "https://tasks.google.com/task/T1" }),
            ),
        ]);
        let made = create_task(
            &google,
            &create("Call Dave"),
            Some("L1"),
            "abcdef0123456789zzzz",
        )
        .unwrap();
        assert_eq!(
            made,
            Executed {
                external_id: "L1/T1".into(),
                link: Some("https://tasks.google.com/task/T1".into())
            }
        );
        let sent = google.sent();
        assert_eq!(sent[0].method, HttpMethod::Get);
        assert!(sent[0].url.ends_with(
            "/tasks/v1/lists/L1/tasks?showCompleted=true&showHidden=true&maxResults=100"
        ));
        assert_eq!(sent[1].method, HttpMethod::Post);
        assert!(sent[1].url.ends_with("/tasks/v1/lists/L1/tasks"));
        let body = sent[1].body.as_ref().unwrap();
        assert!(body["notes"]
            .as_str()
            .unwrap()
            .contains("daygic:abcdef0123456789"));
        assert_eq!(body["due"], json!("2026-11-30T00:00:00.000Z"));
    }

    #[test]
    fn a_retry_finds_the_task_it_made_and_makes_no_second_one() {
        let google = FakeHttp::new(vec![(
            200,
            json!({ "items": [{ "id": "T1", "notes": "Due: x\n\ndaygic:abcdef0123456789", "webViewLink": "L" }] }),
        )]);
        let made = create_task(
            &google,
            &create("Call Dave"),
            Some("L1"),
            "abcdef0123456789zzzz",
        )
        .unwrap();
        assert_eq!(made.external_id, "L1/T1");
        assert_eq!(google.sent().len(), 1, "no insert");
    }

    #[test]
    fn failures_say_whether_to_try_again() {
        let busy = FakeHttp::new(vec![(503, json!({}))]);
        assert!(matches!(
            create_task(&busy, &create("x"), None, "k"),
            Err(ActionError::Retryable(_))
        ));
        let refused = FakeHttp::new(vec![(400, json!({}))]);
        assert!(matches!(
            create_task(&refused, &create("x"), None, "k"),
            Err(ActionError::Permanent(_))
        ));
        let signed_out = FakeHttp::new(vec![(401, json!({}))]);
        assert!(matches!(
            create_task(&signed_out, &create("x"), None, "k"),
            Err(ActionError::Permanent(_))
        ));
        let unreachable = FakeHttp::new(vec![]);
        assert_eq!(
            create_task(&unreachable, &create("x"), None, "k"),
            Err(ActionError::Offline)
        );
    }
}
