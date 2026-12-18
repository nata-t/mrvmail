use super::{CidRefs, PartId, PartNode, is_message};

/// One attachment of a message, as the attachment list and the database
/// (`attachments` table) see it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AttachmentInfo {
    pub part_id: PartId,
    /// The sender's name for it, or one made up (`part-1.2.png`,
    /// `<subject>.eml`); see [`display_name`].
    pub file_name: String,
    pub content_type: String,
    pub size: u64,
    pub content_id: Option<String>,
    /// Shown inside the body through a `cid:` URL; the list hides it.
    pub is_inline: bool,
}

// ANCHOR: attachment_list
/// The attachments of a message, in document order, following
/// Thunderbird's `BuildAttachmentList` (which parts are candidates) and
/// `NotifyEmittersOfAttachmentList` (which candidates are hidden), both in
/// `TB/mailnews/mime/src/mimemoz2.cpp`.
#[must_use]
pub fn attachment_list(root: &PartNode, refs: &CidRefs) -> Vec<AttachmentInfo> {
    let mut out = Vec::new();
    // A message whose whole body is a message (`test_rfc822_body.js`): with
    // `mail.inline_attachments` on, the default, it is shown as the body and
    // listed too, and its own attachments follow.
    if is_message(&root.content_type) && !root.children.is_empty() {
        out.push(info(root, refs));
    }
    let root = read_through_message(root);
    if root.children.is_empty() {
        // `ProcessBodyAsAttachment`: a message that is one non-body part.
        if !is_body_type(&root.content_type) {
            out.push(info(root, refs));
        }
        return out;
    }
    collect(root, refs, &mut out);
    out
}

fn collect(container: &PartNode, refs: &CidRefs, out: &mut Vec<AttachmentInfo>) {
    let alternative = container.content_type == "multipart/alternative";
    for (index, child) in container.children.iter().enumerate() {
        if !is_candidate(child, index, alternative) {
            continue;
        }
        if child.content_type.starts_with("multipart/") && !is_apple_double(child) {
            collect(child, refs, out);
        } else if !hidden(child) {
            out.push(info(child, refs));
        }
    }
}
// ANCHOR_END: attachment_list

/// `BuildAttachmentList`: a part is a candidate when it isn't a body type,
/// isn't the first part (except among alternatives), or has a filename.
fn is_candidate(part: &PartNode, index: usize, in_alternative: bool) -> bool {
    !is_body_type(&part.content_type) || (index >= 1 && !in_alternative) || part.filename.is_some()
}

/// `NotifyEmittersOfAttachmentList`: a part that isn't marked `attachment`,
/// that the reader could show inline and that has no name of its own is
/// shown in place, not listed. A nested message always has a name.
fn hidden(part: &PartNode) -> bool {
    let ct = part.content_type.as_str();
    let inline_type = ct.starts_with("text/") || ct.starts_with("image/");
    part.disposition.as_deref() != Some("attachment") && inline_type && part.filename.is_none()
}

fn info(part: &PartNode, refs: &CidRefs) -> AttachmentInfo {
    let data = apple_double_data(part).unwrap_or(part);
    let referenced = part
        .content_id
        .as_deref()
        .is_some_and(|id| refs.contains(id));
    AttachmentInfo {
        part_id: part.id.clone(),
        file_name: display_name(data),
        content_type: data.content_type.clone(),
        size: data.decoded_size,
        content_id: part.content_id.clone(),
        is_inline: referenced && part.disposition.as_deref() != Some("attachment"),
    }
}

/// The part's own name; for a nested message without one, its subject plus
/// `.eml`, else `ForwardedMessage.eml`; otherwise `part-<id>.<ext>` with the
/// extension guessed from the type.
#[must_use]
pub fn display_name(part: &PartNode) -> String {
    if let Some(name) = part.filename.as_deref().filter(|n| !n.is_empty()) {
        return name.to_owned();
    }
    if is_message(&part.content_type) {
        return match part.subject.as_deref().filter(|s| !s.is_empty()) {
            Some(subject) => format!("{subject}.eml"),
            None => "ForwardedMessage.eml".to_owned(),
        };
    }
    let id = if part.id.as_str().is_empty() {
        "1"
    } else {
        part.id.as_str()
    };
    match mime_guess::get_mime_extensions_str(&part.content_type).and_then(|e| e.first()) {
        Some(ext) => format!("part-{id}.{ext}"),
        None => format!("part-{id}"),
    }
}

/// A top-level `message/rfc822` body is read through, as in `select_body`.
fn read_through_message(root: &PartNode) -> &PartNode {
    match root.children.first() {
        Some(body) if is_message(&root.content_type) => read_through_message(body),
        _ => root,
    }
}

/// An Apple double pair (resource fork, data fork) is one attachment.
fn is_apple_double(part: &PartNode) -> bool {
    part.content_type == "multipart/appledouble" && part.children.len() == 2
}

/// The data fork of an Apple double pair, which names the file.
fn apple_double_data(part: &PartNode) -> Option<&PartNode> {
    is_apple_double(part)
        .then(|| part.children.get(1))
        .flatten()
}

fn is_body_type(content_type: &str) -> bool {
    matches!(content_type, "text/plain" | "text/html" | "text/mdl")
}
