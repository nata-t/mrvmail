use std::path::{Path, PathBuf};

use mrv_mailbox::{AttachmentContent, needs_open_confirmation, split_base_and_extension};
use mrv_types::MessageId;

use crate::{Core, CoreError};

/// What [`Core::prepare_open`] did with an attachment.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AttachmentOpen {
    /// Written to the cache at this path, ready for the system app.
    Ready(PathBuf),
    /// It could run as a program; nothing was written until confirmed.
    NeedsConfirmation(String),
}

impl Core {
    // ANCHOR: prepare_open
    /// Writes attachment `id` to the cache for the system app to open.
    /// Empty attachments are refused, as `AttachmentInfo.open` does; a file
    /// that could run as a program waits for `confirmed`.
    ///
    /// # Errors
    ///
    /// [`CoreError::UnknownAttachment`], [`CoreError::EmptyAttachment`],
    /// [`CoreError::AttachmentFile`] if the cache can't be written, or
    /// [`CoreError::Mailbox`] if the store can't be read.
    pub async fn prepare_open(
        &self,
        id: i64,
        confirmed: bool,
    ) -> Result<AttachmentOpen, CoreError> {
        let content = self.attachment(id).await?;
        if !confirmed && needs_open_confirmation(&content.file_name) {
            return Ok(AttachmentOpen::NeedsConfirmation(content.file_name));
        }
        let cache = self.attachment_cache.clone();
        let path = blocking(move || {
            cache
                .write(content.message_id, &content.file_name, &content.bytes)
                .map_err(|source| file_error(&content.file_name, source))
        })
        .await?;
        Ok(AttachmentOpen::Ready(path))
    }
    // ANCHOR_END: prepare_open

    /// Saves attachment `id` at `path`, which the user picked (the save
    /// dialog already asked before replacing a file).
    ///
    /// # Errors
    ///
    /// As [`Core::prepare_open`].
    pub async fn save_attachment(&self, id: i64, path: PathBuf) -> Result<(), CoreError> {
        let content = self.attachment(id).await?;
        blocking(move || {
            std::fs::write(&path, &content.bytes)
                .map_err(|source| CoreError::AttachmentFile { path, source })
        })
        .await
    }

    // ANCHOR: save_all_attachments
    /// Saves every listed attachment of `message` into `dir`, with unique
    /// names; a name a file already has gets the next free `name(n).ext`
    /// instead of replacing it. Refuses if any is empty, as
    /// `AttachmentInfo.saveAttachments` does. Returns the names written.
    ///
    /// # Errors
    ///
    /// As [`Core::prepare_open`].
    pub async fn save_all_attachments(
        &self,
        message: MessageId,
        dir: PathBuf,
    ) -> Result<Vec<String>, CoreError> {
        let contents = self.mailbox.attachment_contents(message, true).await?;
        if let Some(empty) = contents.iter().find(|a| a.bytes.is_empty()) {
            return Err(CoreError::EmptyAttachment(empty.file_name.clone()));
        }
        blocking(move || {
            let mut written = Vec::with_capacity(contents.len());
            for content in contents {
                let name = free_name(&dir, &content.file_name);
                let path = dir.join(&name);
                std::fs::write(&path, &content.bytes)
                    .map_err(|source| CoreError::AttachmentFile { path, source })?;
                written.push(name);
            }
            Ok(written)
        })
        .await
    }
    // ANCHOR_END: save_all_attachments

    // ANCHOR: attachment_or_fetch
    /// The attachment's bytes: from the stored message, or, when the body
    /// is stored only in part and the attachment lies beyond it, fetched
    /// from the server through the part cache (9.7.4).
    pub(crate) async fn attachment(&self, id: i64) -> Result<AttachmentContent, CoreError> {
        let content = match self.mailbox.attachment_content(id).await? {
            Some(content) => content,
            None => self.fetch_attachment(id).await?,
        };
        if content.bytes.is_empty() {
            return Err(CoreError::EmptyAttachment(content.file_name));
        }
        Ok(content)
    }

    async fn fetch_attachment(&self, id: i64) -> Result<AttachmentContent, CoreError> {
        let row = self
            .store
            .readers()
            .read(move |conn| mrv_store::attachment_by_id(conn, id))
            .await
            .map_err(mrv_mailbox::MailboxError::from)?
            .ok_or(CoreError::UnknownAttachment(id))?;
        let bytes = self
            .bodies()
            .fetch_part(row.message_id, &row.fields.part_id)
            .await?;
        Ok(AttachmentContent {
            id,
            message_id: row.message_id,
            file_name: mrv_mailbox::safe_file_name(&mrv_mailbox::display_name(&row)),
            content_type: row.fields.mime_type,
            bytes,
        })
    }
    // ANCHOR_END: attachment_or_fetch
}

/// `name`, or `name(1).ext`, `name(2).ext`… whichever `dir` doesn't have.
fn free_name(dir: &Path, name: &str) -> String {
    let (base, ext) = split_base_and_extension(name);
    let mut candidate = name.to_owned();
    let mut n = 1;
    while dir.join(&candidate).exists() {
        candidate = format!("{base}({n}){ext}");
        n += 1;
    }
    candidate
}

fn file_error(name: &str, source: std::io::Error) -> CoreError {
    CoreError::AttachmentFile {
        path: PathBuf::from(name),
        source,
    }
}

/// Runs file I/O off the async threads.
async fn blocking<T: Send + 'static>(
    work: impl FnOnce() -> Result<T, CoreError> + Send + 'static,
) -> Result<T, CoreError> {
    tokio::task::spawn_blocking(work)
        .await
        .map_err(|error| CoreError::Mailbox(mrv_mailbox::MailboxError::Task(error.to_string())))?
}
