use mail_parser::{Message, MessageParser, MessagePart};

use super::{PartId, PartNode};
use crate::text::decode_text_part;

/// One step down a part number: section `n` of a multipart, or the body of
/// a message part (`$`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Step {
    Section(usize),
    Body,
}

/// The transfer-decoded bytes of the part numbered `id`, found the way
/// `build_part_tree` numbers parts. `None` when no part has that number.
#[must_use]
pub fn decoded_part(message: &Message<'_>, id: &PartId) -> Option<Vec<u8>> {
    let steps = steps(id)?;
    walk(message.root().root_part(), &steps)
}

/// The text of a text part: its bytes decoded with its charset, in
/// Thunderbird's order (`decode_text_part`). `None` when `id` isn't in the
/// tree or the message.
#[must_use]
pub fn part_text(message: &Message<'_>, tree: &PartNode, id: &PartId) -> Option<String> {
    let node = tree.find(id)?;
    let bytes = decoded_part(message, id)?;
    Some(decode_text_part(
        &bytes,
        node.charset.as_deref(),
        &node.content_type,
    ))
}

fn walk(part: MessagePart<'_>, steps: &[Step]) -> Option<Vec<u8>> {
    let Some((step, rest)) = steps.split_first() else {
        return Some(part.decoded().into_owned());
    };
    match step {
        Step::Section(n) => walk(part.children().nth(n.checked_sub(1)?)?, rest),
        Step::Body => match part.nested() {
            Some(nested) => walk(nested.root_part(), rest),
            // `message/news` is parsed on demand, as in `build_part_tree`.
            None if part.is_content_type("message", "news") => {
                let bytes = part.decoded();
                let nested = MessageParser::new().parse(&bytes)?;
                walk(nested.root().root_part(), rest)
            }
            None => None,
        },
    }
}

/// `12$.3` becomes `[Section(12), Body, Section(3)]`.
fn steps(id: &PartId) -> Option<Vec<Step>> {
    let mut out = Vec::new();
    if id.as_str().is_empty() {
        return Some(out);
    }
    for segment in id.as_str().split('.') {
        let digits = segment.trim_end_matches('$');
        if !digits.is_empty() {
            out.push(Step::Section(digits.parse().ok()?));
        }
        out.extend(std::iter::repeat_n(
            Step::Body,
            segment.len() - digits.len(),
        ));
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn id(text: &str) -> PartId {
        PartId::parse(text).unwrap()
    }

    #[test]
    fn steps_follow_the_numbering() {
        use Step::{Body, Section};
        assert_eq!(steps(&id("")), Some(vec![]));
        assert_eq!(
            steps(&id("12$.3")),
            Some(vec![Section(12), Body, Section(3)])
        );
        assert_eq!(steps(&id("$$.1")), Some(vec![Body, Body, Section(1)]));
    }

    #[test]
    fn finds_nested_parts() {
        let raw = b"Content-Type: multipart/mixed; boundary=b\r\n\r\n--b\r\n\
                    Content-Type: text/plain\r\n\r\nfirst\r\n--b\r\n\
                    Content-Type: message/rfc822\r\n\r\nSubject: in\r\n\r\ninner\r\n--b--\r\n";
        let message = MessageParser::new().parse(raw).unwrap();
        assert_eq!(decoded_part(&message, &id("1")).unwrap(), b"first");
        assert_eq!(decoded_part(&message, &id("2$")).unwrap(), b"inner");
        assert_eq!(decoded_part(&message, &id("3")), None);
        assert_eq!(decoded_part(&message, &id("1$")), None);
    }
}
