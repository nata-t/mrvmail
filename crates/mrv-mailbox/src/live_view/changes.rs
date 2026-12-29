use std::collections::HashMap;
use std::rc::Rc;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use mrv_store::StoreError;
use mrv_types::{FolderId, MessageFlags, MessageId, ThreadId, ViewHandle};
use rusqlite::Connection;
use rusqlite::types::Value;

use super::{LiveViews, MessageMeta};
use crate::{MailboxError, MailboxEvents};

/// New mail within this long is handled as one change.
pub const COALESCE: Duration = Duration::from_millis(100);

#[derive(Default)]
struct Pending {
    ids: Vec<MessageId>,
    scheduled: bool,
}

// ANCHOR: view_changes
/// Turns `MessagesIngested` into rebuilt views. Messages arriving within
/// [`COALESCE`] are handled together, so a 100,000-message import rebuilds
/// each affected view a few times, not once per chunk, and the UI gets one
/// `views_changed` per round.
pub struct ViewChanges {
    views: Arc<LiveViews>,
    sink: Arc<dyn MailboxEvents>,
    pending: Mutex<Pending>,
}

impl ViewChanges {
    #[must_use]
    pub fn new(views: Arc<LiveViews>, sink: Arc<dyn MailboxEvents>) -> Self {
        Self {
            views,
            sink,
            pending: Mutex::new(Pending::default()),
        }
    }

    /// Notes new messages and, if no round is waiting, starts one.
    pub fn ingested(self: &Arc<Self>, ids: &[MessageId]) {
        let mut pending = self.pending.lock().unwrap_or_else(PoisonError::into_inner);
        pending.ids.extend_from_slice(ids);
        if pending.scheduled {
            return;
        }
        let Ok(runtime) = tokio::runtime::Handle::try_current() else {
            return;
        };
        pending.scheduled = true;
        runtime.spawn(Arc::clone(self).round());
    }

    /// Messages are gone, and with them the metadata that says which views
    /// they were in: every open view is rebuilt.
    pub fn removed(self: &Arc<Self>) {
        let Ok(runtime) = tokio::runtime::Handle::try_current() else {
            return;
        };
        let changes = Arc::clone(self);
        runtime.spawn(async move {
            match changes.views.rebuild_where(|_| true).await {
                Ok(handles) if !handles.is_empty() => changes.sink.views_changed(&handles),
                Ok(_) => {}
                Err(error) => tracing::warn!(%error, "could not refresh open views after removals"),
            }
        });
    }

    async fn round(self: Arc<Self>) {
        tokio::time::sleep(COALESCE).await;
        let ids = {
            let mut pending = self.pending.lock().unwrap_or_else(PoisonError::into_inner);
            pending.scheduled = false;
            std::mem::take(&mut pending.ids)
        };
        match self.refresh(ids).await {
            Ok(handles) if !handles.is_empty() => self.sink.views_changed(&handles),
            Ok(_) => {}
            Err(error) => tracing::warn!(%error, "could not refresh open views after new mail"),
        }
    }

    /// Rebuilds every open view whose filter matches one of `ids`.
    ///
    /// # Errors
    ///
    /// A store error if the messages or views can't be read.
    pub async fn refresh(&self, ids: Vec<MessageId>) -> Result<Vec<ViewHandle>, MailboxError> {
        if ids.is_empty() {
            return Ok(Vec::new());
        }
        let metas = self
            .views
            .readers()
            .read(move |conn| load_metas(conn, &ids))
            .await?;
        self.views
            .rebuild_where(|view| metas.iter().any(|m| view.filter().matches(m)))
            .await
    }
}
// ANCHOR_END: view_changes

/// Folders, tags, flags, date and thread of each message.
fn load_metas(conn: &Connection, ids: &[MessageId]) -> Result<Vec<MessageMeta>, StoreError> {
    let array = Rc::new(ids.iter().map(|id| Value::from(id.0)).collect::<Vec<_>>());
    let mut metas: HashMap<i64, MessageMeta> = HashMap::new();
    let mut stmt =
        conn.prepare("SELECT id, flags, date, thread_id FROM messages WHERE id IN rarray(?1)")?;
    for row in stmt.query_map([Rc::clone(&array)], |r| {
        Ok(MessageMeta {
            id: MessageId(r.get(0)?),
            flags: MessageFlags::from_bits_truncate(r.get(1)?),
            date: r.get(2)?,
            thread: r.get::<_, Option<i64>>(3)?.map(ThreadId),
            folders: Vec::new(),
            tags: Vec::new(),
        })
    })? {
        let meta = row?;
        metas.insert(meta.id.0, meta);
    }
    let sql = "SELECT message_id, folder_id FROM message_locations WHERE message_id IN rarray(?1)";
    for row in conn.prepare(sql)?.query_map([Rc::clone(&array)], |r| {
        Ok((r.get::<_, i64>(0)?, r.get(1)?))
    })? {
        let (id, folder) = row?;
        metas
            .entry(id)
            .and_modify(|m| m.folders.push(FolderId(folder)));
    }
    let sql = "SELECT mt.message_id, t.key FROM message_tags mt JOIN tags t ON t.id = mt.tag_id WHERE mt.message_id IN rarray(?1)";
    for row in conn.prepare(sql)?.query_map([array], |r| {
        Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?))
    })? {
        let (id, key) = row?;
        metas.entry(id).and_modify(|m| m.tags.push(key));
    }
    Ok(metas.into_values().collect())
}

/// The events a `MailboxService` hands out: they reach the core as before,
/// and new mail also refreshes open views.
pub struct ViewAwareEvents {
    pub inner: Arc<dyn MailboxEvents>,
    pub changes: Arc<ViewChanges>,
}

impl MailboxEvents for ViewAwareEvents {
    fn messages_ingested(&self, ids: &[MessageId]) {
        self.inner.messages_ingested(ids);
        self.changes.ingested(ids);
    }

    fn folder_counts_changed(&self, folder_ids: &[FolderId]) {
        self.inner.folder_counts_changed(folder_ids);
    }

    fn views_changed(&self, views: &[ViewHandle]) {
        self.inner.views_changed(views);
    }

    fn messages_removed(&self, ids: &[MessageId]) {
        self.inner.messages_removed(ids);
        self.changes.removed();
    }

    fn messages_changed(&self, ids: &[MessageId]) {
        self.inner.messages_changed(ids);
        self.changes.ingested(ids);
    }
}
