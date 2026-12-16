use mail_parser::{Message, MessageParser, MessagePart};

use super::PartId;

/// How deep the tree goes. Thunderbird stops building MIME containers past
/// 64 levels in both parsers (`kMaxAcceptedMimePartDepth` in `mimei.cpp`,
/// `MAX_NESTING_DEPTH` in `jsmime.mjs`); deeper parts become leaves.
pub const MAX_PART_DEPTH: usize = 64;

/// One MIME part, with what the reader needs to choose the body and list
/// attachments. Text fields are as the headers give them, decoded.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PartNode {
    pub id: PartId,
    /// `type/subtype`, lowercase. A part without a Content-Type is
    /// `text/plain` (or `message/rfc822` where the parser read a message).
    pub content_type: String,
    /// The Content-Type `charset` parameter, as written.
    pub charset: Option<String>,
    /// For `format=flowed` text (RFC 3676), whether `delsp=yes`; `None` for
    /// fixed text.
    pub flowed: Option<bool>,
    /// The Content-Disposition value, lowercase (`inline`, `attachment`).
    pub disposition: Option<String>,
    /// The Content-Disposition `filename`, else the Content-Type `name`.
    pub filename: Option<String>,
    /// The Content-ID, without angle brackets.
    pub content_id: Option<String>,
    /// The `start` parameter of a `multipart/related` (RFC 2387), without
    /// angle brackets: the Content-ID of its root part.
    pub start: Option<String>,
    /// For a `message/rfc822` part, the Subject of the message it holds
    /// (decoded); it names the attachment when the part has no filename.
    pub subject: Option<String>,
    /// Size of the body after the transfer encoding is undone.
    pub decoded_size: u64,
    /// Multipart sections, or the one `$` body of a `message/rfc822` part.
    pub children: Vec<PartNode>,
}

impl PartNode {
    /// The part numbered `id` in this tree.
    #[must_use]
    pub fn find(&self, id: &PartId) -> Option<&PartNode> {
        if &self.id == id {
            return Some(self);
        }
        self.children.iter().find_map(|child| child.find(id))
    }
}

// ANCHOR: build_part_tree
/// The part tree of `message`, numbered the way jsmime numbers it. The
/// root is the outermost message (`""`). A `message/rfc822` part has one
/// child, its message body (`1$`), whose sections continue below it
/// (`1$.1`).
#[must_use]
pub fn build_part_tree(message: &Message<'_>) -> PartNode {
    node(message.root().root_part(), PartId::root(), 0)
}

fn node(part: MessagePart<'_>, id: PartId, depth: usize) -> PartNode {
    let children = if depth < MAX_PART_DEPTH {
        children(part, &id, depth + 1)
    } else {
        Vec::new()
    };
    PartNode {
        content_type: content_type(part),
        charset: part
            .content_type()
            .and_then(|ct| ct.attribute("charset"))
            .map(str::to_owned),
        flowed: flowed(part),
        disposition: part
            .content_disposition()
            .map(|cd| cd.ctype().to_ascii_lowercase()),
        filename: part.attachment_name().map(str::to_owned),
        content_id: part.content_id().map(str::to_owned),
        start: part
            .content_type()
            .and_then(|ct| ct.attribute("start"))
            .map(strip_angle_brackets),
        subject: part
            .nested()
            .and_then(|nested| nested.subject().map(str::to_owned)),
        decoded_size: u64::try_from(part.decoded_len()).unwrap_or(u64::MAX),
        id,
        children,
    }
}

fn children(part: MessagePart<'_>, id: &PartId, depth: usize) -> Vec<PartNode> {
    if let Some(nested) = part.nested() {
        return vec![node(nested.root_part(), id.rfc822_body(), depth)];
    }
    if part.is_content_type("message", "news") {
        return news_body(part, id, depth);
    }
    part.children()
        .enumerate()
        .map(|(i, child)| node(child, id.child(i + 1), depth))
        .collect()
}
// ANCHOR_END: build_part_tree

/// libmime reads `message/news` as a message, like `message/rfc822`
/// (`mimei.cpp`); `mail-parser` leaves it a leaf, so its body is parsed here.
fn news_body(part: MessagePart<'_>, id: &PartId, depth: usize) -> Vec<PartNode> {
    let bytes = part.decoded();
    MessageParser::new()
        .parse(&bytes)
        .map(|nested| node(nested.root().root_part(), id.rfc822_body(), depth))
        .into_iter()
        .collect()
}

/// `Some(delsp)` for a `format=flowed` part.
fn flowed(part: MessagePart<'_>) -> Option<bool> {
    let ct = part.content_type()?;
    let is = |name, value: &str| {
        ct.attribute(name)
            .is_some_and(|v| v.eq_ignore_ascii_case(value))
    };
    is("format", "flowed").then(|| is("delsp", "yes"))
}

/// `<a@b>` becomes `a@b`, as `MimeThisIsStartPart` does (`mimemrel.cpp`).
fn strip_angle_brackets(value: &str) -> String {
    let value = value.strip_prefix('<').unwrap_or(value);
    value.strip_suffix('>').unwrap_or(value).to_owned()
}

/// The type in lowercase. Like `mime_create` (`mimei.cpp`, bug 659355), a
/// type such as `=?windows-1252?q?application/pdf` keeps only what follows
/// the last `?`.
fn content_type(part: MessagePart<'_>) -> String {
    match part.content_type() {
        Some(ct) => {
            let full = match ct.subtype() {
                Some(sub) => format!("{}/{}", ct.ctype(), sub),
                None => ct.ctype().to_owned(),
            };
            let tail = full.rsplit('?').next().unwrap_or(&full);
            tail.to_ascii_lowercase()
        }
        None if part.is_message() => "message/rfc822".to_owned(),
        None => "text/plain".to_owned(),
    }
}
