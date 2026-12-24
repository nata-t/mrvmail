//! Where a folder sits among its siblings (`compareFolders` in
//! `FolderUtils.sys.mjs`): special folders first in a fixed order, then the
//! rest by name under the ICU root collation with numeric ordering, as
//! Thunderbird's `folderNameCollator` (`Intl.Collator` with `numeric`).
use std::cmp::Ordering;
use std::collections::BTreeMap;

use icu_collator::options::CollatorOptions;
use icu_collator::preferences::CollationNumericOrdering;
use icu_collator::{Collator, CollatorBorrowed, CollatorPreferences};
use mrv_types::{FolderFlags, FolderId};

/// `SpecialFlagsOrder` in `FolderComparator.cpp`: the first matching flag
/// decides.
const SPECIAL_ORDER: [FolderFlags; 9] = [
    FolderFlags::INBOX,
    FolderFlags::DRAFTS,
    FolderFlags::TEMPLATES,
    FolderFlags::SENT_MAIL,
    FolderFlags::ARCHIVE,
    FolderFlags::JUNK,
    FolderFlags::TRASH,
    FolderFlags::VIRTUAL,
    FolderFlags::QUEUE,
];

/// What the sorter needs of a folder.
#[derive(Debug, Clone)]
pub(crate) struct SortableFolder {
    pub id: FolderId,
    pub parent_id: Option<FolderId>,
    pub name: String,
    pub flags: FolderFlags,
    pub sort_order: Option<i64>,
}

/// The rank of a special folder, or one past the last for a plain one.
#[must_use]
pub(crate) fn special_rank(flags: FolderFlags) -> usize {
    SPECIAL_ORDER
        .iter()
        .position(|special| flags.contains(*special))
        .unwrap_or(SPECIAL_ORDER.len())
}

/// Compares names like Thunderbird's folder collator.
pub(crate) struct FolderSorter {
    collator: CollatorBorrowed<'static>,
}

impl FolderSorter {
    /// The root collation with numeric ordering (`Folder 2` before
    /// `Folder 10`). Compiled ICU data can't be missing, so `None` means a
    /// broken build and the caller falls back to code-point order.
    #[must_use]
    pub(crate) fn new() -> Option<Self> {
        let mut prefs = CollatorPreferences::default();
        prefs.numeric_ordering = Some(CollationNumericOrdering::True);
        let collator = Collator::try_new(prefs, CollatorOptions::default()).ok()?;
        Some(Self { collator })
    }

    /// `compareFolders`: rank, then the collated name; equal names fall
    /// back to code points so the order is total.
    pub(crate) fn compare(&self, a: &SortableFolder, b: &SortableFolder) -> Ordering {
        special_rank(a.flags)
            .cmp(&special_rank(b.flags))
            .then_with(|| self.collator.compare(&a.name, &b.name))
            .then_with(|| a.name.cmp(&b.name))
            .then_with(|| a.id.cmp(&b.id))
    }

    // ANCHOR: sort_orders
    /// The `sort_order` each folder should have: its position among its
    /// siblings, from 0. Only folders whose order changes are returned.
    pub(crate) fn sort_orders(&self, folders: &[SortableFolder]) -> Vec<(FolderId, i64)> {
        let mut siblings: BTreeMap<Option<FolderId>, Vec<&SortableFolder>> = BTreeMap::new();
        for folder in folders {
            siblings.entry(folder.parent_id).or_default().push(folder);
        }
        let mut changes = Vec::new();
        for group in siblings.values_mut() {
            group.sort_by(|a, b| self.compare(a, b));
            for (position, folder) in group.iter().enumerate() {
                let order = i64::try_from(position).unwrap_or(i64::MAX);
                if folder.sort_order != Some(order) {
                    changes.push((folder.id, order));
                }
            }
        }
        changes
    }
    // ANCHOR_END: sort_orders
}

#[cfg(test)]
mod tests {
    use super::*;

    fn folder(id: i64, name: &str, flags: FolderFlags) -> SortableFolder {
        SortableFolder {
            id: FolderId(id),
            parent_id: None,
            name: name.into(),
            flags,
            sort_order: None,
        }
    }

    // test_sort.js (Panorama), testSpecialFolders and testNullOrdinals.
    #[test]
    fn special_folders_first_then_names_by_collation() {
        let sorter = FolderSorter::new().unwrap();
        let folders = [
            folder(1, "Zulu", FolderFlags::empty()),
            folder(2, "Trash", FolderFlags::TRASH),
            folder(3, "ëcho", FolderFlags::empty()),
            folder(4, "Inbox", FolderFlags::INBOX),
            folder(5, "golf", FolderFlags::empty()),
            folder(6, "Folder 10", FolderFlags::empty()),
            folder(7, "Folder 2", FolderFlags::empty()),
            folder(8, "Sent", FolderFlags::SENT_MAIL),
        ];
        let mut orders = sorter.sort_orders(&folders);
        orders.sort_by_key(|(_, order)| *order);
        let ids: Vec<i64> = orders.iter().map(|(id, _)| id.0).collect();
        assert_eq!(ids, [4, 8, 2, 3, 7, 6, 5, 1]);
    }

    #[test]
    fn siblings_are_numbered_per_parent_and_only_changes_are_reported() {
        let sorter = FolderSorter::new().unwrap();
        let mut child = folder(3, "a", FolderFlags::empty());
        child.parent_id = Some(FolderId(1));
        let mut settled = folder(1, "Inbox", FolderFlags::INBOX);
        settled.sort_order = Some(0);
        let folders = [settled, folder(2, "Work", FolderFlags::empty()), child];
        let mut orders = sorter.sort_orders(&folders);
        orders.sort();
        assert_eq!(orders, [(FolderId(2), 1), (FolderId(3), 0)]);
    }
}
