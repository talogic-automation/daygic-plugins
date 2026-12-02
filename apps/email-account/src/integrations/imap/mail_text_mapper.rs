//! The text of a message (RFC 2045, RFC 2046): its first `text/plain` part, or its first
//! `text/html` part with the tags taken out, decoded from base64 or quoted-printable and its
//! charset. Attachments and other parts are skipped. Quoted replies, forwarded blocks and the
//! signature are dropped, and the text is capped, so only what the writer wrote is kept.

use base64::Engine as _;

use super::mail_header_mapper::decode_charset;

/// The most characters of text kept from one message.
pub const MAX_TEXT_CHARS: usize = 2_000;

/// How deep nested multipart parts are followed.
const MAX_DEPTH: usize = 6;

/// Lines that end a reply's own text and start the quoted message (several languages).
const REPLY_ENDINGS: [&str; 6] = [
    "wrote:",
    "escreveu:",
    "schrieb:",
    "a écrit :",
    "a écrit:",
    "escribió:",
];

/// Lines from which the rest is a signature or a phone's footer.
const SIGNATURE_STARTS: [&str; 4] = [
    "sent from my ",
    "enviado do meu ",
    "enviado de meu ",
    "get outlook for ",
];

/// Splits a message or a part into its header block and its body.
fn split_part(raw: &[u8]) -> (String, &[u8]) {
    let crlf = raw
        .windows(4)
        .position(|w| w == b"\r\n\r\n")
        .map(|at| (at, 4));
    let lf = raw.windows(2).position(|w| w == b"\n\n").map(|at| (at, 2));
    let split = match (crlf, lf) {
        (Some(a), Some(b)) => Some(if a.0 <= b.0 { a } else { b }),
        (a, b) => a.or(b),
    };
    match split {
        Some((at, size)) => (
            String::from_utf8_lossy(&raw[..at]).to_string(),
            &raw[at + size..],
        ),
        None => (String::from_utf8_lossy(raw).to_string(), &[]),
    }
}

/// The value of a header field in a header block (folded lines joined), if present.
pub fn header_value(header: &str, name: &str) -> Option<String> {
    let unfolded = header
        .replace("\r\n ", " ")
        .replace("\r\n\t", " ")
        .replace("\n ", " ")
        .replace("\n\t", " ");
    unfolded.lines().find_map(|line| {
        let (field, value) = line.split_once(':')?;
        field
            .trim()
            .eq_ignore_ascii_case(name)
            .then(|| value.trim().to_string())
    })
}

/// A parameter of a header value, such as `boundary` or `charset`, without quotes.
fn parameter(value: &str, name: &str) -> Option<String> {
    value.split(';').skip(1).find_map(|part| {
        let (key, found) = part.split_once('=')?;
        key.trim()
            .eq_ignore_ascii_case(name)
            .then(|| found.trim().trim_matches('"').to_string())
    })
}

/// Decodes quoted-printable: `=XX` is a byte and `=` at a line's end joins the next line.
fn decode_quoted_printable(body: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(body.len());
    let mut index = 0;
    while index < body.len() {
        if body[index] == b'=' {
            let rest = &body[index + 1..];
            if rest.starts_with(b"\r\n") {
                index += 3;
                continue;
            }
            if rest.starts_with(b"\n") {
                index += 2;
                continue;
            }
            if rest.len() >= 2 {
                if let Ok(byte) = u8::from_str_radix(&String::from_utf8_lossy(&rest[..2]), 16) {
                    out.push(byte);
                    index += 3;
                    continue;
                }
            }
        }
        out.push(body[index]);
        index += 1;
    }
    out
}

/// Decodes base64, ignoring line breaks; a message cut short keeps its whole groups only.
fn decode_base64(body: &[u8]) -> Vec<u8> {
    let mut clean: Vec<u8> = body
        .iter()
        .copied()
        .filter(|byte| !byte.is_ascii_whitespace())
        .collect();
    let whole = clean.len() - clean.len() % 4;
    clean.truncate(whole);
    base64::engine::general_purpose::STANDARD
        .decode(&clean)
        .unwrap_or_default()
}

/// A part's text, by its transfer encoding and charset.
fn decode_body(header: &str, body: &[u8]) -> String {
    let encoding = header_value(header, "Content-Transfer-Encoding")
        .unwrap_or_default()
        .to_lowercase();
    let bytes = match encoding.trim() {
        "base64" => decode_base64(body),
        "quoted-printable" => decode_quoted_printable(body),
        _ => body.to_vec(),
    };
    let charset = header_value(header, "Content-Type")
        .and_then(|value| parameter(&value, "charset"))
        .unwrap_or_else(|| "utf-8".to_string());
    decode_charset(&charset, &bytes)
}

/// Text found in a part: plain text, or HTML still to be stripped.
enum Found {
    Plain(String),
    Html(String),
}

