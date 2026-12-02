//! Which calendar an action uses.

/// The calendar of an action: the payload's calendar, else the default calendar setting, else
/// `primary`.
///
/// # Parameters
///
/// - `payload`: the payload's `calendarId`.
/// - `setting`: the default calendar setting.
///
/// # Returns
///
/// The calendar id.
pub fn calendar_of(payload: Option<&str>, setting: Option<&str>) -> String {
    [payload, setting]
        .into_iter()
        .flatten()
        .map(str::trim)
        .find(|calendar| !calendar.is_empty())
        .unwrap_or("primary")
        .to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_payload_wins_then_the_setting_then_primary() {
        assert_eq!(calendar_of(Some("work"), Some("home")), "work");
        assert_eq!(calendar_of(Some(" "), Some("home")), "home");
        assert_eq!(calendar_of(None, None), "primary");
    }
}
