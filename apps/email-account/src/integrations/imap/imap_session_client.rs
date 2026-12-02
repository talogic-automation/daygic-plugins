//! A read-only IMAP session (RFC 9051, the IMAP4rev1 subset every provider speaks): log in,
//! list the folders, open one with EXAMINE (never SELECT), list its UIDs, and fetch the first
//! bytes of each message with BODY.PEEK (never BODY), so the mailbox is never changed: no message
//! is marked read (ADR 0024). Of each message it keeps the header fields and its own words.

use std::io::{BufRead, BufReader, Read, Write};

use super::mail_text_mapper::{header_block, message_text};
use super::mailbox_list_mapper::{list_entry, MailboxEntry};

/// The most bytes of one message fetched: enough for its headers and its first text part, not
/// its attachments.
pub const FETCH_BYTES: usize = 32 * 1024;

/// One message, as daygic keeps it: its header fields and its own words.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MailHeader {
    /// Its UID in the folder.
    pub uid: u32,
    /// When the server received it, in UTC milliseconds.
    pub at_ms: i64,
    /// Its subject, decoded.
    pub subject: String,
    /// Who sent it, decoded.
    pub from: String,
    /// Who it went to, decoded.
    pub to: String,
    /// Its Message-ID, when it has one.
    pub message_id: Option<String>,
    /// The writer's own words: its text without quoted replies or the signature, capped.
    pub text: String,
}

/// A folder opened read-only.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Folder {
    /// How many messages it holds.
    pub exists: u32,
    /// Its UIDVALIDITY: when it changes, the UIDs mean other messages.
    pub uid_validity: u32,
}

/// Why an IMAP step failed, in words the person can act on.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ImapError {
    /// The server refused the login.
    Login(String),
    /// The server said NO or BAD to another command.
    Refused(String),
    /// The connection failed, or the server answered something daygic does not read.
    Connection(String),
}

impl std::fmt::Display for ImapError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Login(message) | Self::Refused(message) | Self::Connection(message) => {
                formatter.write_str(message)
            }
        }
    }
}

/// One untagged response, with its literals (`{n}` followed by n bytes) taken out.
struct Untagged {
    text: String,
    literals: Vec<Vec<u8>>,
}

/// The plain message for a refused login, from what the server said.
fn login_message(server: &str) -> String {
    let lower = server.to_lowercase();
    if lower.contains("application-specific password") || lower.contains("app password") {
        "this account needs an app password: make one with the steps above".to_string()
    } else if lower.contains("imap")
        && (lower.contains("disabled") || lower.contains("not enabled"))
    {
        "IMAP is turned off for this account: turn it on in its email settings".to_string()
    } else {
        "the address or the password was not accepted: check them, and use an app password if the provider has one".to_string()
    }
}

/// Quotes a string for IMAP; `None` when it holds a line break, which a quoted string cannot.
fn quoted(text: &str) -> Option<String> {
    if text.contains(['\r', '\n']) {
        return None;
    }
    Some(format!(
        "\"{}\"",
        text.replace('\\', "\\\\").replace('"', "\\\"")
    ))
}

/// An IMAP session over a stream that already speaks TLS.
pub struct ImapSession<S: Read + Write> {
    reader: BufReader<S>,
    next_tag: u32,
}

impl<S: Read + Write> ImapSession<S> {
    /// Starts a session: reads the server's greeting.
    ///
    /// # Errors
    ///
    /// [`ImapError::Connection`] when the greeting is not an OK.
    pub fn start(stream: S) -> Result<Self, ImapError> {
        let mut session = Self {
            reader: BufReader::new(stream),
            next_tag: 1,
        };
        let greeting = session.read_line()?;
        if !greeting.starts_with("* OK") && !greeting.starts_with("* PREAUTH") {
            return Err(ImapError::Connection(
                "the server did not greet daygic".to_string(),
            ));
        }
        Ok(session)
    }

    fn read_line(&mut self) -> Result<String, ImapError> {
        let mut line = String::new();
        let read = self
            .reader
            .read_line(&mut line)
            .map_err(|error| ImapError::Connection(format!("the connection failed: {error}")))?;
        if read == 0 {
            return Err(ImapError::Connection(
                "the server closed the connection".to_string(),
            ));
        }
        Ok(line.trim_end_matches(['\r', '\n']).to_string())
    }

