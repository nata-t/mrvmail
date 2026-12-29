//! Fetching a body when it is needed: whole when it fits the account's
//! limit, else its first bytes plus the attachment list from
//! `BODYSTRUCTURE`, written through the blob store and announced with
//! `message_body_ready`.
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use mrv_mailbox::body_summary;
use mrv_store::{
    BodyState, BodySummaryRow, BodyTarget, SettingScope, Store, body_target, get_setting,
    save_body_summary, set_message_body,
};
use mrv_types::{AccountId, BodyPart, MessageId, UidSet};

use super::in_flight::InFlight;
use super::part_cache::PartCache;
use super::partial::attachments_from_structure;
use crate::{BackendSource, MailBackend, SyncError, SyncEvents};

/// The account setting: messages up to this many KiB are stored whole.
pub const FULL_FETCH_MAX_KB: &str = "sync.full_fetch_max_kb";
pub const FULL_FETCH_MAX_KB_DEFAULT: u64 = 2_048;

/// Who is asking: a reader waiting for the body, or the prefetch job.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BodyPriority {
    /// A person is looking at the message; the prefetch job steps aside.
    Interactive,
    Background,
}

/// Bodies on demand, for every account.
pub struct BodyService {
    store: Arc<Store>,
    backends: Arc<dyn BackendSource>,
    events: Arc<dyn SyncEvents>,
    parts: PartCache,
    interactive: AtomicUsize,
}

/// A body as it is written: how much of it, and what the list shows.
struct StoredBody {
    state: BodyState,
    summary: BodySummaryRow,
}

impl BodyService {
    #[must_use]
    pub fn new(
        store: Arc<Store>,
        backends: Arc<dyn BackendSource>,
        events: Arc<dyn SyncEvents>,
        parts: PartCache,
    ) -> Self {
        Self {
            store,
            backends,
            events,
            parts,
            interactive: AtomicUsize::new(0),
        }
    }

    // ANCHOR: fetch_part
    /// One part of a message whose body is stored only in part (9.7.4):
    /// from the part cache when it was fetched before, else from the
    /// server, cached for the next open or save.
    ///
    /// # Errors
    ///
    /// As [`BodyService::ensure_body`]; [`SyncError::Store`] wraps a cache
    /// write that fails.
    pub async fn fetch_part(&self, id: MessageId, part: &str) -> Result<Vec<u8>, SyncError> {
        if let Some(bytes) = self.parts.cached(id, part) {
            return Ok(bytes);
        }
        let target = self
            .store
            .readers()
            .read(move |conn| body_target(conn, id))
            .await?
            .ok_or(SyncError::UnknownMessage(id))?;
        let backend = self
            .backends
            .backend(target.account)
            .ok_or(SyncError::NoBackend(target.account))?;
        let location = first_location(&target)?;
        let _guard = InFlight::new(&self.interactive);
        let decoded = backend
            .fetch_part(&location.remote_path, location.uid, part)
            .await?;
        if let Err(error) = self.parts.store(id, part, &decoded.bytes) {
            tracing::warn!(message = id.0, part, %error, "couldn't cache the fetched part");
        }
        Ok(decoded.bytes)
    }
    // ANCHOR_END: fetch_part

    /// How many readers are waiting for a body right now; the prefetch job
    /// pauses while this is above zero (`nsAutoSyncManager::Pause`).
    #[must_use]
    pub fn interactive_in_flight(&self) -> usize {
        self.interactive.load(Ordering::SeqCst)
    }

