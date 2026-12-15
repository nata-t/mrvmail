use serde::Serialize;

// ANCHOR: corpus_spec
/// What to generate. [`CorpusSpec::standard`] is the corpus the performance
/// budgets are measured on (13-performance-budgets).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct CorpusSpec {
    pub messages: u32,
    /// Folders in all, the Inbox included.
    pub folders: u32,
    /// Messages in the Inbox; the rest spread over the other folders.
    pub inbox: u32,
    pub seed: u64,
}

impl CorpusSpec {
    /// 500,000 messages in 100 folders, 200,000 of them in the Inbox.
    #[must_use]
    pub fn standard(seed: u64) -> Self {
        Self {
            messages: 500_000,
            folders: 100,
            inbox: 200_000,
            seed,
        }
    }
}

/// Messages with an attachment, out of 100.
pub const ATTACHMENT_PERCENT: u32 = 20;
/// Messages with only an HTML body, out of 100.
pub const HTML_ONLY_PERCENT: u32 = 30;
/// Messages whose body isn't UTF-8, out of 100.
pub const NON_UTF8_PERCENT: u32 = 10;
/// The longest thread.
pub const MAX_THREAD_LEN: u32 = 40;
/// Dates spread over this many years before [`NEWEST`].
pub const YEARS: i64 = 10;
/// The newest possible date, 2026-12-01 UTC: fixed, so a corpus never
/// depends on the day it was made.
pub const NEWEST: i64 = 1_796_083_200;
// ANCHOR_END: corpus_spec
