//! `BODYSTRUCTURE` reduced to what sync needs: which part is the text to
//! preview, which parts are attachments, and how big each is.

// ANCHOR: body_part
/// One node of a message's MIME tree, as `BODYSTRUCTURE` describes it.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct BodyPart {
    /// The IMAP section for `BODY[<part_id>]`: `1`, `2.1`; empty for the
    /// message itself when it isn't multipart.
    pub part_id: String,
    /// Lowercase `type/subtype`, such as `text/plain` or `multipart/mixed`.
    pub mime_type: String,
    pub charset: Option<String>,
    /// `Content-Transfer-Encoding` as sent, lowercase.
    pub encoding: Option<String>,
    /// The `name` parameter or the disposition's `filename`.
    pub filename: Option<String>,
    /// `attachment` or `inline`, lowercase, when a disposition was given.
    pub disposition: Option<String>,
    pub content_id: Option<String>,
    /// Encoded size in octets; `None` for multiparts.
    pub size: Option<u32>,
    pub children: Vec<BodyPart>,
}
// ANCHOR_END: body_part

impl BodyPart {
    #[must_use]
    pub fn is_multipart(&self) -> bool {
        self.mime_type.starts_with("multipart/")
    }

    /// Every leaf part, depth first, in message order.
    pub fn leaves(&self) -> impl Iterator<Item = &BodyPart> {
        let mut leaves = Vec::new();
        self.collect_leaves(&mut leaves);
        leaves.into_iter()
    }

    fn collect_leaves<'a>(&'a self, into: &mut Vec<&'a BodyPart>) {
        if self.children.is_empty() {
            into.push(self);
            return;
        }
        for child in &self.children {
            child.collect_leaves(into);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn part(id: &str, mime: &str, children: Vec<BodyPart>) -> BodyPart {
        BodyPart {
            part_id: id.into(),
            mime_type: mime.into(),
            children,
            ..BodyPart::default()
        }
    }

    #[test]
    fn leaves_come_in_message_order() {
        let alternative = part(
            "1",
            "multipart/alternative",
            vec![
                part("1.1", "text/plain", vec![]),
                part("1.2", "text/html", vec![]),
            ],
        );
        let mixed = part(
            "",
            "multipart/mixed",
            vec![alternative, part("2", "application/pdf", vec![])],
        );
        let ids: Vec<_> = mixed.leaves().map(|p| p.part_id.as_str()).collect();
        assert_eq!(ids, ["1.1", "1.2", "2"]);
        assert!(mixed.is_multipart());
        let plain = part("", "text/plain", vec![]);
        assert_eq!(plain.leaves().count(), 1);
    }
}
