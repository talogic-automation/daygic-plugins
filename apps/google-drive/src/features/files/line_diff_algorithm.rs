//! How the lines of a text change, for the preview of an edit.

/// The lines removed and added (as multisets), and the first change.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LineDiff {
    /// The old lines that are gone.
    pub removed: Vec<String>,
    /// The new lines that were not there.
    pub added: Vec<String>,
    /// The first change, as `+ line` or `- line`.
    pub first: Option<String>,
}

/// How the lines change from `old` to `new`.
///
/// # Parameters
///
/// - `old`: the text now.
/// - `new`: the text after the edit.
///
/// # Returns
///
/// The lines removed and added, and the first change: the first added line, else the first
/// removed one.
pub fn line_diff(old: &str, new: &str) -> LineDiff {
    let mut left: Vec<&str> = old.lines().collect();
    let mut added = Vec::new();
    for line in new.lines() {
        match left.iter().position(|old_line| *old_line == line) {
            Some(at) => {
                left.remove(at);
            }
            None => added.push(line.to_string()),
        }
    }
    let first = added
        .first()
        .map(|line| format!("+ {line}"))
        .or_else(|| left.first().map(|line| format!("- {line}")));
    LineDiff {
        removed: left.into_iter().map(str::to_string).collect(),
        added,
        first,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_edit_shows_a_clear_diff() {
        let changed = line_diff("a\nb\nc", "a\nB\nc\nd");
        assert_eq!(changed.removed, ["b"]);
        assert_eq!(changed.added, ["B", "d"]);
        assert_eq!(changed.first.as_deref(), Some("+ B"));
        let shorter = line_diff("a\nb", "a");
        assert_eq!((shorter.removed.len(), shorter.added.len()), (1, 0));
        assert_eq!(shorter.first.as_deref(), Some("- b"));
        assert_eq!(line_diff("a\nb", "a\nb").first, None);
    }
}