    /// Sends a command and reads its responses up to its tagged answer.
    fn command(&mut self, command: &str) -> Result<(Vec<Untagged>, Result<(), String>), ImapError> {
        let tag = format!("d{}", self.next_tag);
        self.next_tag += 1;
        let stream = self.reader.get_mut();
        stream
            .write_all(format!("{tag} {command}\r\n").as_bytes())
            .and_then(|()| stream.flush())
            .map_err(|error| ImapError::Connection(format!("the connection failed: {error}")))?;
        let mut untagged = Vec::new();
        loop {
            let mut line = self.read_line()?;
            if let Some(rest) = line.strip_prefix(&format!("{tag} ")) {
                let outcome = if rest.starts_with("OK") {
                    Ok(())
                } else {
                    Err(rest.to_string())
                };
                return Ok((untagged, outcome));
            }
            let mut literals = Vec::new();
            // A line that ends with {n} goes on after n bytes of literal.
            while let Some(size) = literal_size(&line) {
                let mut bytes = vec![0; size];
                self.reader.read_exact(&mut bytes).map_err(|error| {
                    ImapError::Connection(format!("the connection failed: {error}"))
                })?;
                literals.push(bytes);
                let rest = self.read_line()?;
                line = format!("{line}\u{0}{rest}");
            }
            untagged.push(Untagged {
                text: line,
                literals,
            });
        }
    }

    /// Logs in.
    ///
    /// # Errors
    ///
    /// [`ImapError::Login`] with a plain message when the server refuses it.
    pub fn login(&mut self, user: &str, password: &str) -> Result<(), ImapError> {
        let (Some(user), Some(password)) = (quoted(user), quoted(password)) else {
            return Err(ImapError::Login(
                "the address or the password has a line break".to_string(),
            ));
        };
        let (_, outcome) = self.command(&format!("LOGIN {user} {password}"))?;
        outcome.map_err(|server| ImapError::Login(login_message(&server)))
    }

    /// The account's folders, with LIST.
    ///
    /// # Errors
    ///
    /// [`ImapError::Refused`] when the server refuses the list.
    pub fn folders(&mut self) -> Result<Vec<MailboxEntry>, ImapError> {
        let (lines, outcome) = self.command("LIST \"\" \"*\"")?;
        outcome.map_err(ImapError::Refused)?;
        Ok(lines
            .iter()
            .filter_map(|line| list_entry(&line.text, line.literals.first().map(Vec::as_slice)))
            .collect())
    }

    /// Opens a folder read-only, with EXAMINE.
    ///
    /// # Errors
    ///
    /// [`ImapError::Refused`] when the folder cannot be opened.
    pub fn examine(&mut self, folder: &str) -> Result<Folder, ImapError> {
        let name = quoted(folder)
            .ok_or_else(|| ImapError::Refused(format!("{folder} is not a folder name")))?;
        let (lines, outcome) = self.command(&format!("EXAMINE {name}"))?;
        outcome.map_err(|server| {
            ImapError::Refused(format!("the folder {folder} cannot be read: {server}"))
        })?;
        let mut opened = Folder {
            exists: 0,
            uid_validity: 0,
        };
        for line in &lines {
            let words: Vec<&str> = line.text.split_whitespace().collect();
            if words.get(2) == Some(&"EXISTS") {
                opened.exists = words[1].parse().unwrap_or(0);
            }
            if let Some(at) = line.text.find("[UIDVALIDITY ") {
                let value = &line.text[at + 13..];
                opened.uid_validity = value
                    .split(']')
                    .next()
                    .and_then(|number| number.trim().parse().ok())
                    .unwrap_or(0);
            }
        }
        Ok(opened)
    }

    /// The UIDs of the open folder, oldest first.
    ///
    /// # Errors
    ///
    /// [`ImapError::Refused`] when the search fails.
    pub fn uids(&mut self) -> Result<Vec<u32>, ImapError> {
        let (lines, outcome) = self.command("UID SEARCH ALL")?;
        outcome.map_err(ImapError::Refused)?;
        let mut uids: Vec<u32> = lines
            .iter()
            .filter_map(|line| line.text.strip_prefix("* SEARCH"))
            .flat_map(|numbers| numbers.split_whitespace().filter_map(|n| n.parse().ok()))
            .collect();
        uids.sort_unstable();
        Ok(uids)
    }

