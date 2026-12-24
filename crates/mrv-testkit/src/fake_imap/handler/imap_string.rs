//! IMAP strings in responses: `NIL`, a quoted string, or a literal for text
//! a quoted string can't carry (RFC 3501 §4.3).

/// A quoted string when it can be one, else a literal.
pub(crate) fn string(text: &[u8]) -> Vec<u8> {
    let quotable = text.iter().all(|&b| (0x20..0x7f).contains(&b));
    if quotable {
        let mut out = vec![b'"'];
        for &byte in text {
            if byte == b'"' || byte == b'\\' {
                out.push(b'\\');
            }
            out.push(byte);
        }
        out.push(b'"');
        return out;
    }
    let mut out = format!("{{{}}}\r\n", text.len()).into_bytes();
    out.extend_from_slice(text);
    out
}

/// `NIL` for nothing, else [`string`].
pub(crate) fn nstring(text: Option<&str>) -> Vec<u8> {
    text.map_or_else(|| b"NIL".to_vec(), |t| string(t.as_bytes()))
}

/// A parenthesized list of already-rendered items, or `NIL` when empty.
pub(crate) fn list_or_nil(items: &[Vec<u8>]) -> Vec<u8> {
    if items.is_empty() {
        return b"NIL".to_vec();
    }
    let mut out = vec![b'('];
    out.extend(items.join(&b' '));
    out.push(b')');
    out
}

/// A parenthesized list of items separated by spaces.
pub(crate) fn list(items: &[Vec<u8>]) -> Vec<u8> {
    let mut out = vec![b'('];
    out.extend(items.join(&b' '));
    out.push(b')');
    out
}
