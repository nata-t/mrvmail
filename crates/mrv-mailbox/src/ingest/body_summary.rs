use mail_parser::{Message, MessageParser};
use mrv_mime::{
    AttachmentInfo, BodyChoice, CidRefs, PartNode, attachment_list, build_part_tree, fixed_lines,
    part_text, select_body,
};
use mrv_store::{BodySummaryRow, NewAttachment};

/// How long a snippet may be, in characters.
pub const SNIPPET_CHARS: usize = 200;

// ANCHOR: body_summary
/// What the message list and the reader need from a body, computed once at
/// ingest: the snippet (the first 200 characters of the body text without
/// quotes or signature, whitespace collapsed), the attachment rows, and
/// whether any attachment is listed (not just shown inline).
#[must_use]
pub fn body_summary(raw: &[u8]) -> BodySummaryRow {
    let Some(message) = MessageParser::new().parse(raw) else {
        return BodySummaryRow::default();
    };
    let tree = build_part_tree(&message);
    let html = match select_body(&tree, false) {
        BodyChoice::Html(id) => part_text(&message, &tree, &id),
        _ => None,
    };
    let refs = CidRefs::from_html(html.as_deref().unwrap_or_default());
    let attachments = attachment_list(&tree, &refs);
    BodySummaryRow {
        snippet: snippet(&message, &tree, html.as_deref()),
        has_attachments: attachments.iter().any(|a| !a.is_inline),
        attachments: attachments.into_iter().map(row).collect(),
    }
}
// ANCHOR_END: body_summary

/// The snippet comes from the plain-text body when there is one, as it
/// reads better than text pulled out of HTML.
fn snippet(message: &Message<'_>, tree: &PartNode, html: Option<&str>) -> String {
    let text = match select_body(tree, true) {
        BodyChoice::Plain(id) => part_text(message, tree, &id).unwrap_or_default(),
        BodyChoice::Html(_) => html.map_or_default(mail_parser::html_to_text),
        BodyChoice::None => String::new(),
    };
    snippet_of(&text)
}

/// Unquoted, unsigned lines, joined with single spaces and cut to length.
#[must_use]
pub fn snippet_of(text: &str) -> String {
    let mut out = String::new();
    let lines = fixed_lines(text);
    let words = lines
        .iter()
        .filter(|line| line.quote_depth == 0 && !line.is_signature)
        .flat_map(|line| line.text.split_whitespace());
    for word in words {
        if !out.is_empty() {
            out.push(' ');
        }
        out.push_str(word);
        if out.chars().count() >= SNIPPET_CHARS {
            break;
        }
    }
    out.chars().take(SNIPPET_CHARS).collect()
}

fn row(a: AttachmentInfo) -> NewAttachment {
    NewAttachment {
        part_id: a.part_id.to_string(),
        filename: Some(a.file_name),
        mime_type: a.content_type,
        size: Some(a.size),
        content_id: a.content_id,
        is_inline: a.is_inline,
    }
}
