use mrv_types::{ThreadDetail, ThreadId};

use crate::{Core, CoreError};

impl Core {
    /// One conversation for the reader: its subject and every message,
    /// from every folder, oldest first.
    ///
    /// # Errors
    ///
    /// [`CoreError::Mailbox`] if the thread has no messages or can't be read.
    pub async fn thread_detail(&self, thread: ThreadId) -> Result<ThreadDetail, CoreError> {
        Ok(self.mailbox.thread_detail(thread).await?)
    }
}
