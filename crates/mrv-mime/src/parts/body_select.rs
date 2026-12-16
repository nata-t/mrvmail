use super::{PartId, PartNode};

/// The part the reader shows as the message body.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BodyChoice {
    Html(PartId),
    Plain(PartId),
    /// Nothing displayable: the message is only attachments, or empty.
    None,
}

/// How much `multipart/alternative` wants a part, lowest first
/// (`priority_t` in `TB/mailnews/mime/src/mimemalt.h`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Priority {
    Undisplayable,
    Low,
    TextUnknown,
    TextPlain,
    Normal,
    High,
    Highest,
}

// ANCHOR: select_body
/// Chooses the body the way libmime displays a message:
/// - `multipart/alternative`: the last part with the highest priority
///   (`MimeMultipartAlternative_flush_children`);
/// - `multipart/related`: the part named by `start`, or the first part
///   (`MimeMultipartRelated_output_child_p`);
/// - any other multipart: the first part that holds a body;
/// - a part marked `Content-Disposition: attachment` is never the body.
#[must_use]
pub fn select_body(root: &PartNode, prefer_plaintext: bool) -> BodyChoice {
    body_in(root, prefer_plaintext, true).unwrap_or(BodyChoice::None)
}

fn body_in(node: &PartNode, prefer_plaintext: bool, top: bool) -> Option<BodyChoice> {
    let ct = node.content_type.as_str();
    if ct == "multipart/alternative" {
        let chosen = best_alternative(&node.children, prefer_plaintext)?;
        return body_in(chosen, prefer_plaintext, false);
    }
    if ct == "multipart/related" {
        return body_in(related_root(node)?, prefer_plaintext, false);
    }
    if ct.starts_with("multipart/") {
        return node
            .children
            .iter()
            .find_map(|child| body_in(child, prefer_plaintext, false));
    }
    // Only the outermost message/rfc822 is read through; one inside a
    // multipart is an attachment.
    if top && is_message(ct) {
        return body_in(node.children.first()?, prefer_plaintext, true);
    }
    leaf_body(node)
}
// ANCHOR_END: select_body

fn leaf_body(node: &PartNode) -> Option<BodyChoice> {
    if node.disposition.as_deref() == Some("attachment") {
        return None;
    }
    match node.content_type.as_str() {
        "text/html" => Some(BodyChoice::Html(node.id.clone())),
        "text" | "text/plain" | "text/enriched" | "text/richtext" => {
            Some(BodyChoice::Plain(node.id.clone()))
        }
        _ => None,
    }
}

/// The last child with the highest priority, if any is displayable.
fn best_alternative(children: &[PartNode], prefer_plaintext: bool) -> Option<&PartNode> {
    let mut best: Option<(&PartNode, Priority)> = None;
    for child in children {
        let priority = priority(&child.content_type, prefer_plaintext);
        let beats = best.is_none_or(|(_, top)| priority >= top);
        if priority > Priority::Undisplayable && beats {
            best = Some((child, priority));
        }
    }
    best.map(|(child, _)| child)
}

/// `MimeMultipartAlternative_prioritize_part`. Types we can't show yet are
/// undisplayable, so they never win over a plain-text alternative:
/// `text/calendar` (invitations come in Phase 24) and `text/rtf`.
fn priority(content_type: &str, prefer_plaintext: bool) -> Priority {
    match content_type {
        "text" if prefer_plaintext => Priority::High,
        "text" => Priority::TextUnknown,
        "text/plain" if prefer_plaintext => Priority::Highest,
        "text/plain" => Priority::TextPlain,
        "text/html" | "text/enriched" | "text/richtext" => Priority::High,
        "text/calendar" | "text/rtf" => Priority::Undisplayable,
        ct if ct.starts_with("text/") => Priority::TextUnknown,
        ct if ct.starts_with("image/") && prefer_plaintext => Priority::Undisplayable,
        ct if ct.starts_with("image/") => Priority::Low,
        ct if ct.starts_with("multipart/") || is_message(ct) => Priority::Normal,
        _ => Priority::Undisplayable,
    }
}

/// The root of a `multipart/related`: the part whose Content-ID is the
/// `start` parameter, else the first part. Thunderbird shows nothing when
/// `start` names no part; we fall back to the first part.
fn related_root(node: &PartNode) -> Option<&PartNode> {
    let by_start = node.start.as_deref().and_then(|start| {
        node.children
            .iter()
            .find(|child| child.content_id.as_deref() == Some(start))
    });
    by_start.or_else(|| node.children.first())
}

fn is_message(content_type: &str) -> bool {
    matches!(
        content_type,
        "message/rfc822" | "message/global" | "message/news"
    )
}
