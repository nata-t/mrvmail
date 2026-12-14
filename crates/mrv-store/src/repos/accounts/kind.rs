/// What kind of account a row is, stored as text in `accounts.kind`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AccountKind {
    /// "Local Folders": mail that lives only on this machine.
    Local,
    Imap,
    Pop3,
    Ews,
    Graph,
    Nntp,
    Feeds,
}

impl AccountKind {
    /// The text stored in `accounts.kind`.
    #[must_use]
    pub fn as_db_str(self) -> &'static str {
        match self {
            Self::Local => "local",
            Self::Imap => "imap",
            Self::Pop3 => "pop3",
            Self::Ews => "ews",
            Self::Graph => "graph",
            Self::Nntp => "nntp",
            Self::Feeds => "feeds",
        }
    }
}