/// The parts of a multipart body, between its boundary lines.
fn parts_of<'a>(body: &'a [u8], boundary: &str) -> Vec<&'a [u8]> {
    let marker = format!("--{boundary}");
    let marker = marker.as_bytes();
    let mut starts = Vec::new();
    let mut index = 0;
    while let Some(found) = body[index..]
        .windows(marker.len())
        .position(|window| window == marker)
    {
        let at = index + found;
        let line_start = at == 0 || body[at - 1] == b'\n';
        if line_start {
            starts.push(at);
        }
        index = at + marker.len();
        if index >= body.len() {
            break;
        }
    }
    let mut parts = Vec::new();
    for (position, start) in starts.iter().enumerate() {
        let after = start + marker.len();
        if body[after..].starts_with(b"--") {
            break;
        }
        let content_start = body[after..]
            .iter()
            .position(|byte| *byte == b'\n')
            .map_or(body.len(), |line_end| after + line_end + 1);
        let end = starts.get(position + 1).copied().unwrap_or(body.len());
        if content_start < end {
            parts.push(&body[content_start..end]);
        }
    }
    parts
}

fn find_text(raw: &[u8], depth: usize) -> Option<Found> {
    let (header, body) = split_part(raw);
    let content_type =
        header_value(&header, "Content-Type").unwrap_or_else(|| "text/plain".to_string());
    let kind = content_type
        .split(';')
        .next()
        .unwrap_or_default()
        .trim()
        .to_lowercase();
    let attachment = header_value(&header, "Content-Disposition")
        .is_some_and(|value| value.to_lowercase().starts_with("attachment"));
    if attachment {
        return None;
    }
    if kind.starts_with("multipart/") {
        if depth >= MAX_DEPTH {
            return None;
        }
        let boundary = parameter(&content_type, "boundary")?;
        let mut html = None;
        for part in parts_of(body, &boundary) {
            match find_text(part, depth + 1) {
                Some(Found::Plain(text)) => return Some(Found::Plain(text)),
                Some(Found::Html(text)) if html.is_none() => html = Some(text),
                _ => {}
            }
        }
        return html.map(Found::Html);
    }
    match kind.as_str() {
        "text/plain" => Some(Found::Plain(decode_body(&header, body))),
        "text/html" => Some(Found::Html(decode_body(&header, body))),
        _ => None,
    }
}

/// Removes every `<tag ...>...</tag>` block of one tag name, case-insensitive.
fn drop_blocks(html: &str, tag: &str) -> String {
    let lower = html.to_lowercase();
    let open = format!("<{tag}");
    let close = format!("</{tag}>");
    let mut out = String::with_capacity(html.len());
    let mut index = 0;
    while let Some(found) = lower[index..].find(&open) {
        let start = index + found;
        out.push_str(&html[index..start]);
        match lower[start..].find(&close) {
            Some(end) => index = start + end + close.len(),
            None => {
                index = html.len();
                break;
            }
        }
    }
    if index < html.len() {
        out.push_str(&html[index..]);
    }
    out
}

/// Plain text from HTML: no scripts, styles or quoted blocks, line breaks for block ends, no
/// tags, and the common entities decoded.
pub fn html_text(html: &str) -> String {
    let mut text = html.to_string();
    for tag in ["script", "style", "head", "blockquote"] {
        text = drop_blocks(&text, tag);
    }
    let mut out = String::with_capacity(text.len());
    let mut in_tag = false;
    let mut tag = String::new();
    for ch in text.chars() {
        match (in_tag, ch) {
            (false, '<') => {
                in_tag = true;
                tag.clear();
            }
            (true, '>') => {
                in_tag = false;
                let name = tag
                    .trim_start_matches('/')
                    .split([' ', '/'])
                    .next()
                    .unwrap_or_default()
                    .to_lowercase();
                if matches!(
                    name.as_str(),
                    "br" | "p" | "div" | "li" | "tr" | "h1" | "h2" | "h3"
                ) {
                    out.push('\n');
                }
            }
            (true, other) => tag.push(other),
            (false, other) => out.push(other),
        }
    }
    out.replace("&nbsp;", " ")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&amp;", "&")
}

fn is_reply_header(line: &str) -> bool {
    let lower = line.trim().to_lowercase();
    REPLY_ENDINGS.iter().any(|ending| lower.ends_with(ending))
}

