use serde::{Deserialize, Serialize};

use crate::{FolderId, ThreadId};

// ANCHOR: view_spec
/// Which messages a view shows: one variant per `LiveView::InitWith*` in
/// Thunderbird's Panorama (`TB/mailnews/db/panorama/src/LiveView.cpp`).
/// Phase 4 implements it; Phase 3's demo source fakes it.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize, specta::Type)]
#[serde(tag = "kind", content = "value")]
pub enum ViewSpec {
    /// One folder (`initWithFolder`).
    Folder(FolderId),
    /// Several folders at once, such as a unified inbox (`initWithFolders`).
    Folders(Vec<FolderId>),
    /// Messages with one tag, by tag key (`initWithTag`).
    Tag(String),
    /// Every unread message (`initWithUnreadMessages`).
    Unread,
    /// Every starred message (`initWithFlaggedMessages`).
    Flagged,
    /// Messages dated in `[start, end)`, Unix milliseconds (`initWithDateRange`).
    DateRange { start: i64, end: i64 },
    /// One conversation, always oldest first (`initWithConversation`).
    Thread(ThreadId),
}
// ANCHOR_END: view_spec

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn view_specs_serialize_as_kind_and_value() {
        insta::assert_json_snapshot!(vec![
            ViewSpec::Folder(FolderId(3)),
            ViewSpec::Folders(vec![FolderId(3), FolderId(9)]),
            ViewSpec::Tag("$label1".into()),
            ViewSpec::Unread,
            ViewSpec::Flagged,
            ViewSpec::DateRange {
                start: 0,
                end: 86_400_000
            },
            ViewSpec::Thread(ThreadId(5)),
        ]);
    }

    #[test]
    fn view_specs_round_trip() {
        let spec = ViewSpec::DateRange { start: 1, end: 2 };
        let json = serde_json::to_string(&spec).unwrap();
        assert_eq!(serde_json::from_str::<ViewSpec>(&json).unwrap(), spec);
    }
}
