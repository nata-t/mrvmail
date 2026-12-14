// Ported from Thunderbird's IsReallyReallyFromLine
// (mailnews/base/src/MboxMsgInputStream.cpp), MPL-2.0.

/// Whether `line` starts with the mbox separator `From ` (with the space).
#[must_use]
pub fn is_from_line(line: &[u8]) -> bool {
    line.starts_with(b"From ")
}

// ANCHOR: is_really_from_line
/// Whether `line` is a real message separator rather than a body line that
/// happens to start with `From `. Following Thunderbird, it must be followed
/// by two header-like lines (`Name: value`); folded continuation lines
/// between them are skipped. Running out of lines counts as yes, giving a
/// truncated last message the benefit of the doubt.
#[must_use]
pub fn is_really_from_line(line: &[u8], following: &[Vec<u8>]) -> bool {
    if !is_from_line(line) {
        return false;
    }
    let mut headers = 0;
    for next in following {
        if headers > 0 && matches!(next.first(), Some(b' ' | b'\t')) {
            continue;
        }
        if !is_header_line(next) {
            return false;
        }
        headers += 1;
        if headers == 2 {
            return true;
        }
    }
    true
}
// ANCHOR_END: is_really_from_line

/// How many lines after a `From ` line [`is_really_from_line`] may look at
/// before deciding: two headers plus some folded lines between them.
pub const LOOKAHEAD: usize = 8;

/// `Name:` where the name is printable ASCII other than `:` (RFC 5322).
fn is_header_line(line: &[u8]) -> bool {
    let name_len = line
        .iter()
        .take_while(|&&b| (33..=126).contains(&b) && b != b':')
        .count();
    name_len > 0 && line.get(name_len) == Some(&b':')
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lines(text: &str) -> Vec<Vec<u8>> {
        text.split_inclusive('\n')
            .map(|l| l.as_bytes().to_vec())
            .collect()
    }

    #[test]
    fn needs_two_headers_after_it() {
        assert!(is_really_from_line(
            b"From \r\n",
            &lines("To: a\r\nFrom: b\r\n")
        ));
        assert!(!is_really_from_line(
            b"From here\r\n",
            &lines("But: it's not really.\r\nThe last line\r\n")
        ));
        assert!(!is_really_from_line(
            b"From \r\n",
            &lines("Here\r\nTo: x\r\n")
        ));
    }

    #[test]
    fn skips_folded_lines_between_headers() {
        assert!(is_really_from_line(
            b"From \r\n",
            &lines("X-Blah: multi\r\n   line\r\nTo: x\r\n")
        ));
    }

    #[test]
    fn running_out_of_lines_counts_as_yes() {
        assert!(is_really_from_line(
            b"From \r\n",
            &lines("X-Blah: multi\r\n")
        ));
        assert!(is_really_from_line(b"From ", &[]));
    }

    #[test]
    fn other_lines_are_not_separators() {
        assert!(!is_really_from_line(
            b">From \r\n",
            &lines("To: a\r\nTo: b\r\n")
        ));
        assert!(!is_really_from_line(
            b"From:x\r\n",
            &lines("To: a\r\nTo: b\r\n")
        ));
    }
}
