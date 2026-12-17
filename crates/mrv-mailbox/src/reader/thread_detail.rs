use mrv_types::{MessageRow, ThreadDetail, ThreadId, ViewSpec};
use rusqlite::{OptionalExtension, params_from_iter};

use crate::live_view::{MESSAGE_COLUMNS, message_row};
use crate::{MailboxError, MailboxService, ViewFilter};

impl MailboxService {
    // ANCHOR: thread_detail
    /// Every message of a conversation, oldest first, from every folder: the
    /// rows of a `ViewSpec::Thread` view (`initWithConversation`). The
    /// subject is the root message's, or the oldest one's.
    ///
    /// # Errors
    ///
    /// [`MailboxError::UnknownThread`] if the thread has no messages;
    /// [`MailboxError::Store`] if it can't be read.
    pub async fn thread_detail(&self, thread: ThreadId) -> Result<ThreadDetail, MailboxError> {
        let (clause, values) = ViewFilter::from_spec(&ViewSpec::Thread(thread))?.sql_clause();
        let (messages, root_subject) = self
            .readers()
            .read(move |conn| {
                let sql = format!(
                    "SELECT {MESSAGE_COLUMNS} FROM messages m WHERE {clause} ORDER BY m.date, m.id"
                );
                let mut stmt = conn.prepare_cached(&sql)?;
                let rows = stmt.query_map(params_from_iter(values), message_row)?;
                let messages: Vec<MessageRow> = rows.collect::<Result<_, _>>()?;
                let root_subject: Option<String> = conn
                    .query_row(
                        "SELECT m.subject FROM threads t JOIN messages m ON m.id = t.root_message_id
                         WHERE t.id = ?1",
                        [thread.0],
                        |r| r.get(0),
                    )
                    .optional()?
                    .flatten();
                Ok((messages, root_subject))
            })
            .await?;
        let Some(oldest) = messages.first() else {
            return Err(MailboxError::UnknownThread(thread));
        };
        Ok(ThreadDetail {
            thread_id: thread,
            subject: root_subject.or_else(|| oldest.subject.clone()),
            messages,
        })
    }
    // ANCHOR_END: thread_detail
}