    /// Fetches the first [`FETCH_BYTES`] of each of `uids` with BODY.PEEK, so nothing is marked
    /// read, and keeps their header fields and their own words.
    ///
    /// # Errors
    ///
    /// [`ImapError::Refused`] when the fetch fails.
    pub fn headers(&mut self, uids: &[u32]) -> Result<Vec<MailHeader>, ImapError> {
        if uids.is_empty() {
            return Ok(Vec::new());
        }
        let set = uids
            .iter()
            .map(u32::to_string)
            .collect::<Vec<_>>()
            .join(",");
        let (lines, outcome) = self.command(&format!(
            "UID FETCH {set} (UID INTERNALDATE BODY.PEEK[]<0.{FETCH_BYTES}>)"
        ))?;
        outcome.map_err(ImapError::Refused)?;
        Ok(lines.iter().filter_map(header_of).collect())
    }

    /// The stream, for tests that check what was sent.
    #[cfg(test)]
    pub fn into_stream(self) -> S {
        self.reader.into_inner()
    }

    /// Logs out; a failure is ignored, the session ends either way.
    pub fn logout(mut self) {
        let _ = self.command("LOGOUT");
    }
}

/// The size of the literal a line ends with (`{123}`), if it ends with one.
fn literal_size(line: &str) -> Option<usize> {
    let open = line.strip_suffix('}')?.rfind('{')?;
    line[open + 1..line.len() - 1].parse().ok()
}

/// The value after `key` in a FETCH response, up to the next space or parenthesis.
fn atom_after<'a>(text: &'a str, key: &str) -> Option<&'a str> {
    let start = text.find(key)? + key.len();
    text[start..].split([' ', ')']).next()
}

/// The quoted INTERNALDATE of a FETCH response, as UTC milliseconds.
fn internal_date(text: &str) -> Option<i64> {
    let start = text.find("INTERNALDATE \"")? + 14;
    let end = text[start..].find('"')? + start;
    let value = text[start..end].trim();
    chrono::DateTime::parse_from_str(value, "%d-%b-%Y %H:%M:%S %z")
        .ok()
        .map(|date| date.timestamp_millis())
}

fn header_of(line: &Untagged) -> Option<MailHeader> {
    if !line.text.contains(" FETCH (") {
        return None;
    }
    let uid = atom_after(&line.text, "UID ")?.parse().ok()?;
    let at_ms = internal_date(&line.text)?;
    let raw = line.literals.first().map(Vec::as_slice).unwrap_or_default();
    let fields = super::mail_header_mapper::header_fields(&header_block(raw));
    Some(MailHeader {
        uid,
        at_ms,
        subject: fields.subject,
        from: fields.from,
        to: fields.to,
        message_id: fields.message_id,
        text: message_text(raw),
    })
}

#[cfg(test)]
pub mod fake {
    //! A scripted IMAP server for tests: it answers each command with the next reply, with the
    //! tags filled in, and keeps the commands it was sent.

    use std::io::{Cursor, Read, Write};

    /// The fake stream.
    pub struct FakeServer {
        replies: Vec<String>,
        out: Cursor<Vec<u8>>,
        /// The commands daygic sent, without their tags.
        pub sent: Vec<String>,
        pending: Vec<u8>,
    }

    impl FakeServer {
        /// A server that greets, then answers the n-th command with `replies[n]`, where `{tag}`
        /// is the command's tag.
        pub fn new(replies: &[&str]) -> Self {
            Self {
                replies: replies
                    .iter()
                    .rev()
                    .map(|reply| (*reply).to_string())
                    .collect(),
                out: Cursor::new(b"* OK IMAP4rev1 ready\r\n".to_vec()),
                sent: Vec::new(),
                pending: Vec::new(),
            }
        }
    }

    impl Read for FakeServer {
        fn read(&mut self, buffer: &mut [u8]) -> std::io::Result<usize> {
            self.out.read(buffer)
        }
    }

    impl Write for FakeServer {
        fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
            self.pending.extend_from_slice(bytes);
            while let Some(end) = self.pending.windows(2).position(|pair| pair == b"\r\n") {
                let line: Vec<u8> = self.pending.drain(..end + 2).collect();
                let line = String::from_utf8_lossy(&line).trim_end().to_string();
                let (tag, command) = line.split_once(' ').unwrap();
                self.sent.push(command.to_string());
                let reply = self
                    .replies
                    .pop()
                    .unwrap_or_else(|| "{tag} BAD no reply\r\n".to_string());
                let position = self.out.position();
                let mut rest = self.out.get_ref()[usize::try_from(position).unwrap()..].to_vec();
                rest.extend_from_slice(reply.replace("{tag}", tag).as_bytes());
                self.out = Cursor::new(rest);
            }
            Ok(bytes.len())
        }

        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::fake::FakeServer;
    use super::*;

