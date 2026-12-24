//! What the last session setup learned about the server, shared between the
//! connector that opens connections and the backend that lists folders.
use std::sync::{Arc, Mutex, PoisonError};

use mrv_imap::{ListPlan, NamespaceList, SessionInfo};

/// The listing plan (namespaces, server ID) of the account's server. Empty
/// until the first connection is set up; cloning shares it.
#[derive(Debug, Clone, Default)]
pub struct SessionFacts {
    plan: Arc<Mutex<Option<ListPlan>>>,
}

impl SessionFacts {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Records what `after_authenticated` found. `delimiter` stands in for
    /// a server without NAMESPACE (from `LIST "" ""`).
    pub fn record(&self, info: &SessionInfo, delimiter: Option<char>) {
        let namespaces = info
            .namespaces
            .clone()
            .unwrap_or_else(|| NamespaceList::single_personal(delimiter));
        let plan = ListPlan {
            namespaces,
            server_id: info.server_id.clone(),
        };
        *self.lock() = Some(plan);
    }

    /// The plan to list with, if a session was set up.
    #[must_use]
    pub fn plan(&self) -> Option<ListPlan> {
        self.lock().clone()
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, Option<ListPlan>> {
        self.plan.lock().unwrap_or_else(PoisonError::into_inner)
    }
}
