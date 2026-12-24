//! CHILDREN (RFC 3348; `IMAP_RFC3348_extension`): LIST says whether a
//! mailbox has inferiors. The attributes are added in `handler/list.rs`.
use super::announce_only;

announce_only!(
    /// Announces `CHILDREN`; every LIST then carries `\HasChildren` or
    /// `\HasNoChildren`.
    Children,
    "CHILDREN"
);
