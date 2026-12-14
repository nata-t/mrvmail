use std::borrow::Cow;

use encoding_rs::Encoding;

// ANCHOR: decode_encoded_words
/// Replaces RFC 2047 encoded words (`=?charset?Q|B?text?=`) with their text.
/// Space between two encoded words is dropped, as the RFC requires. A word
/// with an unknown charset or a broken encoding is left as written.
#[must_use]
pub fn decode_encoded_words(text: &str) -> Cow<'_, str> {
    if !text.contains("=?") {
        return Cow::Borrowed(text);
    }
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    let mut after_word = false;
    while let Some((start, end, decoded)) = next_word(rest) {
        let gap = &rest[..start];
        if !(after_word && gap.chars().all(char::is_whitespace)) {
            out.push_str(gap);
        }
        out.push_str(&decoded);
        rest = &rest[end..];
        after_word = true;
    }
    out.push_str(rest);
    Cow::Owned(out)
}
// ANCHOR_END: decode_encoded_words

/// The next well-formed encoded word: where it starts and ends, and its text.
fn next_word(text: &str) -> Option<(usize, usize, String)> {
    let mut from = 0;
    while let Some(offset) = text[from..].find("=?") {
        let start = from + offset;
        if let Some((len, decoded)) = parse_word(&text[start + 2..]) {
            return Some((start, start + 2 + len, decoded));
        }
        from = start + 2;
    }
    None
}

/// Parses `charset?E?text?=` (after the `=?`). Returns the length consumed.
fn parse_word(text: &str) -> Option<(usize, String)> {
    let (charset, rest) = text.split_once('?')?;
    let (kind, rest) = rest.split_once('?')?;
    let encoded = &rest[..rest.find("?=")?];
    if encoded.contains(char::is_whitespace) || charset.is_empty() {
        return None;
    }
    // RFC 2231 allows a language after `*`: `utf-8*en`.
    let label = charset.split('*').next().unwrap_or(charset);
    let encoding = Encoding::for_label(label.trim().as_bytes())?;
    let bytes = match kind {
        "Q" | "q" => decode_q(encoded)?,
        "B" | "b" => mail_parser::Encoding::Base64
            .decode(encoded.as_bytes())
            .into_owned(),
        _ => return None,
    };
    let (decoded, _, _) = encoding.decode(&bytes);
    let consumed = charset.len() + kind.len() + encoded.len() + 4;
    Some((consumed, decoded.into_owned()))
}

/// The Q encoding: `_` is a space and `=XX` is a byte.
fn decode_q(text: &str) -> Option<Vec<u8>> {
    let bytes = text.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'_' => out.push(b' '),
            b'=' => {
                let hex = std::str::from_utf8(bytes.get(i + 1..i + 3)?).ok()?;
                out.push(u8::from_str_radix(hex, 16).ok()?);
                i += 2;
            }
            other => out.push(other),
        }
        i += 1;
    }
    Some(out)
}

#[cfg(test)]
#[path = "rfc2047_tests.rs"]
mod tests;
