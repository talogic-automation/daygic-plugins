//! An action to the preview the Outbox shows before the person approves.

use daygic_plugin_sdk::world::{ActionPreview, FieldRow};

use super::task_action_model::TaskAction;

fn row(label: &str, value: Option<&str>) -> Option<FieldRow> {
    let value = value.map(str::trim).filter(|value| !value.is_empty())?;
    Some(FieldRow {
        label: label.into(),
        value: value.into(),
        before: None,
    })
}

/// The preview of an action.
///
/// # Parameters
///
/// - `action`: the action.
///
/// # Returns
///
/// A one-line title and a row for each field the payload has.
pub fn preview(action: &TaskAction) -> ActionPreview {
    let (title, fields) = match action {
        TaskAction::Create(create) => {
            let title = create.title.trim();
            let due = create.due.as_deref().map(String::as_str);
            let headline = match due.map(str::trim).filter(|due| !due.is_empty()) {
                Some(due) => format!("Add to Google Tasks: {title} (due {due})"),
                None => format!("Add to Google Tasks: {title}"),
            };
            let fields = [
                row("Title", Some(title)),
                row("Due", due),
                row("Notes", create.notes.as_deref().map(String::as_str)),
                row("List", create.list_id.as_deref()),
            ];
            (headline, fields.into_iter().flatten().collect())
        }
        TaskAction::Complete(complete) => {
            let title = complete.title.as_deref().map(String::as_str);
            let headline = format!(
                "Complete a task in Google Tasks ({})",
                title
                    .map(str::trim)
                    .filter(|t| !t.is_empty())
                    .unwrap_or("by id")
            );
            let fields = [row("Task", title), row("Task id", Some(&complete.task_id))];
            (headline, fields.into_iter().flatten().collect())
        }
    };
    ActionPreview {
        title,
        fields,
        diff: Vec::new(),
        warnings: Vec::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn shows_the_title_and_each_field() {
        let create = TaskAction::Create(
            serde_json::from_value(json!({ "title": "Call Dave", "due": "tomorrow" })).unwrap(),
        );
        let shown = preview(&create);
        assert_eq!(shown.title, "Add to Google Tasks: Call Dave (due tomorrow)");
        assert_eq!(shown.fields.len(), 2);

        let complete =
            TaskAction::Complete(serde_json::from_value(json!({ "taskId": "L/T" })).unwrap());
        assert_eq!(
            preview(&complete).title,
            "Complete a task in Google Tasks (by id)"
        );
    }
}
