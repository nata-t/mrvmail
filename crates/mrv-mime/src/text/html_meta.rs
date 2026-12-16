use encoding_rs::{Encoding, UTF_8};

use super::charset::lookup;

/// How far into the document to look, as the HTML prescan does.
const PRESCAN_BYTES: usize = 1024;

/// The charset a `<meta charset=…>` or `<meta http-equiv content="…;
/// charset=…">` in the first 1024 bytes names. UTF-16 labels mean UTF-8,
/// as in the HTML standard: the bytes we got are not UTF-16.
#[must_use]
pub fn meta_charset(html: &[u8]) -> Option<&'static Encoding> {
    let head = html.get(..PRESCAN_BYTES).unwrap_or(html);
    let lower = head.to_ascii_lowercase();
    let mut from = 0;
    while let Some(at) = find(&lower, b"<meta", from) {
        let end = find(&lower, b">", at).unwrap_or(lower.len());
        let tag = lower.get(at..end)?;
        if let Some(encoding) = charset_in(tag) {
            return Some(if encoding.name().starts_with("UTF-16") {
                UTF_8
            } else {
                encoding
            });
        }
        from = end;
    }
    None
}

/// The value after `charset=` in one tag, quoted or not.
fn charset_in(tag: &[u8]) -> Option<&'static Encoding> {
    let at = find(tag, b"charset=", 0)? + b"charset=".len();
    let value = tag.get(at..)?;
    let value = value
        .strip_prefix(b"\"")
        .or_else(|| value.strip_prefix(b"'"))
        .unwrap_or(value);
    let len = value
        .iter()
        .position(|b| matches!(b, b'"' | b'\'' | b';' | b' ' | b'/' | b'>'))
        .unwrap_or(value.len());
    lookup(std::str::from_utf8(value.get(..len)?).ok()?)
}

fn find(haystack: &[u8], needle: &[u8], from: usize) -> Option<usize> {
    haystack
        .get(from..)?
        .windows(needle.len())
        .position(|w| w == needle)
        .map(|i| i + from)
}

#[cfg(test)]
mod tests {
    use super::meta_charset;

    #[test]
    fn reads_both_meta_forms() {
        let name = |html: &str| meta_charset(html.as_bytes()).map(encoding_rs::Encoding::name);
        assert_eq!(name("<META CHARSET=KOI8-R>"), Some("KOI8-R"));
        assert_eq!(
            name(r#"<meta http-equiv="content-type" content="text/html; charset=windows-1252">"#),
            Some("windows-1252")
        );
        assert_eq!(name("<meta charset='utf-16le'>"), Some("UTF-8"));
        assert_eq!(name("<meta name=x><p>charset=koi8-r</p>"), None);
        assert_eq!(name("<p>no meta</p>"), None);
    }
}
