// Ported from Thunderbird's nsMsgHdr::GetNextReference
// (mailnews/db/msgdb/src/nsMsgHdr.cpp), MPL-2.0.

// ANCHOR: parse_identification_fields
/// The message IDs in a `References`, `In-Reply-To` or `Message-ID` value,
/// without their angle brackets, in order.
///
/// Like Thunderbird, only the first ID may be malformed: if the value has no
/// complete `<…>`, the text from the first non-space character to the end is
/// taken as the ID. After that, only complete `<…>` forms count, and any
/// other text between them is ignored.
#[must_use]
pub fn parse_identification_fields(value: &str) -> Vec<String> {
    let mut ids = Vec::new();
    let mut rest = value;
    let mut first = true;
    while !rest.is_empty() {
        let (id, next) = next_reference(rest, first);
        if let Some(id) = id.filter(|id| !id.is_empty()) {
            ids.push(id.to_owned());
        }
        rest = next;
        first = false;
    }
    ids
}
// ANCHOR_END: parse_identification_fields

/// One step of `GetNextReference`: the next ID, if any, and the text after it.
fn next_reference(text: &str, accept_bare: bool) -> (Option<&str>, &str) {
    let is_space = |c: char| matches!(c, ' ' | '\r' | '\n' | '\t');
    let Some(start) = text.find(|c: char| !is_space(c)) else {
        return (None, "");
    };
    let Some(open) = text[start..].find('<').map(|i| start + i) else {
        return (accept_bare.then_some(&text[start..]), "");
    };
    // A leading `<` is skipped even when no `>` follows.
    let bare = if open == start {
        &text[start + 1..]
    } else {
        &text[start..]
    };
    match text[open + 1..].find('>') {
        Some(len) => (
            Some(&text[open + 1..open + 1 + len]),
            &text[open + 2 + len..],
        ),
        None => (accept_bare.then_some(bare), ""),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn takes_ids_out_of_angle_brackets() {
        assert_eq!(parse_identification_fields("<a@b> <c@d>"), ["a@b", "c@d"]);
    }

    #[test]
    fn accepts_a_bare_first_id() {
        assert_eq!(parse_identification_fields("  bare-id  "), ["bare-id  "]);
    }

    #[test]
    fn empty_and_blank_values_have_no_ids() {
        assert_eq!(parse_identification_fields(""), Vec::<String>::new());
        assert_eq!(parse_identification_fields(" \t\r\n"), Vec::<String>::new());
    }
}
