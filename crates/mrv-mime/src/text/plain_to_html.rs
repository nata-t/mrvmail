use linkify::{LinkFinder, LinkKind};

use super::flowed::FlowedParagraph;

// ANCHOR: plain_to_html
/// Renders plain-text paragraphs as HTML for the reader: text is escaped,
/// http, https and mailto links and bare addresses become links, quote
/// levels become nested `<blockquote type="cite">`, and the signature sits
/// in `<div class="mrv-sig">`. Each line ends in `<br>`. Trailing empty
/// lines are dropped (`mail.body_sanitize_trailing_blank_lines`); empty
/// lines inside the text stay.
#[must_use]
pub fn plain_to_html(paragraphs: &[FlowedParagraph]) -> String {
    let kept = paragraphs.len() - trailing_blank_count(paragraphs);
    let mut out = String::new();
    let mut depth = 0;
    let mut in_signature = false;
    for paragraph in paragraphs.iter().take(kept) {
        change_depth(&mut out, depth, paragraph.quote_depth);
        depth = paragraph.quote_depth;
        if paragraph.is_signature && !in_signature {
            out.push_str("<div class=\"mrv-sig\">");
            in_signature = true;
        }
        push_linkified(&mut out, &paragraph.text);
        out.push_str("<br>");
    }
    change_depth(&mut out, depth, 0);
    if in_signature {
        out.push_str("</div>");
    }
    out
}
// ANCHOR_END: plain_to_html

/// Empty, unquoted lines at the end, outside the signature.
fn trailing_blank_count(paragraphs: &[FlowedParagraph]) -> usize {
    paragraphs
        .iter()
        .rev()
        .take_while(|p| p.quote_depth == 0 && !p.is_signature && p.text.trim().is_empty())
        .count()
}

fn change_depth(out: &mut String, from: usize, to: usize) {
    for _ in to..from {
        out.push_str("</blockquote>");
    }
    for _ in from..to {
        out.push_str("<blockquote type=\"cite\">");
    }
}

fn push_linkified(out: &mut String, text: &str) {
    let mut finder = LinkFinder::new();
    finder.kinds(&[LinkKind::Url, LinkKind::Email]);
    let mut last = 0;
    for link in finder.links(text) {
        let Some(href) = href(link.as_str(), link.kind()) else {
            continue;
        };
        push_escaped(out, text.get(last..link.start()).unwrap_or_default());
        out.push_str("<a href=\"");
        push_escaped(out, &href);
        out.push_str("\">");
        push_escaped(out, link.as_str());
        out.push_str("</a>");
        last = link.end();
    }
    push_escaped(out, text.get(last..).unwrap_or_default());
}

/// Only http, https and mailto links; a bare address gets `mailto:`.
fn href(found: &str, kind: &LinkKind) -> Option<String> {
    let lower = found.to_ascii_lowercase();
    match kind {
        LinkKind::Email => Some(format!("mailto:{found}")),
        _ if ["http://", "https://", "mailto:"]
            .iter()
            .any(|s| lower.starts_with(s)) =>
        {
            Some(found.to_owned())
        }
        _ => None,
    }
}

fn push_escaped(out: &mut String, text: &str) {
    for c in text.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            _ => out.push(c),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::plain_to_html;
    use crate::text::{fixed_lines, unflow};

    #[test]
    fn escapes_and_links() {
        let html = plain_to_html(&fixed_lines(
            "<b>&</b> see https://a.example/x?y=1&z ana@b.example ftp://c.example",
        ));
        assert_eq!(
            html,
            "&lt;b&gt;&amp;&lt;/b&gt; see <a href=\"https://a.example/x?y=1&amp;z\">https://a.example/x?y=1&amp;z</a> \
             <a href=\"mailto:ana@b.example\">ana@b.example</a> ftp://c.example<br>"
        );
    }

    #[test]
    fn quotes_nest_and_close() {
        let html = plain_to_html(&unflow("hi\r\n> a\r\n>> b\r\nbye\r\n", false));
        assert_eq!(
            html,
            "hi<br><blockquote type=\"cite\">a<br><blockquote type=\"cite\">b<br>\
             </blockquote></blockquote>bye<br>"
        );
    }

    #[test]
    fn signature_is_wrapped() {
        let html = plain_to_html(&fixed_lines("Thanks\r\n-- \r\nAna\r\n"));
        assert_eq!(
            html,
            "Thanks<br><div class=\"mrv-sig\">-- <br>Ana<br></div>"
        );
    }
}
