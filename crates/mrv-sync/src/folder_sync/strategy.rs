//! Which way to sync a folder this time. Thunderbird has one path with
//! CONDSTORE as an option (`nsImapProtocol::ProcessMailboxUpdate`); we add
//! QRESYNC in front of it (RFC 7162 §3.2) and keep plain IMAP behind it
//! (decision 0027).
use mrv_imap::{Capabilities, CapabilityFlags};
use mrv_store::FolderSyncState;

/// What the account and the folder allow (`imap.use_condstore` in the
/// account settings, `imap.condstore_broken` in the folder's properties).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FolderSyncSettings {
    /// Off disables both CONDSTORE and QRESYNC, as in the session setup.
    pub use_condstore: bool,
    /// The server rejected `CHANGEDSINCE` or answered `[NOMODSEQ]` for this
    /// folder: MODSEQ can't be trusted here.
    pub condstore_broken: bool,
}

impl Default for FolderSyncSettings {
    fn default() -> Self {
        Self {
            use_condstore: true,
            condstore_broken: false,
        }
    }
}

// ANCHOR: sync_strategy
/// How a folder is brought up to date.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SyncStrategy {
    /// Nothing stored yet: `UID SEARCH ALL`, then headers in batches (9.2).
    Initial,
    /// One `SELECT (QRESYNC …)` brings every change since our MODSEQ (9.3).
    Qresync,
    /// `CHANGEDSINCE` for flags, a UID search for expunges (9.4).
    Condstore,
    /// Flags re-read in chunks, expunges from a UID search (9.5).
    Plain,
}

/// Picks the strategy: no stored state means Initial; then the most the
/// server, the account and this folder allow, in the order QRESYNC,
/// CONDSTORE, plain. QRESYNC also needs a stored MODSEQ to resume from.
#[must_use]
pub fn choose_strategy(
    capabilities: &Capabilities,
    state: Option<&FolderSyncState>,
    settings: &FolderSyncSettings,
) -> SyncStrategy {
    let Some(state) = state.filter(|state| state.uid_validity.is_some()) else {
        return SyncStrategy::Initial;
    };
    let modseq_usable = settings.use_condstore && !settings.condstore_broken;
    if !modseq_usable {
        return SyncStrategy::Plain;
    }
    if capabilities.has(CapabilityFlags::QRESYNC) && state.highest_modseq.is_some() {
        return SyncStrategy::Qresync;
    }
    if capabilities.has(CapabilityFlags::CONDSTORE) {
        return SyncStrategy::Condstore;
    }
    SyncStrategy::Plain
}
// ANCHOR_END: sync_strategy

impl SyncStrategy {
    /// The name `mrv sync folder --stats` prints.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Initial => "initial",
            Self::Qresync => "qresync",
            Self::Condstore => "condstore",
            Self::Plain => "plain",
        }
    }
}

#[cfg(test)]
mod tests {
    use mrv_types::FolderId;

    use super::*;

    fn caps(names: &[&str]) -> Capabilities {
        Capabilities::from_names(names.iter().copied())
    }

    fn synced(modseq: Option<u64>) -> FolderSyncState {
        FolderSyncState {
            uid_validity: Some(1),
            uid_next: Some(10),
            highest_modseq: modseq,
            ..FolderSyncState::empty(FolderId(1))
        }
    }

    #[test]
    fn the_strategy_table() {
        let on = FolderSyncSettings::default();
        let off = FolderSyncSettings {
            use_condstore: false,
            ..on
        };
        let broken = FolderSyncSettings {
            condstore_broken: true,
            ..on
        };
        let full = caps(&["IMAP4rev1", "CONDSTORE", "QRESYNC"]);
        let condstore = caps(&["IMAP4rev1", "CONDSTORE"]);
        let plain = caps(&["IMAP4rev1"]);
        let with_modseq = synced(Some(500));
        let without_modseq = synced(None);
        let never = FolderSyncState::empty(FolderId(1));

        let table: &[(
            &Capabilities,
            Option<&FolderSyncState>,
            &FolderSyncSettings,
            SyncStrategy,
        )] = &[
            (&full, None, &on, SyncStrategy::Initial),
            (&full, Some(&never), &on, SyncStrategy::Initial),
            (&plain, None, &off, SyncStrategy::Initial),
            (&full, Some(&with_modseq), &on, SyncStrategy::Qresync),
            (&full, Some(&without_modseq), &on, SyncStrategy::Condstore),
            (&condstore, Some(&with_modseq), &on, SyncStrategy::Condstore),
            (&condstore, Some(&with_modseq), &broken, SyncStrategy::Plain),
            (&full, Some(&with_modseq), &broken, SyncStrategy::Plain),
            (&full, Some(&with_modseq), &off, SyncStrategy::Plain),
            (&plain, Some(&with_modseq), &on, SyncStrategy::Plain),
        ];
        for (index, (capabilities, state, settings, expected)) in table.iter().enumerate() {
            let chosen = choose_strategy(capabilities, *state, settings);
            assert_eq!(chosen, *expected, "row {index}");
        }
        assert_eq!(SyncStrategy::Qresync.name(), "qresync");
    }
}
