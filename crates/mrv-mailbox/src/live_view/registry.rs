use std::collections::HashMap;

use jiff::tz::TimeZone;
use mrv_store::ReadPool;
use mrv_types::{ThreadId, ViewHandle, ViewOptions, ViewSpec, ViewWindow};
use tokio::sync::Mutex;

use super::LiveView;
use crate::{MailboxError, unix_now};

/// Open views kept at once; opening one more closes the least recently used.
pub const MAX_OPEN_VIEWS: usize = 64;

struct Entry {
    view: LiveView,
    used: u64,
}

#[derive(Default)]
struct Registry {
    views: HashMap<ViewHandle, Entry>,
    next_handle: u32,
    clock: u64,
}

// ANCHOR: live_views
/// Every open view, by handle. The UI opens a view, asks for windows and
/// counts, changes options or open threads, and closes it (decision 0018).
pub struct LiveViews {
    readers: ReadPool,
    tz: TimeZone,
    registry: Mutex<Registry>,
}
// ANCHOR_END: live_views

impl LiveViews {
    #[must_use]
    pub fn new(readers: ReadPool, tz: TimeZone) -> Self {
        Self {
            readers,
            tz,
            registry: Mutex::new(Registry::default()),
        }
    }

    /// Opens a view and builds its rows.
    ///
    /// # Errors
    ///
    /// [`MailboxError::InvalidView`] for a spec that can't be shown, or a
    /// store error if the rows can't be read.
    pub async fn open_view(
        &self,
        spec: ViewSpec,
        options: ViewOptions,
    ) -> Result<ViewHandle, MailboxError> {
        let mut view = LiveView::new(spec, options, self.tz.clone())?;
        view.rebuild(&self.readers, unix_now()).await?;
        let mut registry = self.registry.lock().await;
        if registry.views.len() >= MAX_OPEN_VIEWS {
            let oldest = registry
                .views
                .iter()
                .min_by_key(|(_, e)| e.used)
                .map(|(h, _)| *h);
            oldest.map(|h| registry.views.remove(&h));
        }
        registry.next_handle += 1;
        registry.clock += 1;
        let handle = ViewHandle(registry.next_handle);
        let used = registry.clock;
        registry.views.insert(handle, Entry { view, used });
        Ok(handle)
    }

    /// Closes a view. Returns whether it was open.
    pub async fn close_view(&self, handle: ViewHandle) -> bool {
        self.registry.lock().await.views.remove(&handle).is_some()
    }

    /// New sort or grouping; returns the new row count.
    ///
    /// # Errors
    ///
    /// [`MailboxError::UnknownView`], or a store error.
    pub async fn update_view(
        &self,
        handle: ViewHandle,
        options: ViewOptions,
    ) -> Result<u32, MailboxError> {
        self.change(handle, |view| view.set_options(options)).await
    }

    /// Opens or closes one thread; returns the new row count.
    ///
    /// # Errors
    ///
    /// [`MailboxError::UnknownView`], or a store error.
    pub async fn set_thread_expanded(
        &self,
        handle: ViewHandle,
        thread: ThreadId,
        expanded: bool,
    ) -> Result<u32, MailboxError> {
        self.change(handle, |view| view.set_expanded(thread, expanded))
            .await
    }

    /// Opens or closes every thread; returns the new row count.
    ///
    /// # Errors
    ///
    /// [`MailboxError::UnknownView`], or a store error.
    pub async fn set_all_threads_expanded(
        &self,
        handle: ViewHandle,
        expanded: bool,
    ) -> Result<u32, MailboxError> {
        self.change(handle, |view| view.set_all_expanded(expanded))
            .await
    }

    /// Rows `offset..offset + limit` of a view.
    ///
    /// # Errors
    ///
    /// [`MailboxError::UnknownView`], or a store error.
    pub async fn view_window(
        &self,
        handle: ViewHandle,
        offset: u32,
        limit: u32,
    ) -> Result<ViewWindow, MailboxError> {
        let mut registry = self.registry.lock().await;
        let entry = touch(&mut registry, handle)?;
        entry.view.window(&self.readers, offset, limit).await
    }

    /// How many rows a view has.
    ///
    /// # Errors
    ///
    /// [`MailboxError::UnknownView`].
    pub async fn view_count(&self, handle: ViewHandle) -> Result<u32, MailboxError> {
        Ok(touch(&mut *self.registry.lock().await, handle)?
            .view
            .count())
    }

    /// Applies `edit` to a view, rebuilds it and returns its row count.
    async fn change(
        &self,
        handle: ViewHandle,
        edit: impl FnOnce(&mut LiveView),
    ) -> Result<u32, MailboxError> {
        let mut registry = self.registry.lock().await;
        let entry = touch(&mut registry, handle)?;
        edit(&mut entry.view);
        entry.view.rebuild(&self.readers, unix_now()).await?;
        Ok(entry.view.count())
    }

    /// Rebuilds the views for which `affects` is true; returns their handles.
    pub(crate) async fn rebuild_where(
        &self,
        affects: impl Fn(&LiveView) -> bool,
    ) -> Result<Vec<ViewHandle>, MailboxError> {
        let mut registry = self.registry.lock().await;
        let mut rebuilt = Vec::new();
        for (handle, entry) in &mut registry.views {
            if affects(&entry.view) {
                entry.view.rebuild(&self.readers, unix_now()).await?;
                rebuilt.push(*handle);
            }
        }
        rebuilt.sort_by_key(|h| h.0);
        Ok(rebuilt)
    }

    pub(crate) fn readers(&self) -> &ReadPool {
        &self.readers
    }
}

/// The view for `handle`, marked as just used.
fn touch(registry: &mut Registry, handle: ViewHandle) -> Result<&mut Entry, MailboxError> {
    registry.clock += 1;
    let now = registry.clock;
    let entry = registry
        .views
        .get_mut(&handle)
        .ok_or(MailboxError::UnknownView(handle.0))?;
    entry.used = now;
    Ok(entry)
}
