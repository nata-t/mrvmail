/// How deep quotes may nest (`MAX_CITE_LEVEL` in `mimetext.h`).
const MAX_QUOTE_DEPTH: usize = 100;

/// One logical line of plain text: its quote depth, its text without the
/// `>` marks, and whether it belongs to the signature.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FlowedParagraph {
    pub quote_depth: usize,
    pub text: String,
    pub is_signature: bool,
}

/// One physical line, split into its parts.
struct Line<'a> {
    depth: usize,
    text: &'a str,
    /// Ends in a space: joins the next line (RFC 3676 soft break).
    soft: bool,
    /// The `-- ` signature separator, never flowed.
    sig_separator: bool,
}

// ANCHOR: unflow
/// Joins format=flowed text (RFC 3676) into paragraphs, the way Thunderbird's
/// `MimeInlineTextPlainFlowed_parse_line` (`mimetpfl.cpp`) reads lines:
/// quote marks are counted, one stuffed space is removed, a line ending in a
/// space continues on the next line (`delsp=yes` drops that space), `-- `
/// starts the signature, and a change of quote depth always ends a
/// paragraph ("quote-depth-wins").
#[must_use]
pub fn unflow(text: &str, delsp: bool) -> Vec<FlowedParagraph> {
    paragraphs(text, Some(delsp))
}

/// The same split for ordinary plain text: every line is its own
/// paragraph, but quotes and the signature are still recognized.
#[must_use]
pub fn fixed_lines(text: &str) -> Vec<FlowedParagraph> {
    paragraphs(text, None)
}

/// `flowed` is `None` for fixed text, else `Some(delsp)`.
fn paragraphs(text: &str, flowed: Option<bool>) -> Vec<FlowedParagraph> {
    let mut out: Vec<FlowedParagraph> = Vec::new();
    let mut joining = false;
    let mut in_signature = false;
    for raw in text.lines() {
        let line = split_line(raw);
        // The signature separator always starts its own paragraph.
        let continues = joining
            && !line.sig_separator
            && out.last().is_some_and(|p| p.quote_depth == line.depth);
        let soft = flowed.is_some() && line.soft && !line.sig_separator;
        let body = match flowed {
            Some(true) if soft => line.text.strip_suffix(' ').unwrap_or(line.text),
            _ => line.text,
        };
        in_signature |= line.sig_separator && line.depth == 0;
        match out.last_mut() {
            Some(last) if continues => last.text.push_str(body),
            _ => out.push(FlowedParagraph {
                quote_depth: line.depth,
                text: body.to_owned(),
                is_signature: in_signature && line.depth == 0,
            }),
        }
        joining = soft;
    }
    out
}
// ANCHOR_END: unflow

fn split_line(raw: &str) -> Line<'_> {
    // A space-stuffed line (RFC 3676 4.4) starts with one space; otherwise
    // the `>` marks come first, then maybe one stuffed space.
    let (depth, rest) = if let Some(stuffed) = raw.strip_prefix(' ') {
        (0, stuffed)
    } else {
        let rest = raw.trim_start_matches('>');
        let depth = raw.len() - rest.len();
        (depth, rest.strip_prefix(' ').unwrap_or(rest))
    };
    let sig_separator = rest == "-- ";
    Line {
        depth: depth.min(MAX_QUOTE_DEPTH),
        text: rest,
        // A line of quote marks and one space is empty, not flowed.
        soft: rest.ends_with(' ') && !rest.trim().is_empty(),
        sig_separator,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn texts(paragraphs: &[FlowedParagraph]) -> Vec<(usize, &str, bool)> {
        paragraphs
            .iter()
            .map(|p| (p.quote_depth, p.text.as_str(), p.is_signature))
            .collect()
    }

    #[test]
    fn soft_breaks_join_lines() {
        let text = "This is \r\nflowed.\r\nNext\r\n";
        assert_eq!(
            texts(&unflow(text, false)),
            [(0, "This is flowed.", false), (0, "Next", false)]
        );
        let delsp = "Wurst\r\nbrot \r\nund \r\nKäse\r\n";
        assert_eq!(
            texts(&unflow("Wurst \r\nbrot\r\n", true)),
            [(0, "Wurstbrot", false)]
        );
        assert_eq!(texts(&unflow(delsp, true))[1], (0, "brotundKäse", false));
    }

    #[test]
    fn quotes_and_stuffing() {
        let text = ">> deep \r\n>> still\r\n> shallow\r\n From me\r\n";
        assert_eq!(
            texts(&unflow(text, false)),
            [
                (2, "deep still", false),
                (1, "shallow", false),
                (0, "From me", false)
            ]
        );
    }

    #[test]
    fn quote_depth_wins_over_a_soft_break() {
        let text = "> quoted and flowed \r\nnot quoted\r\n";
        assert_eq!(
            texts(&unflow(text, false)),
            [(1, "quoted and flowed ", false), (0, "not quoted", false)]
        );
    }

    #[test]
    fn signature_separator_is_never_flowed() {
        let text = "Bye \r\n-- \r\nAna \r\nExample Inc.\r\n";
        assert_eq!(
            texts(&unflow(text, true)),
            [
                (0, "Bye", false),
                (0, "-- ", true),
                (0, "AnaExample Inc.", true)
            ]
        );
        // A quoted separator doesn't start our signature.
        assert!(
            unflow("> -- \r\n> Bob\r\n", false)
                .iter()
                .all(|p| !p.is_signature)
        );
    }

    #[test]
    fn fixed_text_keeps_every_line() {
        let text = "one \r\ntwo\r\n> quoted\r\n-- \r\nsig\r\n";
        assert_eq!(
            texts(&fixed_lines(text)),
            [
                (0, "one ", false),
                (0, "two", false),
                (1, "quoted", false),
                (0, "-- ", true),
                (0, "sig", true)
            ]
        );
    }
}
