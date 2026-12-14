use mrv_mailbox::{
    FolderSpec, IngestBatch, LocationInput, MailboxService, PrepareContext, unix_now,
};
use mrv_types::{AccountId, CancelToken, FolderId};
use tokio::sync::mpsc;
use tokio::task::JoinHandle;

use super::plan::{PlannedFolder, plan};
use super::producer::{Chunk, Producer};
use super::{ImportProgress, ImportReport, ImportSource, ProgressSink};
use crate::ImportError;

// ANCHOR: import
/// Imports `source` into Local Folders. A blocking thread reads and prepares
/// messages (parsing and blob writes on rayon) while this task commits them,
/// so reading and writing overlap. Cancelling stops between chunks; chunks
/// already committed stay, and running the same import again skips them.
///
/// # Errors
///
/// [`ImportError`] if the source can't be read (a malformed mbox, a missing
/// file) or the store can't be written. Chunks committed before the error stay.
pub async fn import(
    mailbox: &MailboxService,
    source: &ImportSource,
    sink: &dyn ProgressSink,
    cancel: &CancelToken,
) -> Result<ImportReport, ImportError> {
    let (folders, bytes_total) = plan(source)?;
    let account = mailbox.ensure_local_account().await?;
    let target = Target {
        account,
        folder_ids: create_folders(mailbox, account, &folders).await?,
    };
    let mut report = ImportReport {
        folders: folders.len(),
        ..ImportReport::default()
    };
    let mut progress = ImportProgress {
        bytes_total,
        ..ImportProgress::default()
    };

    let localized_re = mailbox.threading_prefs().await?.localized_re;
    let (mut rx, reader) = start_reader(mailbox, folders, localized_re, cancel);
    while let Some(chunk) = rx.recv().await {
        let chunk = chunk?;
        progress.bytes_done = (progress.bytes_done + chunk.bytes).min(bytes_total);
        commit(mailbox, &target, chunk, &mut report).await?;
        progress.messages = report.imported + report.skipped;
        sink.progress(progress);
    }
    reader.await.map_err(|_| ImportError::ReaderStopped)?;
    report.cancelled = cancel.is_cancelled();
    if !report.cancelled {
        sink.progress(ImportProgress {
            bytes_done: bytes_total,
            ..progress
        });
    }
    Ok(report)
}
// ANCHOR_END: import

/// Starts the blocking reader; chunks arrive on the receiver, two at most
/// waiting, so reading stays just ahead of writing.
fn start_reader(
    mailbox: &MailboxService,
    folders: Vec<PlannedFolder>,
    localized_re: Vec<String>,
    cancel: &CancelToken,
) -> (mpsc::Receiver<Result<Chunk, ImportError>>, JoinHandle<()>) {
    let (tx, rx) = mpsc::channel(2);
    let ctx = PrepareContext {
        localized_re,
        received_at: unix_now(),
    };
    let producer = Producer {
        blobs: mailbox.blobs().clone(),
        ctx,
        cancel: cancel.clone(),
        tx,
    };
    (
        rx,
        tokio::task::spawn_blocking(move || producer.run(folders)),
    )
}

/// Creates the planned folders, parents first, reusing any that exist.
async fn create_folders(
    mailbox: &MailboxService,
    account: AccountId,
    folders: &[PlannedFolder],
) -> Result<Vec<FolderId>, ImportError> {
    let mut ids: Vec<FolderId> = Vec::with_capacity(folders.len());
    for folder in folders {
        let spec = FolderSpec {
            parent: folder.parent.map(|index| ids[index]),
            name: folder.name.clone(),
            flags: folder.flags,
            sort_order: folder.sort_order,
        };
        ids.push(mailbox.ensure_folder(account, spec).await?);
    }
    Ok(ids)
}

/// The account and the created folders, by plan index.
struct Target {
    account: AccountId,
    folder_ids: Vec<FolderId>,
}

async fn commit(
    mailbox: &MailboxService,
    target: &Target,
    chunk: Chunk,
    report: &mut ImportReport,
) -> Result<(), ImportError> {
    let mut batch = IngestBatch::new(target.account);
    let location = LocationInput::local(target.folder_ids[chunk.folder]);
    for message in chunk.messages {
        batch.push(message, location);
    }
    let done = batch.commit(mailbox.writer(), mailbox.events()).await?;
    report.imported += done.ingested.len() as u64;
    report.skipped += done.skipped as u64;
    Ok(())
}