/// The writer's own words: quoted lines (`>`), the quoted message after "On … wrote:", a
/// forwarded or original message block and the signature are dropped; blank runs become one
/// line, and the text is cut at `max_chars` characters.
pub fn own_words(text: &str, max_chars: usize) -> String {
    let lines: Vec<&str> = text.lines().collect();
    let mut kept: Vec<&str> = Vec::new();
    for (index, line) in lines.iter().enumerate() {
        let trimmed = line.trim();
        let lower = trimmed.to_lowercase();
        if *line == "-- " || trimmed == "--" {
            break;
        }
        if SIGNATURE_STARTS
            .iter()
            .any(|start| lower.starts_with(start))
        {
            break;
        }
        if is_reply_header(trimmed)
            || lower.contains("-----original message-----")
            || lower.contains("----- original message -----")
            || lower.contains("---------- forwarded message")
            || trimmed.starts_with("________________")
        {
            break;
        }
        if lower.starts_with("from:")
            && lines[index + 1..]
                .iter()
                .find(|next| !next.trim().is_empty())
                .is_some_and(|next| {
                    let next = next.trim().to_lowercase();
                    next.starts_with("sent:") || next.starts_with("date:")
                })
        {
            break;
        }
        if trimmed.starts_with('>') {
            continue;
        }
        if trimmed.is_empty() && kept.last().is_none_or(|last| last.is_empty()) {
            continue;
        }
        kept.push(trimmed);
    }
    let joined = kept.join("\n");
    let joined = joined.trim();
    if joined.chars().count() <= max_chars {
        return joined.to_string();
    }
    let mut cut: String = joined.chars().take(max_chars).collect();
    cut.push('…');
    cut
}

/// The writer's own words in a message, from its raw bytes (the whole message, or its first
/// bytes): the first plain-text part, else the first HTML part as text, cleaned by
/// [`own_words`] and capped at [`MAX_TEXT_CHARS`]. Empty when it has no text part.
pub fn message_text(raw: &[u8]) -> String {
    let text = match find_text(raw, 0) {
        Some(Found::Plain(text)) => text,
        Some(Found::Html(html)) => html_text(&html),
        None => return String::new(),
    };
    own_words(&text, MAX_TEXT_CHARS)
}

/// The header block of a message, from its raw bytes.
pub fn header_block(raw: &[u8]) -> String {
    split_part(raw).0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_plain_message_keeps_its_own_words_only() {
        let raw = b"Subject: Quote\r\nContent-Type: text/plain; charset=utf-8\r\n\r\nHi Sam,\r\n\r\n\r\nThe tray is fine, go ahead.\r\n\r\nOn Mon, 30 Nov 2026, Sam <sam@example.test> wrote:\r\n> The quote is 300.\r\n";
        assert_eq!(message_text(raw), "Hi Sam,\n\nThe tray is fine, go ahead.");
    }

    #[test]
    fn the_signature_and_an_outlook_original_are_dropped() {
        let text = "Booked for Friday.\n> old\n-- \nAna\n07700 900123";
        assert_eq!(own_words(text, 100), "Booked for Friday.");
        let outlook =
            "Yes please.\n\nFrom: Garage <g@example.test>\nSent: Monday\nSubject: Service";
        assert_eq!(own_words(outlook, 100), "Yes please.");
        assert_eq!(own_words("Fine.\nSent from my iPhone", 100), "Fine.");
    }

    #[test]
    fn multipart_prefers_plain_text_and_skips_attachments() {
        let raw = b"Content-Type: multipart/mixed; boundary=\"outer\"\r\n\r\n--outer\r\nContent-Type: multipart/alternative; boundary=inner\r\n\r\n--inner\r\nContent-Type: text/html\r\n\r\n<p>HTML</p>\r\n--inner\r\nContent-Type: text/plain; charset=\"iso-8859-1\"\r\nContent-Transfer-Encoding: quoted-printable\r\n\r\nReuni=E3o na sexta=\r\n feira\r\n--inner--\r\n--outer\r\nContent-Type: application/pdf\r\nContent-Disposition: attachment; filename=quote.pdf\r\nContent-Transfer-Encoding: base64\r\n\r\nJVBERi0x\r\n--outer--\r\n";
        assert_eq!(message_text(raw), "Reunião na sexta feira");
    }

    #[test]
    fn html_only_mail_becomes_text_without_tags_styles_or_quotes() {
        let raw = b"Content-Type: text/html; charset=utf-8\r\nContent-Transfer-Encoding: base64\r\n\r\nPHN0eWxlPnB7fTwvc3R5bGU+PHA+WW91ciBib29raW5nICZhbXA7IHRpY2tldDwvcD48YmxvY2txdW90ZT5vbGQ8L2Jsb2NrcXVvdGU+";
        assert_eq!(message_text(raw), "Your booking & ticket");
    }

    #[test]
    fn long_text_is_capped_and_a_message_without_text_is_empty() {
        let long = "word ".repeat(1_000);
        let capped = own_words(&long, 50);
        assert_eq!(capped.chars().count(), 51);
        assert!(capped.ends_with('…'));
        let image = b"Content-Type: image/png\r\n\r\nPNG";
        assert_eq!(message_text(image), "");
    }

    #[test]
    fn a_message_cut_short_keeps_what_it_has() {
        let raw = b"Content-Type: text/plain\r\nContent-Transfer-Encoding: base64\r\n\r\nSGVsbG8gdGhlcmUs";
        assert_eq!(message_text(raw), "Hello there,");
        assert_eq!(
            header_value(&header_block(raw), "content-type").as_deref(),
            Some("text/plain")
        );
    }
}
