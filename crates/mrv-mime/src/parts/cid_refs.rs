use std::collections::HashSet;

/// The Content-IDs an HTML body points at with `cid:` URLs (RFC 2392).
/// Parts named here are shown inside the body, so the attachment list
/// marks them inline.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CidRefs(HashSet<String>);

impl CidRefs {
    /// Every `cid:` reference in `html`, percent-decoded. It scans the text
    /// rather than parsing it: a stray match only hides a part the body may
    /// show anyway.
    #[must_use]
    pub fn from_html(html: &str) -> Self {
        let lower = html.to_ascii_lowercase();
        let mut found = HashSet::new();
        let mut rest = 0;
        while let Some(at) = lower.get(rest..).and_then(|tail| tail.find("cid:")) {
            let start = rest + at + 4;
            let len = html
                .get(start..)
                .and_then(|tail| tail.find(|c: char| is_url_end(c)))
                .unwrap_or_else(|| html.len() - start);
            if let Some(raw) = html.get(start..start + len).filter(|r| !r.is_empty()) {
                found.insert(percent_decode(raw));
            }
            rest = start + len;
        }
        Self(found)
    }

    /// Whether the body refers to the part with this Content-ID.
    #[must_use]
    pub fn contains(&self, content_id: &str) -> bool {
        self.0.contains(content_id)
    }
}

fn is_url_end(c: char) -> bool {
    c.is_whitespace() || matches!(c, '"' | '\'' | '<' | '>' | ')')
}

/// `%40` becomes `@`. Bad escapes stay as written.
pub(crate) fn percent_decode(raw: &str) -> String {
    let bytes = raw.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        let hex = bytes
            .get(i + 1..i + 3)
            .and_then(|h| std::str::from_utf8(h).ok());
        match (bytes[i], hex.and_then(|h| u8::from_str_radix(h, 16).ok())) {
            (b'%', Some(byte)) => {
                out.push(byte);
                i += 3;
            }
            (byte, _) => {
                out.push(byte);
                i += 1;
            }
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

#[cfg(test)]
mod tests {
    use super::CidRefs;

    #[test]
    fn finds_quoted_unquoted_and_css_references() {
        let html = r#"<img src="cid:a@x"><img src=CID:b@x><div style="background:url(cid:c%40x)">"#;
        let refs = CidRefs::from_html(html);
        for id in ["a@x", "b@x", "c@x"] {
            assert!(refs.contains(id), "{id}");
        }
        assert!(!refs.contains("d@x"));
        assert_eq!(
            CidRefs::from_html("no references, cid:"),
            CidRefs::default()
        );
    }
}
