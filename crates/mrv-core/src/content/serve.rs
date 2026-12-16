use mrv_mime::PartId;
use mrv_types::MessageId;

use super::{ContentResponse, ContentRoute, PART_CSP};
use crate::{Core, CoreError};

/// The content half of the core, borrowed from [`Core::content`].
pub struct Content<'a> {
    core: &'a Core,
}

impl Core {
    /// Serves `mrv://` requests.
    #[must_use]
    pub fn content(&self) -> Content<'_> {
        Content { core: self }
    }
}

impl Content<'_> {
    // ANCHOR: serve
    /// Answers one route. Missing messages and parts are a 404, never an
    /// error: the webview only sees a status.
    ///
    /// # Errors
    ///
    /// [`CoreError::Mailbox`] if the store can't be read.
    pub async fn serve(&self, route: ContentRoute) -> Result<ContentResponse, CoreError> {
        match route {
            ContentRoute::MessagePart { id, part } => self.part(id, &part).await,
            // TODO(phase-5.3.2): the framed body document.
            // TODO(phase-5.6.3): attachment bytes.
            ContentRoute::MessageBody { .. }
            | ContentRoute::Attachment { .. }
            | ContentRoute::NotFound => Ok(ContentResponse::not_found()),
        }
    }
    // ANCHOR_END: serve

    async fn part(&self, id: MessageId, part: &PartId) -> Result<ContentResponse, CoreError> {
        let Some(found) = self.core.mailbox().message_part(id, part).await? else {
            return Ok(ContentResponse::not_found());
        };
        Ok(ContentResponse::new(200, &found.content_type, found.bytes)
            .with_header("Content-Security-Policy", PART_CSP.to_owned()))
    }
}
