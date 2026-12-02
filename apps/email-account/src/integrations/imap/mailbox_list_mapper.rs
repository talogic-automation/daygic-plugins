//! The folders of an account from LIST (RFC 9051, RFC 6154 SPECIAL-USE), and which one holds
//! the sent mail: the one flagged `\Sent`, else a folder with a name the big providers use.

/// One folder as LIST gives it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MailboxEntry {
    /// Its flags, such as `\Sent` or `\Noselect`.
    pub flags: Vec<String>,
    /// Its full name, as EXAMINE takes it.
    pub name: String,
}

/// The names the big providers give the sent folder, for servers without SPECIAL-USE.
const SENT_NAMES: [&str; 10] = [
    "[Gmail]/Sent Mail",
    "[Google Mail]/Sent Mail",
    "Sent",
    "Sent Items",
    "Sent Messages",
    "Sent Mail",
    "INBOX.Sent",
    "INBOX/Sent",
    "Enviados",
    "Itens Enviados",
];

/// Reads a quoted string at the start of `text`: its value and the rest after it.
fn quoted_at(text: &str) -> Option<(String, &str)> {
    let rest = text.strip_prefix('"')?;
    let mut value = String::new();
    let mut chars = rest.char_indices();
    while let Some((index, ch)) = chars.next() {
        match ch {
            '\\' => {
                if let Some((_, escaped)) = chars.next() {
                    value.push(escaped);
                }
            }
            '"' => return Some((value, &rest[index + 1..])),
            other => value.push(other),
        }
    }
    None
}

/// One LIST response line, as `* LIST (<flags>) <delimiter> <name>`; a name sent as a literal
/// comes in `literal`.
///
/// # Arguments
///
/// * `line` - the untagged line, with a literal's place marked by a NUL.
/// * `literal` - the literal's bytes, when the name was sent as one.
///
/// # Returns
///
/// The folder, or `None` when the line is not a LIST response.
pub fn list_entry(line: &str, literal: Option<&[u8]>) -> Option<MailboxEntry> {
    let rest = line.strip_prefix("* LIST ")?;
    let rest = rest.strip_prefix('(')?;
    let (flags, rest) = rest.split_once(')')?;
    let rest = rest.trim_start();
    // The delimiter: a quoted character or NIL.
    let rest = if let Some(after) = rest.strip_prefix("NIL") {
        after
    } else {
        quoted_at(rest)?.1
    };
    let rest = rest.trim_start();
    let name = if let Some(bytes) = literal.filter(|_| rest.contains('\u{0}')) {
        String::from_utf8_lossy(bytes).to_string()
    } else if rest.starts_with('"') {
        quoted_at(rest)?.0
    } else {
        rest.trim().to_string()
    };
    (!name.is_empty()).then(|| MailboxEntry {
        flags: flags.split_whitespace().map(str::to_string).collect(),
        name,
    })
}

/// The sent folder: the selectable folder flagged `\Sent`, else the first folder with a known
/// sent folder name (case-insensitive), else `None`.
pub fn sent_folder(entries: &[MailboxEntry]) -> Option<String> {
    let selectable: Vec<&MailboxEntry> = entries
        .iter()
        .filter(|entry| {
            !entry
                .flags
                .iter()
                .any(|flag| flag.eq_ignore_ascii_case("\\Noselect"))
        })
        .collect();
    if let Some(flagged) = selectable.iter().find(|entry| {
        entry
            .flags
            .iter()
            .any(|flag| flag.eq_ignore_ascii_case("\\Sent"))
    }) {
        return Some(flagged.name.clone());
    }
    SENT_NAMES.iter().find_map(|known| {
        selectable
            .iter()
            .find(|entry| entry.name.eq_ignore_ascii_case(known))
            .map(|entry| entry.name.clone())
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_list_line_gives_its_flags_and_name() {
        let entry = list_entry(
            r#"* LIST (\HasNoChildren \Sent) "/" "[Gmail]/Sent Mail""#,
            None,
        )
        .unwrap();
        assert_eq!(entry.flags, ["\\HasNoChildren", "\\Sent"]);
        assert_eq!(entry.name, "[Gmail]/Sent Mail");
        let atom = list_entry(r#"* LIST () "." INBOX.Sent"#, None).unwrap();
        assert_eq!(atom.name, "INBOX.Sent");
        let nil = list_entry("* LIST (\\Noselect) NIL \"Archive\"", None).unwrap();
        assert_eq!(nil.name, "Archive");
        let literal = list_entry("* LIST () \"/\" {4}\u{0}", Some(b"Sent")).unwrap();
        assert_eq!(literal.name, "Sent");
        assert_eq!(list_entry("* 3 EXISTS", None), None);
    }

    #[test]
    fn the_sent_folder_is_the_flagged_one_else_a_known_name() {
        let entry = |flags: &[&str], name: &str| MailboxEntry {
            flags: flags.iter().map(|flag| (*flag).to_string()).collect(),
            name: name.to_string(),
        };
        let flagged = [
            entry(&[], "INBOX"),
            entry(&[], "Sent"),
            entry(&["\\Sent"], "[Gmail]/Enviados"),
        ];
        assert_eq!(sent_folder(&flagged).as_deref(), Some("[Gmail]/Enviados"));
        let named = [entry(&[], "INBOX"), entry(&[], "sent items")];
        assert_eq!(sent_folder(&named).as_deref(), Some("sent items"));
        let none = [
            entry(&[], "INBOX"),
            entry(&["\\Noselect", "\\Sent"], "Sent"),
        ];
        assert_eq!(sent_folder(&none), None);
    }
}
