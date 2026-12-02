//! The header fields daygic keeps from a message (RFC 5322): Subject, From, To and Message-ID, with folded lines joined and
//! encoded words (RFC 2047, `=?UTF-8?B?...?=`) decoded.

use base64::Engine as _;

/// The fields daygic reads from a header.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct HeaderFields {
    /// The subject, decoded.
    pub subject: String,
    /// The sender, decoded.
    pub from: String,
    /// The recipients, decoded.
    pub to: String,
    /// The Message-ID, if any.
    pub message_id: Option<String>,
}

/// Decodes bytes in a charset daygic knows; Latin-1 and Windows-1252 map byte for byte.
pub fn decode_charset(charset: &str, bytes: &[u8]) -> String {
    match charset.to_lowercase().as_str() {
        "iso-8859-1" | "latin1" | "windows-1252" | "us-ascii" => {
            bytes.iter().map(|byte| char::from(*byte)).collect()
        }
        _ => String::from_utf8_lossy(bytes).to_string(),
    }
}

/// Decodes the Q encoding: `_` is a space and `=XX` a byte.
fn decode_q(text: &str) -> Vec<u8> {
    let bytes = text.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut index = 0;
    while index < bytes.len() {
        match bytes[index] {
            b'_' => out.push(b' '),
            b'=' if index + 2 < bytes.len() => {
                match u8::from_str_radix(&text[index + 1..index + 3], 16) {
                    Ok(byte) => {
                        out.push(byte);
                        index += 2;
                    }
                    Err(_) => out.push(b'='),
                }
            }
            byte => out.push(byte),
        }
        index += 1;
    }
    out
}

/// One encoded word, decoded, or `None` when `word` is not one.
fn decode_word(word: &str) -> Option<String> {
    let inner = word.strip_prefix("=?")?.strip_suffix("?=")?;
    let mut parts = inner.splitn(3, '?');
    let (charset, encoding, text) = (parts.next()?, parts.next()?, parts.next()?);
    let bytes = match encoding {
        "B" | "b" => base64::engine::general_purpose::STANDARD
            .decode(text)
            .ok()?,
        "Q" | "q" => decode_q(text),
        _ => return None,
    };
    Some(decode_charset(charset, &bytes))
}

/// A header value with its encoded words decoded; the space between two encoded words goes.
pub fn decode_value(value: &str) -> String {
    let mut out = String::new();
    let mut previous_encoded = false;
    for (index, token) in value.split(' ').enumerate() {
        match decode_word(token) {
            Some(decoded) => {
                if index > 0 && !previous_encoded {
                    out.push(' ');
                }
                out.push_str(&decoded);
                previous_encoded = true;
            }
            None => {
                if index > 0 {
                    out.push(' ');
                }
                out.push_str(token);
                previous_encoded = false;
            }
        }
    }
    out.trim().to_string()
}

/// The Subject, From, To and Message-ID of a header block.
///
/// # Arguments
///
/// * `header` - the header lines, as the server sent them.
///
/// # Returns
///
/// The fields; a missing field is empty, or `None` for the Message-ID.
pub fn header_fields(header: &str) -> HeaderFields {
    // Folded lines start with a space or a tab: join them to the line before.
    let unfolded = header
        .replace("\r\n ", " ")
        .replace("\r\n\t", " ")
        .replace("\n ", " ")
        .replace("\n\t", " ");
    let mut fields = HeaderFields::default();
    for line in unfolded.lines() {
        let Some((name, value)) = line.split_once(':') else {
            continue;
        };
        let value = value.trim();
        match name.trim().to_lowercase().as_str() {
            "subject" => fields.subject = decode_value(value),
            "from" => fields.from = decode_value(value),
            "to" => fields.to = decode_value(value),
            "message-id" if !value.is_empty() => fields.message_id = Some(value.to_string()),
            _ => {}
        }
    }
    fields
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn folded_and_encoded_fields_are_decoded() {
        let header = "Subject: =?utf-8?Q?Caf=C3=A9_amanh=C3=A3?=\r\n =?UTF-8?B?w6BzIDEw?=\r\nFrom: =?ISO-8859-1?Q?Jo=E3o?= <joao@example.com>\r\nX-Other: x\r\n\r\n";
        let fields = header_fields(header);
        assert_eq!(fields.subject, "Café amanhãàs 10");
        assert_eq!(fields.from, "João <joao@example.com>");
        assert_eq!(fields.message_id, None);
    }

    #[test]
    fn plain_fields_stay_as_they_are() {
        let fields =
            header_fields("Subject: Plan for = Friday\nFrom: a@b.com\nMessage-ID: <x@y>\n");
        assert_eq!(
            fields,
            HeaderFields {
                subject: "Plan for = Friday".to_string(),
                from: "a@b.com".to_string(),
                to: String::new(),
                message_id: Some("<x@y>".to_string()),
            }
        );
    }
}
