//! The message half of the IMAP backend: every call checks out a pooled
//! connection for the folder and makes sure it is selected, since a
//! `FETCH` or `SEARCH` only means something in the selected mailbox.
use futures_util::StreamExt;
use mrv_imap::{CapabilityFlags, ImapError, PooledConn, Preview, Purpose};
use mrv_types::{FetchedHeader, FlagUpdate, SelectInfo, SelectMode, UidSet};

use super::ImapBackend;
use crate::BackendError;

/// A `NO` to `SELECT` means the folder is gone or unreadable.
fn no_such_folder(error: ImapError, path: &str) -> BackendError {
    match error {
        ImapError::No { .. } => BackendError::NoSuchFolder(path.to_owned()),
        other => other.into(),
    }
}

pub(crate) async fn select(
    backend: &ImapBackend,
    path: &str,
    mode: &SelectMode,
) -> Result<SelectInfo, BackendError> {
    let mut conn = backend
        .pool
        .checkout(Purpose::Mailbox(path.to_owned()))
        .await?;
    mrv_imap::select_mailbox(&mut conn, path, mode)
        .await
        .map_err(|error| no_such_folder(error, path))
}

// ANCHOR: selected
/// A connection with `path` selected: the pool prefers one that already
/// is; otherwise a plain `SELECT` runs first.
pub(crate) async fn selected(
    backend: &ImapBackend,
    path: &str,
) -> Result<PooledConn, BackendError> {
    let mut conn = backend
        .pool
        .checkout(Purpose::Mailbox(path.to_owned()))
        .await?;
    let already = conn
        .selected()
        .is_some_and(|selected| same_mailbox(selected, path));
    if !already {
        mrv_imap::select_mailbox(&mut conn, path, &SelectMode::Plain)
            .await
            .map_err(|error| no_such_folder(error, path))?;
    }
    Ok(conn)
}
// ANCHOR_END: selected

fn same_mailbox(a: &str, b: &str) -> bool {
    a == b || (a.eq_ignore_ascii_case("INBOX") && b.eq_ignore_ascii_case("INBOX"))
}

pub(crate) async fn fetch_headers(
    backend: &ImapBackend,
    path: &str,
    uids: &UidSet,
) -> Result<Vec<FetchedHeader>, BackendError> {
    let mut conn = selected(backend, path).await?;
    let with_modseq = conn.capabilities().has(CapabilityFlags::CONDSTORE);
    let items: Vec<Result<FetchedHeader, ImapError>> =
        mrv_imap::fetch_headers(&mut conn, uids, with_modseq)
            .collect()
            .await;
    items
        .into_iter()
        .map(|item| item.map_err(BackendError::from))
        .collect()
}

pub(crate) async fn search_all_uids(
    backend: &ImapBackend,
    path: &str,
) -> Result<UidSet, BackendError> {
    let mut conn = selected(backend, path).await?;
    Ok(mrv_imap::search_all_uids(&mut conn).await?)
}

pub(crate) async fn fetch_previews(
    backend: &ImapBackend,
    path: &str,
    uids: &UidSet,
    bytes: u32,
) -> Result<Vec<Preview>, BackendError> {
    let mut conn = selected(backend, path).await?;
    Ok(mrv_imap::fetch_previews(&mut conn, uids, bytes).await?)
}

pub(crate) async fn fetch_flags(
    backend: &ImapBackend,
    path: &str,
    uids: &UidSet,
    changed_since: Option<u64>,
) -> Result<Vec<FlagUpdate>, BackendError> {
    let mut conn = selected(backend, path).await?;
    Ok(mrv_imap::fetch_flags(&mut conn, uids, changed_since).await?)
}

/// The whole message (or its first `limit` bytes) in adaptive chunks; the
/// chunk size learned here carries over to the next message.
pub(crate) async fn fetch_message(
    backend: &ImapBackend,
    path: &str,
    uid: u32,
    limit: Option<u64>,
) -> Result<Vec<u8>, BackendError> {
    let mut conn = selected(backend, path).await?;
    let mut sizes = *backend
        .body_sizes
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let result = mrv_imap::fetch_message(&mut conn, uid, &mut sizes, limit).await;
    *backend
        .body_sizes
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner) = sizes;
    result.map_err(|error| match error {
        ImapError::Protocol(text) => BackendError::Protocol(text),
        other => other.into(),
    })
}
