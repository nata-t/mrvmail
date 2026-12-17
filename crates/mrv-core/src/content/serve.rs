use mrv_mime::PartId;
use mrv_types::MessageId;

use super::{
    ContentResponse, ContentRoute, PART_CSP, Theme, body_document, csp_for, reporter_hash,
};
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
            ContentRoute::MessageBody { id, theme } => self.body(id, theme).await,
            ContentRoute::MessagePart { id, part } => self.part(id, &part).await,
            // TODO(phase-5.6.3): attachment bytes.
            ContentRoute::Attachment { .. } | ContentRoute::NotFound => {
                Ok(ContentResponse::not_found())
            }
        }
    }
    // ANCHOR_END: serve

    // ANCHOR: serve_body
    /// The framed body document with its CSP, which follows the message's
    /// remote-content decision.
    async fn body(&self, id: MessageId, theme: Theme) -> Result<ContentResponse, CoreError> {
        let part_url = |part: &PartId| part_url(id, part);
        let Some(body) = self.core.mailbox().message_body(id, &part_url).await? else {
            return Ok(ContentResponse::not_found());
        };
        let decision = self
            .core
            .mailbox()
            .remote_decision(id, self.core.shown_once(id))
            .await?;
        let document = body_document(&body, theme);
        Ok(
            ContentResponse::new(200, "text/html; charset=utf-8", document.into_bytes())
                .with_header(
                    "Content-Security-Policy",
                    csp_for(&decision, reporter_hash()),
                ),
        )
    }
    // ANCHOR_END: serve_body

    async fn part(&self, id: MessageId, part: &PartId) -> Result<ContentResponse, CoreError> {
        let Some(found) = self.core.mailbox().message_part(id, part).await? else {
            return Ok(ContentResponse::not_found());
        };
        Ok(ContentResponse::new(200, &found.content_type, found.bytes)
            .with_header("Content-Security-Policy", PART_CSP.to_owned()))
    }
}

/// Where the frame loads a part from; `$` is escaped as in `content-url.ts`.
#[must_use]
pub fn part_url(id: MessageId, part: &PartId) -> String {
    format!(
        "mrv://localhost/message/{}/part/{}",
        id.0,
        part.as_str().replace('$', "%24")
    )
}

impl Core {
    /// Whether "Show once" was chosen for this message in this run.
    pub(crate) fn shown_once(&self, id: MessageId) -> bool {
        self.shown_once.lock().is_ok_and(|set| set.contains(&id))
    }
}
