//! `folders_to_probe` over one account's folders, Inbox first.
use mrv_types::{AccountId, FolderId};

use super::*;

fn folders() -> Vec<SyncFolder> {
    ["INBOX", "Drafts", "Sent", "Work", "Junk", "Trash"]
        .iter()
        .zip(1..)
        .map(|(path, id)| SyncFolder {
            id: FolderId(id),
            account: AccountId(1),
            path: (*path).to_owned(),
        })
        .collect()
}

fn ids(list: &[i64]) -> Vec<FolderId> {
    list.iter().copied().map(FolderId).collect()
}

#[test]
fn poll_targets_table() {
    let inbox = Some(FolderId(1));
    let work = Some(FolderId(4));
    let cases = [
        // tick, idle folder, visible folder, probed
        (PollTick::All, None, None, ids(&[1, 2, 3, 4, 5, 6])),
        (PollTick::All, inbox, None, ids(&[2, 3, 4, 5, 6])),
        (PollTick::All, inbox, work, ids(&[2, 3, 4, 5, 6])),
        (PollTick::Visible, inbox, work, ids(&[4])),
        (PollTick::Visible, inbox, inbox, ids(&[])),
        (PollTick::Visible, inbox, None, ids(&[])),
        (PollTick::Visible, None, Some(FolderId(99)), ids(&[])),
    ];
    for (tick, idle_folder, visible_folder, want) in cases {
        let input = PollTargetInput {
            tick,
            idle_folder,
            visible_folder,
        };
        assert_eq!(folders_to_probe(&folders(), input), want, "{input:?}");
    }
}
