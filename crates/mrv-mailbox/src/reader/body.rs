use mail_parser::MessageParser;
use mrv_mime::{
    BodyChoice, CidMap, PartId, SanitizeContext, SanitizedHtml, build_part_tree, fixed_lines,
    part_text, plain_to_html, sanitize_html, select_body, unflow,
};
use mrv_types::MessageId;

use super::ReaderPrefs;
use crate::{MailboxError, MailboxService};

impl MailboxService {
    // ANCHOR: message_body
    /// The body of a stored message as safe HTML for the frame: an HTML body
    /// sanitized with its `cid:` images pointing at `part_url`, a plain-text
    /// body unflowed and converted. `None` when the message or its body
    /// isn't stored; an empty document when it has no displayable body.
    ///
    /// # Errors
    ///
    /// [`MailboxError::Store`] if the database or blob can't be read.
    pub async fn message_body(
        &self,
        id: MessageId,
        part_url: &(dyn Fn(&PartId) -> String + Sync),
    ) -> Result<Option<SanitizedHtml>, MailboxError> {
        let prefs = self.readers().read(ReaderPrefs::load).await?;
        let Some(raw) = self.message_raw(id).await? else {
            return Ok(None);
        };
        let Some(message) = MessageParser::new().parse(&raw) else {
            return Ok(Some(SanitizedHtml::default()));
        };
        let tree = build_part_tree(&message);
        let rendered = match select_body(&tree, prefs.prefer_plaintext) {
            BodyChoice::Html(part) => {
                let html = part_text(&message, &tree, &part).unwrap_or_default();
                let cids = CidMap::from_tree(&tree, part_url);
                sanitize_html(&html, &SanitizeContext { cids })
            }
            BodyChoice::Plain(part) => {
                let text = part_text(&message, &tree, &part).unwrap_or_default();
                let paragraphs = match tree.find(&part).and_then(|node| node.flowed) {
                    Some(delsp) => unflow(&text, delsp),
                    None => fixed_lines(&text),
                };
                SanitizedHtml {
                    html: format!(
                        "<div class=\"mrv-plain\">{}</div>",
                        plain_to_html(&paragraphs)
                    ),
                    remote: mrv_mime::RemoteResources::default(),
                }
            }
            BodyChoice::None => SanitizedHtml::default(),
        };
        Ok(Some(rendered))
    }
    // ANCHOR_END: message_body
}
