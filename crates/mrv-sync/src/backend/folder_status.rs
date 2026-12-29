//! The message counts of one folder, as the server reports them.

/// What `STATUS` tells about one folder (RFC 3501 §6.3.10).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct FolderStatus {
    pub messages: u32,
    pub unseen: u32,
    /// `None` when the server left it out (`OmitUidNext`, 8.7.3).
    pub uid_next: Option<u32>,
    pub uid_validity: Option<u32>,
    /// With CONDSTORE (RFC 7162 §3.1.2): moves on with every change,
    /// flags included (10.2.3).
    pub highest_modseq: Option<u64>,
}
