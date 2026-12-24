//! The parts of a raw message a `BODY[…]` section names (RFC 3501 §6.4.5),
//! for single-part messages; multipart sections come from `structure.rs`.

/// Where the header ends: just after the blank line, or the whole message.
fn header_end(raw: &[u8]) -> usize {
    raw.windows(4)
        .position(|w| w == b"\r\n\r\n")
        .map_or(raw.len(), |at| at + 4)
}

/// `HEADER`: the header with its closing blank line.
pub(crate) fn header(raw: &[u8]) -> &[u8] {
    &raw[..header_end(raw)]
}

/// `TEXT`: everything after the header.
pub(crate) fn text(raw: &[u8]) -> &[u8] {
    &raw[header_end(raw)..]
}

/// `HEADER.FIELDS (…)` or, with `keep = false`, `HEADER.FIELDS.NOT (…)`:
/// the matching fields, folded lines and all, then a blank line.
pub(crate) fn header_fields(raw: &[u8], names: &[String], keep: bool) -> Vec<u8> {
    let mut out = Vec::new();
    for field in fields(header(raw)) {
        let name = field.split(|&b| b == b':').next().unwrap_or_default();
        let listed = names
            .iter()
            .any(|n| n.as_bytes().eq_ignore_ascii_case(name.trim_ascii()));
        if listed == keep {
            out.extend_from_slice(field);
        }
    }
    out.extend_from_slice(b"\r\n");
    out
}

/// Each field of a header, with its continuation lines and CRLFs.
fn fields(header: &[u8]) -> Vec<&[u8]> {
    let mut fields = Vec::new();
    let mut start = 0;
    let mut at = 0;
    while let Some(offset) = header[at..].windows(2).position(|w| w == b"\r\n") {
        let next = at + offset + 2;
        let continues = header.get(next).is_some_and(|b| *b == b' ' || *b == b'\t');
        if !continues {
            if next - start > 2 {
                fields.push(&header[start..next]);
            }
            start = next;
        }
        at = next;
    }
    fields
}

/// `<start.count>`: the slice of `data` a partial fetch asks for.
pub(crate) fn partial(data: &[u8], range: Option<(u32, std::num::NonZeroU32)>) -> &[u8] {
    let Some((start, count)) = range else {
        return data;
    };
    let start = usize::try_from(start).unwrap_or(usize::MAX).min(data.len());
    let count = usize::try_from(count.get()).unwrap_or(usize::MAX);
    &data[start..start.saturating_add(count).min(data.len())]
}
