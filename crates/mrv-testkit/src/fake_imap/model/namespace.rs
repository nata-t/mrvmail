/// Which of the three NAMESPACE groups (RFC 2342 §5) a namespace is in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NamespaceKind {
    Personal,
    OtherUsers,
    Shared,
}

/// One namespace the fake server reports, such as `("#shared/" "/")`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FakeNamespace {
    pub prefix: String,
    pub delimiter: char,
    pub kind: NamespaceKind,
}

impl FakeNamespace {
    #[must_use]
    pub fn new(prefix: &str, delimiter: char, kind: NamespaceKind) -> Self {
        Self {
            prefix: prefix.to_owned(),
            delimiter,
            kind,
        }
    }
}
