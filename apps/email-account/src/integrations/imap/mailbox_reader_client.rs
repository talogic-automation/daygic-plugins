//! Reads a folder newest first, a page at a time, from a cursor of the folder's UIDVALIDITY and
//! the last UID read. When the server renumbers the folder (a new UIDVALIDITY), reading starts
//! again from the newest message.

use std::io::{Read, Write};

use super::imap_session_client::{Folder, ImapError, ImapSession, MailHeader};

/// One page of messages, newest first.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MailPage {
    /// The messages' headers, newest first.
    pub headers: Vec<MailHeader>,
    /// Where to go on from, or `None` when nothing older is left.
    pub next_cursor: Option<String>,
}

fn parse_cursor(cursor: &str) -> Option<(u32, u32)> {
    let (validity, uid) = cursor.split_once(':')?;
    Some((validity.parse().ok()?, uid.parse().ok()?))
}

/// Reads the next page of the open folder: the `limit` messages older than the cursor.
///
/// # Arguments
///
/// * `session` - a session with the folder opened by `examine`.
/// * `folder` - the opened folder.
/// * `uids` - its UIDs, oldest first, as `uids` gave them.
/// * `cursor` - where the last page stopped, or `None` for the newest.
/// * `limit` - the messages in one page.
///
/// # Errors
///
/// Returns the session's error when the fetch fails.
pub fn read_page<S: Read + Write>(
    session: &mut ImapSession<S>,
    folder: &Folder,
    uids: &[u32],
    cursor: Option<&str>,
    limit: usize,
) -> Result<MailPage, ImapError> {
    let before = cursor
        .and_then(parse_cursor)
        .filter(|(validity, _)| *validity == folder.uid_validity)
        .map_or(u32::MAX, |(_, uid)| uid);
    let page: Vec<u32> = uids
        .iter()
        .rev()
        .copied()
        .filter(|uid| *uid < before)
        .take(limit)
        .collect();
    let mut headers = session.headers(&page)?;
    headers.sort_by_key(|header| std::cmp::Reverse(header.uid));
    let oldest = page.last().copied();
    let more = oldest.is_some_and(|oldest| uids.first().is_some_and(|first| *first < oldest));
    Ok(MailPage {
        headers,
        next_cursor: more
            .then_some(oldest)
            .flatten()
            .map(|uid| format!("{}:{uid}", folder.uid_validity)),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::integrations::imap::imap_session_client::fake::FakeServer;

    fn fetch(uids: &[u32]) -> String {
        let mut reply = String::new();
        for (index, uid) in uids.iter().enumerate() {
            let header = format!("Subject: Message {uid}\r\n\r\n");
            reply.push_str(&format!(
                "* {} FETCH (UID {uid} INTERNALDATE \"0{}-Jan-2026 09:00:00 +0000\" BODY[HEADER.FIELDS (SUBJECT FROM MESSAGE-ID)] {{{}}}\r\n{header})\r\n",
                index + 1,
                uid % 9 + 1,
                header.len()
            ));
        }
        reply.push_str("{tag} OK done\r\n");
        reply
    }

    #[test]
    fn pages_go_newest_first_and_restart_when_the_folder_is_renumbered() {
        let first = fetch(&[30, 20]);
        let second = fetch(&[10]);
        let again = fetch(&[30, 20]);
        let mut session = ImapSession::start(FakeServer::new(&[&first, &second, &again])).unwrap();
        let folder = Folder {
            exists: 3,
            uid_validity: 5,
        };
        let uids = [10, 20, 30];
        let page = read_page(&mut session, &folder, &uids, None, 2).unwrap();
        assert_eq!(
            page.headers.iter().map(|h| h.uid).collect::<Vec<_>>(),
            [30, 20]
        );
        assert_eq!(page.next_cursor.as_deref(), Some("5:20"));
        let page = read_page(&mut session, &folder, &uids, page.next_cursor.as_deref(), 2).unwrap();
        assert_eq!(page.headers[0].subject, "Message 10");
        assert_eq!(page.next_cursor, None);
        // A cursor of another UIDVALIDITY starts from the newest again.
        let page = read_page(&mut session, &folder, &uids, Some("4:20"), 2).unwrap();
        assert_eq!(
            page.headers.iter().map(|h| h.uid).collect::<Vec<_>>(),
            [30, 20]
        );
        let sent = &session_sent(session);
        assert!(sent[0].starts_with("UID FETCH 30,20 "));
    }

    fn session_sent(session: ImapSession<FakeServer>) -> Vec<String> {
        session.into_stream().sent
    }
}
