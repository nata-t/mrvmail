use mail_parser::Message;
use mrv_mime::{BodyChoice, PartNode, SanitizeContext, part_text, sanitize_html, select_body};
use mrv_types::{MessageId, RemoteSummary};

use crate::remote_content::{address_of, normalize_sender_address, normalize_sender_domain};
use crate::{MailboxError, MailboxService, RemoteDecision};

impl MailboxService {
    // ANCHOR: remote_summary
    /// What the banner needs: how much remote content the HTML body holds,
    /// whether it is blocked (`remote_decision`), and the sender's address
    /// and domain for "Always for …". A plain-text body holds none.
    pub(crate) async fn remote_summary(
        &self,
        id: MessageId,
        parsed: Option<(&Message<'_>, &PartNode)>,
        allowed_this_session: bool,
    ) -> Result<RemoteSummary, MailboxError> {
        let remote = parsed.map(|(message, tree)| match select_body(tree, false) {
            BodyChoice::Html(part) => {
                let html = part_text(message, tree, &part).unwrap_or_default();
                sanitize_html(&html, &SanitizeContext::default()).remote
            }
            _ => mrv_mime::RemoteResources::default(),
        });
        let remote = remote.unwrap_or_default();
        let decision = self.remote_decision(id, allowed_this_session).await?;
        let sender = parsed
            .and_then(|(message, _)| message.root().from()?.first()?.address().map(str::to_owned))
            .and_then(|a| address_of(&a));
        let domain = sender
            .as_deref()
            .and_then(|a| a.rsplit_once('@'))
            .and_then(|(_, d)| normalize_sender_domain(d).ok());
        Ok(RemoteSummary {
            blocked: remote.count > 0 && matches!(decision, RemoteDecision::Blocked { .. }),
            count: remote.count,
            hosts: remote.hosts.into_iter().collect(),
            sender: sender.as_deref().map(normalize_sender_address),
            domain,
        })
    }
    // ANCHOR_END: remote_summary
}
