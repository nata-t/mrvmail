//! Roles the server didn't mark: by name, then the account's own choices,
//! then a Trash created if none is left (`DiscoverMailboxSpec`,
//! `MailboxDiscoveryFinished`, decision 0090).
use mrv_types::{FolderFlags, RemoteFolder};

use super::NamespaceList;

/// Names tried for a role, in order (`nsMsgDBFolder.cpp` defaults and the
/// display aliases of `GetLocalizedNameInternal`).
const ROLE_NAMES: &[(FolderFlags, &[&str])] = &[
    (FolderFlags::DRAFTS, &["Drafts"]),
    (
        FolderFlags::SENT_MAIL,
        &["Sent", "Sent Items", "Sent Messages"],
    ),
    (
        FolderFlags::TRASH,
        &["Trash", "Deleted Items", "Deleted Messages"],
    ),
    (FolderFlags::JUNK, &["Junk", "Spam", "Junk E-mail"]),
    (FolderFlags::ARCHIVE, &["Archive", "Archives"]),
    (FolderFlags::TEMPLATES, &["Templates"]),
];

/// Folders the identity's copies settings chose (Phase 6.7), by role. They
/// win over the server and over names.
#[derive(Debug, Clone, Default)]
pub struct RoleChoices {
    pub chosen: Vec<(FolderFlags, String)>,
}

// ANCHOR: assign_special_roles
/// Fills in the roles no attribute gave: a top-level folder of the
/// personal namespace with a known name, compared without case. Trash goes
/// to one folder only, as `SetBoxFlags` does; chosen folders win.
pub fn assign_special_roles(
    folders: &mut [RemoteFolder],
    namespaces: &NamespaceList,
    choices: &RoleChoices,
) {
    keep_first(folders, FolderFlags::TRASH);
    let prefix = namespaces
        .default_personal()
        .map_or("", |n| n.raw_prefix.as_str());
    for (role, names) in ROLE_NAMES {
        if folders.iter().any(|f| f.flags.contains(*role)) {
            continue;
        }
        let found = names
            .iter()
            .find_map(|name| top_level(folders, prefix, name));
        if let Some(index) = found {
            folders[index].flags |= *role;
        }
    }
    for (role, path) in &choices.chosen {
        let Some(index) = folders.iter().position(|f| f.remote_path == *path) else {
            continue;
        };
        for folder in folders.iter_mut() {
            folder.flags.remove(*role);
        }
        folders[index].flags |= *role;
    }
}
// ANCHOR_END: assign_special_roles

/// The selectable folder `<prefix><name>`, if any.
fn top_level(folders: &[RemoteFolder], prefix: &str, name: &str) -> Option<usize> {
    let path = format!("{prefix}{name}");
    folders.iter().position(|f| {
        f.remote_path.eq_ignore_ascii_case(&path) && !f.flags.contains(FolderFlags::IMAP_NOSELECT)
    })
}

/// Only the first folder keeps `role`.
fn keep_first(folders: &mut [RemoteFolder], role: FolderFlags) {
    let mut seen = false;
    for folder in folders.iter_mut().filter(|f| f.flags.contains(role)) {
        if seen {
            folder.flags.remove(role);
        }
        seen = true;
    }
}

/// Where a new Trash goes: `Trash` inside the personal namespace.
#[must_use]
pub fn trash_path(namespaces: &NamespaceList) -> (String, Option<String>, Option<char>) {
    let personal = namespaces.default_personal();
    let prefix = personal.map_or("", |n| n.raw_prefix.as_str());
    let delimiter = personal.and_then(|n| n.delimiter);
    let parent = delimiter
        .and_then(|d| prefix.strip_suffix(d))
        .filter(|p| !p.is_empty())
        .map(str::to_owned);
    (format!("{prefix}Trash"), parent, delimiter)
}

#[cfg(test)]
#[path = "special_names_tests.rs"]
mod tests;
