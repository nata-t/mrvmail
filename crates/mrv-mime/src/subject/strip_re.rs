// Ported from Thunderbird's StripSubjectReplyPrefixes and ReplyPrefixLength
// (mailnews/mime/src/MsgSubjectUtils.cpp), MPL-2.0.

/// The built-in reply prefix, in each of its four spellings.
const BUILT_IN: [&str; 4] = ["Re", "RE", "re", "rE"];

// ANCHOR: strip_reply_prefixes
/// Removes leading reply prefixes and returns the rest, with whether
/// anything was removed (that sets `MessageFlags::HAS_RE`; the result is the
/// `subject_key`).
///
/// A prefix is `Re` in any case, or one of `localized` (matched exactly, as
/// `mailnews.localizedRe` is), followed by `:` or by `[n]:` / `(n):`, where `n`
/// is zero or more digits. Spaces, tabs, line breaks and `\v` before each
/// prefix are skipped; a no-break space is not. `Fwd:` is never removed. When
/// nothing is removed, the subject comes back unchanged, leading spaces and
/// all.
#[must_use]
pub fn strip_reply_prefixes(subject: &str, localized: &[String]) -> (String, bool) {
    let prefixes = BUILT_IN
        .iter()
        .copied()
        .chain(localized.iter().map(String::as_str));
    let bytes = subject.as_bytes();
    let mut cursor = 0;
    let mut stripped = false;
    loop {
        while cursor < bytes.len() && is_skippable(bytes[cursor]) {
            cursor += 1;
        }
        let consumed = prefixes
            .clone()
            .map(|prefix| reply_prefix_length(bytes, cursor, prefix.as_bytes()))
            .find(|&len| len > 0);
        let Some(consumed) = consumed else { break };
        cursor += consumed;
        stripped = true;
    }
    match subject.get(cursor..) {
        Some(rest) if stripped => (rest.to_owned(), true),
        _ => (subject.to_owned(), false),
    }
}
// ANCHOR_END: strip_reply_prefixes

/// ASCII whitespace as Thunderbird's `IsAsciiWhitespace` defines it, plus `\v`.
fn is_skippable(byte: u8) -> bool {
    matches!(byte, b' ' | b'\t' | b'\n' | b'\x0c' | b'\r' | b'\x0b')
}

/// How many bytes a reply prefix at `start` takes, or 0 if there isn't one.
/// At least one byte must follow the prefix word.
fn reply_prefix_length(subject: &[u8], start: usize, prefix: &[u8]) -> usize {
    let remaining = subject.len() - start;
    if prefix.is_empty() || prefix.len() >= remaining || !subject[start..].starts_with(prefix) {
        return 0;
    }
    let mut cursor = start + prefix.len();
    match subject[cursor] {
        b':' => return cursor + 1 - start,
        b'[' | b'(' => cursor += 1,
        _ => return 0,
    }
    while cursor < subject.len() && subject[cursor].is_ascii_digit() {
        cursor += 1;
    }
    let closes = cursor + 1 < subject.len()
        && matches!(subject[cursor], b']' | b')')
        && subject[cursor + 1] == b':';
    if closes { cursor + 2 - start } else { 0 }
}

#[cfg(test)]
#[path = "strip_re_tests.rs"]
mod tests;
