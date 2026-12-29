use std::fmt::Write;
use std::time::Duration;

use mrv_mime::PartId;
use mrv_types::MessageId;

use super::{
    ContentResponse, ContentRoute, PART_CSP, Theme, body_document, csp_for, reporter_hash,
};
use crate::{Core, CoreError};

/// How long a reader waits for a body fetch before "not downloaded".
pub const BODY_WAIT: Duration = Duration::from_secs(30);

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
            ContentRoute::Attachment { id } => self.attachment(id).await,
            ContentRoute::NotFound => Ok(ContentResponse::not_found()),
        }
    }
    // ANCHOR_END: serve

    // ANCHOR: serve_body
    /// The framed body document with its CSP, which follows the message's
    /// remote-content decision.
    async fn body(&self, id: MessageId, theme: Theme) -> Result<ContentResponse, CoreError> {
        if !self.body_available(id).await {
            return Ok(ContentResponse::new(
                503,
                "text/plain; charset=utf-8",
                b"This message isn't downloaded yet.".to_vec(),
            ));
        }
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

    /// Waits up to [`BODY_WAIT`] for the body to be fetched (9.7.3). A
    /// message with no server (a local folder) or one the store already
    /// holds answers at once; offline or too slow is "not available".
    async fn body_available(&self, id: MessageId) -> bool {
        let fetch = self
            .core
            .bodies()
            .ensure_body(id, mrv_sync::BodyPriority::Interactive);
        match tokio::time::timeout(BODY_WAIT, fetch).await {
            // Fetched, or nothing to fetch: a local folder's message, an
            // account not yet connected, or no such message. The store
            // answers either way.
            Ok(
                Ok(_)
                | Err(mrv_sync::SyncError::NoBackend(_) | mrv_sync::SyncError::UnknownMessage(_)),
            ) => true,
            Ok(Err(error)) => {
                tracing::info!(message = id.0, %error, "body fetch failed");
                false
            }
            Err(_) => false,
        }
    }

    async fn part(&self, id: MessageId, part: &PartId) -> Result<ContentResponse, CoreError> {
        let Some(found) = self.core.mailbox().message_part(id, part).await? else {
            return Ok(ContentResponse::not_found());
        };
        Ok(ContentResponse::new(200, &found.content_type, found.bytes)
            .with_header("Content-Security-Policy", PART_CSP.to_owned()))
    }

    // ANCHOR: serve_attachment
    /// An attachment's bytes with its stored type, as a download: the
    /// chips show image thumbnails from here, and nothing renders it as a
    /// page.
    async fn attachment(&self, id: i64) -> Result<ContentResponse, CoreError> {
        let found = match self.core.attachment(id).await {
            Ok(found) => found,
            Err(CoreError::UnknownAttachment(_) | CoreError::EmptyAttachment(_)) => {
                return Ok(ContentResponse::not_found());
            }
            Err(error) => return Err(error),
        };
        Ok(ContentResponse::new(200, &found.content_type, found.bytes)
            .with_header("Content-Security-Policy", PART_CSP.to_owned())
            .with_header("Content-Disposition", content_disposition(&found.file_name)))
    }
    // ANCHOR_END: serve_attachment
}

/// `attachment; filename*=UTF-8''<name>` (RFC 6266, RFC 8187), every byte
/// outside the attr-chars percent-encoded, so no name can break the header.
#[must_use]
pub fn content_disposition(file_name: &str) -> String {
    let mut encoded = String::with_capacity(file_name.len());
    for byte in file_name.bytes() {
        if byte.is_ascii_alphanumeric() || b"!#$&+-.^_`|~".contains(&byte) {
            encoded.push(char::from(byte));
        } else {
            let _ = write!(encoded, "%{byte:02X}");
        }
    }
    format!("attachment; filename*=UTF-8''{encoded}")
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
