//! Which task list an action uses.

/// The list a task goes to: the payload's list, else the default list setting, else
/// `@default` (the person's first list).
///
/// # Parameters
///
/// - `list_id`: the payload's `listId`.
/// - `default_list`: the default list setting.
///
/// # Returns
///
/// The list id.
pub fn list_of(list_id: Option<&str>, default_list: Option<&str>) -> String {
    [list_id, default_list]
        .into_iter()
        .flatten()
        .map(str::trim)
        .find(|list| !list.is_empty())
        .unwrap_or("@default")
        .to_string()
}

/// The list and task of a `list/task` id.
///
/// # Parameters
///
/// - `id`: a `list/task` id, or a bare task id.
/// - `fallback_list`: the list of a bare task id.
///
/// # Returns
///
/// `(list, task)`.
pub fn split_id<'a>(id: &'a str, fallback_list: &'a str) -> (&'a str, &'a str) {
    id.split_once('/').unwrap_or((fallback_list, id))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_lists() {
        assert_eq!(split_id("L/T", "@default"), ("L", "T"));
        assert_eq!(split_id("T", "@default"), ("@default", "T"));
        assert_eq!(list_of(None, Some("L2")), "L2");
        assert_eq!(list_of(Some("L3"), Some("L2")), "L3");
        assert_eq!(list_of(Some(" "), Some("L2")), "L2");
        assert_eq!(list_of(None, None), "@default");
    }
}
