use mrv_store::RemoteAction;

use super::{RemoteDecision, sender_patterns};

/// `message_properties.remote_content_policy` values: Thunderbird's
/// `kBlockRemoteContent` and `kAllowRemoteContent`.
pub const POLICY_BLOCK: i64 = 1;
pub const POLICY_ALLOW: i64 = 2;

/// What `decide` needs to know about one message.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RemoteMeta {
    /// `remote_content_policy` on the message, if ever set.
    pub message_policy: Option<i64>,
    /// "Show once" was chosen for it in this session.
    pub allowed_this_session: bool,
    /// The sender's address (From), if it has one.
    pub sender: Option<String>,
    /// `privacy.remote_content.trusted_domains`, normalized.
    pub trusted_domains: Vec<String>,
    /// `privacy.remote_content.load_all` (off by default): Thunderbird's
    /// `mailnews.message_display.disable_remote_image` turned around.
    pub load_all: bool,
}

// ANCHOR: decide
/// Whether a message may load remote content, in the order of
/// Thunderbird's `ShouldAcceptRemoteContentForMsgHdr` (`nsMsgContentPolicy.cpp`):
/// 1. the message's own policy says allow;
/// 2. "Show once" in this session;
/// 3. feed articles (Phase 33; not built yet);
/// 4. trusted domains, which only open their own hosts (in the CSP);
/// 5. the sender: the most specific stored pattern (address, then `@domain`
///    up the parents) decides;
/// 6. with no pattern, `privacy.remote_content.load_all` decides. A sender
///    set to Block stays blocked even then.
pub fn decide(
    meta: &RemoteMeta,
    permission: &dyn Fn(&str) -> Option<RemoteAction>,
) -> RemoteDecision {
    if meta.message_policy == Some(POLICY_ALLOW) || meta.allowed_this_session {
        return RemoteDecision::Allowed;
    }
    let sender_says = meta
        .sender
        .as_deref()
        .map_or_default(sender_patterns)
        .iter()
        .find_map(|pattern| permission(pattern));
    match sender_says {
        Some(RemoteAction::Allow) => RemoteDecision::Allowed,
        None if meta.load_all => RemoteDecision::Allowed,
        Some(RemoteAction::Deny) | None => RemoteDecision::Blocked {
            trusted_hosts: meta.trusted_domains.clone(),
        },
    }
}
// ANCHOR_END: decide

/// Whether to record `remote_content_policy = 1` after this decision: a
/// first block, as Thunderbird marks it on the header.
#[must_use]
pub fn records_block(meta: &RemoteMeta, decision: &RemoteDecision) -> bool {
    meta.message_policy.is_none() && matches!(decision, RemoteDecision::Blocked { .. })
}

#[cfg(test)]
#[path = "policy_tests.rs"]
mod tests;