    // ANCHOR: ensure_body
    /// Makes sure the message's body is stored and says how much of it is:
    /// at once when `blob_hash` is set; otherwise by fetching from one of
    /// its folders, whole when `size ≤ sync.full_fetch_max_kb`, else the
    /// first bytes with `body_state = Partial`. Emits `message_body_ready`.
    ///
    /// # Errors
    ///
    /// [`SyncError::UnknownMessage`] for no such row, [`SyncError::NoBackend`]
    /// when the account isn't connected, server and store errors as they
    /// happen (nothing is written then).
    pub async fn ensure_body(
        &self,
        id: MessageId,
        priority: BodyPriority,
    ) -> Result<BodyState, SyncError> {
        let target = self
            .store
            .readers()
            .read(move |conn| body_target(conn, id))
            .await?
            .ok_or(SyncError::UnknownMessage(id))?;
        if target.blob_hash.is_some() {
            return Ok(target.body_state);
        }
        let backend = self
            .backends
            .backend(target.account)
            .ok_or(SyncError::NoBackend(target.account))?;
        let _guard =
            (priority == BodyPriority::Interactive).then(|| InFlight::new(&self.interactive));
        let limit = self.full_fetch_limit(target.account).await?;
        let state = if target.size <= limit {
            self.fetch_whole(backend.as_ref(), &target).await?
        } else {
            self.fetch_partial(backend.as_ref(), &target, limit).await?
        };
        self.events.message_body_ready(id);
        Ok(state)
    }
    // ANCHOR_END: ensure_body

    async fn full_fetch_limit(&self, account: AccountId) -> Result<u64, SyncError> {
        let kib = self
            .store
            .readers()
            .read(move |conn| get_setting(conn, &SettingScope::Account(account), FULL_FETCH_MAX_KB))
            .await?
            .and_then(|text| text.trim().parse::<u64>().ok())
            .unwrap_or(FULL_FETCH_MAX_KB_DEFAULT);
        Ok(kib.saturating_mul(1_024))
    }

    async fn fetch_whole(
        &self,
        backend: &dyn MailBackend,
        target: &BodyTarget,
    ) -> Result<BodyState, SyncError> {
        let location = first_location(target)?;
        let raw = backend
            .fetch_message(&location.remote_path, location.uid, None)
            .await?;
        let stored = StoredBody {
            state: BodyState::Full,
            summary: body_summary(&raw),
        };
        self.store_body(target.message, &raw, stored).await
    }

    /// The first `limit` bytes, and the attachment list from the structure
    /// (`fetch_headers` of the one UID carries `BODYSTRUCTURE`).
    async fn fetch_partial(
        &self,
        backend: &dyn MailBackend,
        target: &BodyTarget,
        limit: u64,
    ) -> Result<BodyState, SyncError> {
        let location = first_location(target)?;
        let structure = body_structure(backend, &location.remote_path, location.uid).await?;
        let raw = backend
            .fetch_message(&location.remote_path, location.uid, Some(limit))
            .await?;
        let attachments = structure
            .as_ref()
            .map_or_else(Vec::new, attachments_from_structure);
        let stored = StoredBody {
            state: BodyState::Partial,
            summary: BodySummaryRow {
                snippet: body_summary(&raw).snippet,
                has_attachments: attachments.iter().any(|a| !a.is_inline),
                attachments,
            },
        };
        self.store_body(target.message, &raw, stored).await
    }

    async fn store_body(
        &self,
        id: MessageId,
        raw: &[u8],
        stored: StoredBody,
    ) -> Result<BodyState, SyncError> {
        let hash = self.store.blobs().put(raw)?.to_string();
        let state = stored.state;
        self.store
            .writer()
            .write(move |tx| {
                save_body_summary(tx, id, &stored.summary)?;
                set_message_body(tx, id, state, &hash)
            })
            .await?;
        Ok(state)
    }
}

fn first_location(target: &BodyTarget) -> Result<&mrv_store::BodyLocation, SyncError> {
    target
        .locations
        .first()
        .ok_or(SyncError::NoBackend(target.account))
}

async fn body_structure(
    backend: &dyn MailBackend,
    path: &str,
    uid: u32,
) -> Result<Option<BodyPart>, SyncError> {
    use futures_util::StreamExt;
    let mut stream = backend.fetch_headers(path, &UidSet::single(uid)).await?;
    while let Some(header) = stream.next().await {
        let header = header?;
        if header.uid == uid {
            return Ok(header.body_structure);
        }
    }
    Ok(None)
}