    const MESSAGE: &str = "Subject: =?UTF-8?B?UmV1bmnDo28=?= on Friday\r\nFrom: Sam <sam@example.com>\r\nTo: Me <me@example.com>\r\nMessage-ID: <m1@example.com>\r\n\r\nSee you at ten.\r\n> earlier\r\n";

    fn fetch_reply() -> String {
        format!(
            "* 2 FETCH (UID 41 INTERNALDATE \"07-Jan-2026 09:30:00 +0000\" BODY[]<0> {{{}}}\r\n{MESSAGE})\r\n{{tag}} OK done\r\n",
            MESSAGE.len()
        )
    }

    #[test]
    fn reads_a_folder_without_changing_it() {
        let reply = fetch_reply();
        let server = FakeServer::new(&[
            "{tag} OK logged in\r\n",
            "* 2 EXISTS\r\n* OK [UIDVALIDITY 777] ok\r\n{tag} OK [READ-ONLY] EXAMINE done\r\n",
            "* SEARCH 41 7\r\n{tag} OK done\r\n",
            &reply,
            "* BYE\r\n{tag} OK bye\r\n",
        ]);
        let mut session = ImapSession::start(server).unwrap();
        session.login("me@example.com", "pass \"word\"").unwrap();
        let folder = session.examine("INBOX").unwrap();
        assert_eq!(
            folder,
            Folder {
                exists: 2,
                uid_validity: 777
            }
        );
        assert_eq!(session.uids().unwrap(), [7, 41]);
        let headers = session.headers(&[41]).unwrap();
        assert_eq!(
            headers,
            [MailHeader {
                uid: 41,
                at_ms: 1_767_778_200_000,
                subject: "Reunião on Friday".to_string(),
                from: "Sam <sam@example.com>".to_string(),
                to: "Me <me@example.com>".to_string(),
                message_id: Some("<m1@example.com>".to_string()),
                text: "See you at ten.".to_string(),
            }]
        );
        let sent = session.reader.get_ref().sent.clone();
        assert_eq!(sent[0], "LOGIN \"me@example.com\" \"pass \\\"word\\\"\"");
        assert!(sent.iter().all(|command| !command.starts_with("SELECT")));
        assert!(
            sent[3].contains("BODY.PEEK[]<0.32768>"),
            "messages are peeked, never marked read, and only their first bytes"
        );
        assert!(sent
            .iter()
            .all(|command| !command.contains("STORE") && !command.contains("EXPUNGE")));
    }

    #[test]
    fn the_folders_are_listed() {
        let server = FakeServer::new(&[
            "* LIST (\\HasNoChildren) \"/\" \"INBOX\"\r\n* LIST (\\HasNoChildren \\Sent) \"/\" \"[Gmail]/Sent Mail\"\r\n{tag} OK LIST done\r\n",
        ]);
        let mut session = ImapSession::start(server).unwrap();
        let folders = session.folders().unwrap();
        assert_eq!(folders.len(), 2);
        assert_eq!(folders[1].name, "[Gmail]/Sent Mail");
        assert_eq!(session.into_stream().sent, ["LIST \"\" \"*\""]);
    }

    #[test]
    fn a_refused_login_says_what_to_do() {
        let app_password =
            FakeServer::new(&["{tag} NO [ALERT] Application-specific password required\r\n"]);
        let error = ImapSession::start(app_password)
            .unwrap()
            .login("a@gmail.com", "x")
            .unwrap_err();
        assert!(error.to_string().contains("app password"), "{error}");
        let off = FakeServer::new(&["{tag} NO IMAP access is disabled for this account\r\n"]);
        let error = ImapSession::start(off)
            .unwrap()
            .login("a@b.com", "x")
            .unwrap_err();
        assert!(error.to_string().contains("IMAP is turned off"), "{error}");
        let wrong = FakeServer::new(&["{tag} NO [AUTHENTICATIONFAILED] Invalid credentials\r\n"]);
        let error = ImapSession::start(wrong)
            .unwrap()
            .login("a@b.com", "x")
            .unwrap_err();
        assert!(matches!(error, ImapError::Login(_)));
        let mut session = ImapSession::start(FakeServer::new(&[])).unwrap();
        assert!(session.login("a@b.com", "line\r\nbreak").is_err());
    }
}
