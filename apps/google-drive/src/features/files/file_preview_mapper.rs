//! A Drive action to the preview the Outbox shows: a line diff for an edit, from and to for a
//! move, who for a share, and that the bin can be restored.

use daygic_plugin_sdk::world::{ActionPreview, DiffLine, FieldRow};

use super::file_action_model::FileAction;
use super::line_diff_algorithm::LineDiff;

/// What the preview knows about the file beyond the payload.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PreviewFacts {
    /// The file name (or its id when Drive could not be asked).
    pub name: String,
    /// The folder a new file goes to.
    pub folder: String,
    /// The folders a moved file leaves.
    pub from: Option<String>,
    /// The folder a moved file goes to.
    pub to: Option<String>,
    /// How an edit changes the lines, when the text could be read.
    pub diff: Option<LineDiff>,
}

fn row(label: &str, value: &str) -> Option<FieldRow> {
    let value = value.trim();
    (!value.is_empty()).then(|| FieldRow {
        label: label.into(),
        value: value.into(),
        before: None,
    })
}

/// The preview of a Drive action.
///
/// # Parameters
///
/// - `action`: the action.
/// - `facts`: what Drive said about the file.
///
/// # Returns
///
/// The preview.
pub fn preview(action: &FileAction, facts: &PreviewFacts) -> ActionPreview {
    let name = facts.name.as_str();
    let mut fields = Vec::new();
    let mut diff = Vec::new();
    let mut warnings = Vec::new();
    let title = match action {
        FileAction::Create(create) => {
            fields.extend([
                row("File", create.name.trim()),
                row("Folder", &facts.folder),
            ]);
            format!(
                "Save \"{}\" to Drive, in {}",
                create.name.trim(),
                facts.folder
            )
        }
        FileAction::Update(_) => {
            fields.push(row("File", name));
            match &facts.diff {
                Some(changed) => {
                    diff.extend(changed.removed.iter().cloned().map(DiffLine::Removed));
                    diff.extend(changed.added.iter().cloned().map(DiffLine::Added));
                    match &changed.first {
                        Some(first) => format!(
                            "Change \"{name}\" in Drive: +{} −{} lines. First change: {first}",
                            changed.added.len(),
                            changed.removed.len()
                        ),
                        None => format!("Change \"{name}\" in Drive: no change"),
                    }
                }
                None => format!("Change \"{name}\" in Drive"),
            }
        }
        FileAction::Move(_) => {
            let from = facts.from.as_deref().unwrap_or("its folder");
            let to = facts.to.as_deref().unwrap_or("another folder");
            fields.extend([row("File", name), row("From", from), row("To", to)]);
            format!("Move \"{name}\" in Drive from {from} to {to}")
        }
        FileAction::Share(share) => {
            let email = share
                .email
                .as_ref()
                .map(|email| email.as_str().trim())
                .unwrap_or_default();
            let role = share.role.to_string();
            fields.extend([row("File", name), row("With", email), row("Role", &role)]);
            warnings.push(format!(
                "{email} gets access to the file. No email is sent."
            ));
            format!("Share \"{name}\" with {email} as {role} (they get access; no email is sent)")
        }
        FileAction::Trash(_) => {
            fields.push(row("File", name));
            format!("Move \"{name}\" to the Drive bin (it can be restored)")
        }
    };
    ActionPreview {
        title,
        fields: fields.into_iter().flatten().collect(),
        diff,
        warnings,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::features::files::line_diff_algorithm::line_diff;
    use serde_json::json;

    fn facts(name: &str) -> PreviewFacts {
        PreviewFacts {
            name: name.into(),
            ..PreviewFacts::default()
        }
    }

    #[test]
    fn previews_say_what_changes_and_for_whom() {
        let share = FileAction::Share(
            serde_json::from_value(
                json!({ "fileId": "f", "email": "a@example.test", "role": "writer" }),
            )
            .unwrap(),
        );
        assert_eq!(
            preview(&share, &facts("plan.txt")).title,
            "Share \"plan.txt\" with a@example.test as writer (they get access; no email is sent)"
        );
        let moving = FileAction::Move(
            serde_json::from_value(json!({ "fileId": "f", "toFolderId": "P2" })).unwrap(),
        );
        let moved = PreviewFacts {
            from: Some("Work".into()),
            to: Some("Archive".into()),
            ..facts("plan.txt")
        };
        assert_eq!(
            preview(&moving, &moved).title,
            "Move \"plan.txt\" in Drive from Work to Archive"
        );
        let create = FileAction::Create(
            serde_json::from_value(json!({ "name": "note.txt", "content": "" })).unwrap(),
        );
        let new_file = PreviewFacts {
            folder: "daygic".into(),
            ..facts("")
        };
        assert_eq!(
            preview(&create, &new_file).title,
            "Save \"note.txt\" to Drive, in daygic"
        );
    }

    #[test]
    fn an_edit_shows_each_changed_line() {
        let edit = FileAction::Update(
            serde_json::from_value(json!({ "fileId": "T1", "content": "a\nB" })).unwrap(),
        );
        let changed = PreviewFacts {
            diff: Some(line_diff("a\nb", "a\nB")),
            ..facts("plan.txt")
        };
        let shown = preview(&edit, &changed);
        assert_eq!(
            shown.title,
            "Change \"plan.txt\" in Drive: +1 −1 lines. First change: + B"
        );
        assert_eq!(
            shown.diff,
            [DiffLine::Removed("b".into()), DiffLine::Added("B".into())]
        );
        let same = PreviewFacts {
            diff: Some(line_diff("a\nb", "a\nb")),
            ..facts("plan.txt")
        };
        assert_eq!(
            preview(&edit, &same).title,
            "Change \"plan.txt\" in Drive: no change"
        );
    }
}
