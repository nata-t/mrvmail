use mrv_types::{FolderId, MessageFlags, MessageId, ThreadId, ViewSpec};
use rusqlite::types::Value;

use crate::MailboxError;

/// What the change check needs to know about one message.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MessageMeta {
    pub id: MessageId,
    pub folders: Vec<FolderId>,
    pub tags: Vec<String>,
    pub flags: MessageFlags,
    /// Unix seconds.
    pub date: i64,
    pub thread: Option<ThreadId>,
}

// ANCHOR: view_filter
/// Which messages a view shows, as SQL over `messages m` and as a test on
/// one message, after Panorama's `LiveViewFilters`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ViewFilter {
    spec: ViewSpec,
}

impl ViewFilter {
    /// A filter for `spec`. As in Thunderbird, a view over no folders is an
    /// error, not an empty view.
    ///
    /// # Errors
    ///
    /// [`MailboxError::InvalidView`] for `Folders(vec![])`.
    pub fn from_spec(spec: &ViewSpec) -> Result<Self, MailboxError> {
        if matches!(spec, ViewSpec::Folders(folders) if folders.is_empty()) {
            return Err(MailboxError::InvalidView(
                "a view needs at least one folder".into(),
            ));
        }
        Ok(Self { spec: spec.clone() })
    }

    /// The `WHERE` clause and its parameters, numbered from `?1`.
    #[must_use]
    pub fn sql_clause(&self) -> (String, Vec<Value>) {
        match &self.spec {
            ViewSpec::Folder(folder) => (in_folders(1), vec![folder.0.into()]),
            ViewSpec::Folders(folders) => (in_folders(folders.len()), folders.iter().map(|f| f.0.into()).collect()),
            ViewSpec::Tag(key) => (
                "m.id IN (SELECT mt.message_id FROM message_tags mt JOIN tags t ON t.id = mt.tag_id WHERE t.key = ?1)".into(),
                vec![key.clone().into()],
            ),
            ViewSpec::Unread => ("m.flags & 1 = 0".into(), Vec::new()),
            ViewSpec::Flagged => ("m.flags & 4 = 4".into(), Vec::new()),
            ViewSpec::DateRange { start, end } => (
                "m.date >= ?1 AND m.date < ?2".into(),
                vec![seconds_from(*start).into(), seconds_from(*end).into()],
            ),
            ViewSpec::Thread(thread) => ("m.thread_id = ?1".into(), vec![thread.0.into()]),
        }
    }

    /// Whether `message` belongs in the view (`LiveView::Matches`).
    #[must_use]
    pub fn matches(&self, message: &MessageMeta) -> bool {
        match &self.spec {
            ViewSpec::Folder(folder) => message.folders.contains(folder),
            ViewSpec::Folders(folders) => message.folders.iter().any(|f| folders.contains(f)),
            ViewSpec::Tag(key) => message.tags.iter().any(|t| t == key),
            ViewSpec::Unread => !message.flags.contains(MessageFlags::READ),
            ViewSpec::Flagged => message.flags.contains(MessageFlags::MARKED),
            ViewSpec::DateRange { start, end } => {
                (seconds_from(*start)..seconds_from(*end)).contains(&message.date)
            }
            ViewSpec::Thread(thread) => message.thread == Some(*thread),
        }
    }
}
// ANCHOR_END: view_filter

/// A message lives in folders through `message_locations` (a Gmail label
/// is one more row), so folder views ask that table.
fn in_folders(count: usize) -> String {
    let marks: Vec<String> = (1..=count).map(|n| format!("?{n}")).collect();
    format!(
        "m.id IN (SELECT message_id FROM message_locations WHERE folder_id IN ({}))",
        marks.join(", ")
    )
}

/// `ViewSpec` dates are Unix milliseconds; stored dates are whole seconds.
/// Rounding up keeps `[start, end)` exact: a message at second `s` is in the
/// range when `s * 1000` is.
fn seconds_from(millis: i64) -> i64 {
    millis.div_euclid(1000) + i64::from(millis.rem_euclid(1000) != 0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn milliseconds_round_up_to_seconds() {
        assert_eq!(seconds_from(5_000), 5);
        assert_eq!(seconds_from(5_001), 6);
        assert_eq!(seconds_from(-1), 0);
        assert_eq!(seconds_from(-1_000), -1);
    }
}
