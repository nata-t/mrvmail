//! Mail in the local store: ingest, and from Phase 4.5 threading and live
//! views.
#![cfg_attr(test, allow(clippy::unwrap_used, clippy::expect_used))]

mod attachments;
mod error;
mod events;
mod folders;
mod ingest;
mod live_view;
mod new_flag;
mod reader;
mod remote_content;
mod service;
mod threading;
mod unread_total;

pub use attachments::{
    AttachmentCache, AttachmentContent, CACHE_DIR, FALLBACK_NAME, MAX_AGE, MAX_NAME_BYTES,
    decode_attachment, display_name, needs_open_confirmation, safe_file_name,
    split_base_and_extension, unique_file_names,
};
pub use error::MailboxError;
pub use events::{MailboxEvents, NoEvents};
pub use ingest::{
    BODY_SUMMARY_JOB, BodySummaryJob, HeaderOnlyMessage, IngestBatch, IngestReport, LocationInput,
    PrepareContext, PreparedMessage, RawMessage, SNIPPET_CHARS, body_summary, prepare_all,
    prepare_message, snippet_of,
};
pub use live_view::{
    COALESCE, DateGroup, Expansion, LiveView, LiveViews, MAX_OPEN_VIEWS, MessageMeta, PREFIX_ROWS,
    RowKey, ViewAwareEvents, ViewChanges, ViewFilter, date_group, key_query,
};
pub use reader::{PartBytes, ReaderPrefs, addresses, header_view};
pub use remote_content::{
    InvalidDomain, POLICY_ALLOW, POLICY_BLOCK, RemoteDecision, RemoteMeta, TRUSTED_DOMAINS,
    address_of, decide, is_public_suffix, normalize_sender_address, normalize_sender_domain,
    records_block, sender_patterns, set_message_policy,
};
pub use service::{FolderSpec, LOCAL_FOLDERS, MailboxService, unix_now};
pub use threading::ThreadingPrefs;
pub use threading::{
    Incoming, JwzMessage, JwzThread, RebuildReport, Threaded, Threading, merge_threads,
    rebuild_threads, refresh_threads, thread_batch, thread_message,
};
pub use unread_total::{
    COUNT_INBOX_ONLY, UNREAD_DEBOUNCE, counts_toward_badge, follow_unread_total,
};
