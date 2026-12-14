/// One header field: the name as written and the value's raw bytes, with
/// folding removed (`CRLF` + space becomes the space alone).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RawField<'a> {
    pub name: &'a [u8],
    pub value: Vec<u8>,
}

// ANCHOR: split_fields
/// Splits the header block at the start of `raw` into fields. It stops at the
/// first empty line (the body) or the end of the input. A line without a
/// colon that isn't a continuation is skipped, as Thunderbird's
/// `HeaderReader` does with damaged headers.
#[must_use]
pub fn split_fields(raw: &[u8]) -> Vec<RawField<'_>> {
    let mut fields: Vec<RawField<'_>> = Vec::new();
    for line in lines(raw) {
        if line.is_empty() {
            break;
        }
        if matches!(line[0], b' ' | b'\t') {
            if let Some(last) = fields.last_mut() {
                last.value.extend_from_slice(line);
            }
            continue;
        }
        if let Some(colon) = line.iter().position(|&b| b == b':') {
            let value = line[colon + 1..].trim_ascii_start();
            fields.push(RawField {
                name: line[..colon].trim_ascii_end(),
                value: value.to_vec(),
            });
        }
    }
    for field in &mut fields {
        let end = field.value.trim_ascii_end().len();
        field.value.truncate(end);
    }
    fields
}
// ANCHOR_END: split_fields

/// Lines without their `LF` or `CRLF`.
fn lines(raw: &[u8]) -> impl Iterator<Item = &[u8]> {
    raw.split(|&b| b == b'\n')
        .map(|line| line.strip_suffix(b"\r").unwrap_or(line))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn names_and_values(raw: &[u8]) -> Vec<(String, String)> {
        split_fields(raw)
            .into_iter()
            .map(|f| {
                let name = String::from_utf8_lossy(f.name).into_owned();
                (name, String::from_utf8_lossy(&f.value).into_owned())
            })
            .collect()
    }

    #[test]
    fn splits_and_stops_at_the_body() {
        let raw = b"From: a@b\r\nSubject: Hi\r\n\r\nX: not a header\r\n";
        let fields = names_and_values(raw);
        assert_eq!(
            fields,
            [
                ("From".into(), "a@b".into()),
                ("Subject".into(), "Hi".into())
            ]
        );
    }

    #[test]
    fn unfolds_continuation_lines() {
        let raw = b"Subject: one\r\n two\r\n\tthree\nTo: x\n";
        let fields = names_and_values(raw);
        assert_eq!(fields[0].1, "one two\tthree");
        assert_eq!(fields[1], ("To".into(), "x".into()));
    }

    #[test]
    fn keeps_empty_values_and_skips_damaged_lines() {
        let raw = b"Subject:\r\ngarbage line\r\nTo :  x  \r\n";
        let fields = names_and_values(raw);
        assert_eq!(
            fields,
            [("Subject".into(), String::new()), ("To".into(), "x".into())]
        );
    }
}
