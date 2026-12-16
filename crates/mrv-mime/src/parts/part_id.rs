use std::fmt;

// ANCHOR: part_id
/// A MIME part number in jsmime's scheme (`TB/mailnews/mime/jsmime/
/// jsmime.mjs`, "Part numbering"): the outermost message is `""`, the
/// sections of a multipart are numbered from 1 and joined with `.`, and the
/// body of a `message/rfc822` part is the part's number followed by `$`.
/// So `1$.2` is the second section of the message attached as part 1.
#[derive(Debug, Clone, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct PartId(String);

impl PartId {
    /// The outermost message, `""`.
    #[must_use]
    pub fn root() -> Self {
        Self::default()
    }

    /// Section `n` (1-based) of this multipart: `1` under the root,
    /// `1.2` under `1`, `1$.1` under `1$`.
    #[must_use]
    pub fn child(&self, n: usize) -> Self {
        if self.0.is_empty() {
            Self(n.to_string())
        } else {
            Self(format!("{}.{n}", self.0))
        }
    }

    /// The body of the `message/rfc822` part this id names: `1` becomes `1$`.
    #[must_use]
    pub fn rfc822_body(&self) -> Self {
        Self(format!("{}$", self.0))
    }
    // ANCHOR_END: part_id

    /// Reads a part number written as [`PartId::as_str`] gives it: digits,
    /// with `.` between sections and `$` after a section (or alone, for the
    /// body of an outermost `message/rfc822`). `None` otherwise.
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        let mut previous = None;
        for c in text.chars() {
            let ok = match c {
                '0'..='9' => previous != Some('$'),
                '.' => matches!(previous, Some('0'..='9' | '$')),
                '$' => matches!(previous, None | Some('0'..='9' | '$')),
                _ => false,
            };
            if !ok {
                return None;
            }
            previous = Some(c);
        }
        (previous != Some('.')).then(|| Self(text.to_owned()))
    }

    /// The number as written, `""` for the outermost message.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for PartId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

#[cfg(test)]
mod tests {
    use super::PartId;

    #[test]
    fn numbers_follow_jsmime() {
        let root = PartId::root();
        assert_eq!(root.as_str(), "");
        assert_eq!(root.child(4).as_str(), "4");
        assert_eq!(root.child(1).child(2).as_str(), "1.2");
        assert_eq!(root.child(12).rfc822_body().child(3).as_str(), "12$.3");
        assert_eq!(root.child(3).rfc822_body().rfc822_body().as_str(), "3$$");
    }

    #[test]
    fn parse_accepts_only_part_numbers() {
        for ok in ["", "1", "1.2", "1$", "12$.3$.4$", "3$$", "$", "$$.1"] {
            assert_eq!(PartId::parse(ok).map(|p| p.to_string()), Some(ok.into()));
        }
        for bad in [
            ".", "1.", ".1", "$1", "1$2", "1..2", "1.$", "a", "1/2", "../x",
        ] {
            assert_eq!(PartId::parse(bad), None, "{bad}");
        }
    }
}
