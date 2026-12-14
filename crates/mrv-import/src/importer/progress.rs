/// How far an import has got. Sizes are in bytes of source files, which is
/// known up front, unlike the number of messages in an mbox.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ImportProgress {
    pub bytes_done: u64,
    pub bytes_total: u64,
    pub messages: u64,
}

/// Receives progress after each committed batch.
pub trait ProgressSink: Send + Sync {
    fn progress(&self, progress: ImportProgress);
}

/// Ignores progress.
#[derive(Debug, Clone, Copy, Default)]
pub struct NoProgress;

impl ProgressSink for NoProgress {
    fn progress(&self, _progress: ImportProgress) {}
}

/// What an import did.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ImportReport {
    /// New messages stored.
    pub imported: u64,
    /// Messages already in their folder (a re-import).
    pub skipped: u64,
    /// Folders found in the source.
    pub folders: usize,
    /// The import stopped early because it was cancelled. Batches committed
    /// before that are kept.
    pub cancelled: bool,
}
