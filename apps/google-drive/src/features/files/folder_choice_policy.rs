//! Which folder a new file goes to.

/// The folder new files go to unless the person names another.
pub const DEFAULT_FOLDER: &str = "daygic";

/// The folder of a new file: the payload's folder, else the folder setting, else `daygic`.
///
/// # Parameters
///
/// - `payload`: the payload's `folder`.
/// - `setting`: the folder setting.
///
/// # Returns
///
/// The folder name at the top of the Drive.
pub fn folder_of(payload: Option<&str>, setting: Option<&str>) -> String {
    [payload, setting]
        .into_iter()
        .flatten()
        .map(str::trim)
        .find(|folder| !folder.is_empty())
        .unwrap_or(DEFAULT_FOLDER)
        .to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_payload_wins_then_the_setting_then_daygic() {
        assert_eq!(folder_of(Some("Notes"), Some("Work")), "Notes");
        assert_eq!(folder_of(None, Some("Work")), "Work");
        assert_eq!(folder_of(Some(" "), None), "daygic");
    }
}
