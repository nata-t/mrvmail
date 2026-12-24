//! Rewrites the few broken lines real servers send into what the codec
//! reads, before it sees them (decision 0009). It works on whole lines and
//! passes literal data through untouched, so a message body is never
//! changed.
//!
//! - a status with no text, `A1 OK` (Thunderbird's fake server, old
//!   servers): text added;
//! - pre-5.08 Zimbra's `UID 5MODSEQ (7)`: the space put back
//!   (`nsImapServerResponseParser.cpp` "GIANT HACK");
//! - `* XLIST`: read as `* LIST`, its attributes are the same;
//! - `* ID` with nothing after it (`test_imapIDNoParenGroup.js`): `* ID NIL`.

/// Feeds bytes through, line by line.
#[derive(Default)]
pub(crate) struct Rectifier {
    line: Vec<u8>,
    literal_left: usize,
}

impl Rectifier {
    /// The bytes ready for the codec: complete lines (rewritten if needed)
    /// and literal data. A partial line waits for the next read.
    pub(crate) fn feed(&mut self, mut input: &[u8]) -> Vec<u8> {
        let mut out = Vec::with_capacity(input.len() + 16);
        while !input.is_empty() {
            if self.literal_left > 0 {
                let take = self.literal_left.min(input.len());
                out.extend_from_slice(&input[..take]);
                self.literal_left -= take;
                input = &input[take..];
                continue;
            }
            let Some(end) = input.iter().position(|&b| b == b'\n') else {
                self.line.extend_from_slice(input);
                break;
            };
            self.line.extend_from_slice(&input[..=end]);
            input = &input[end + 1..];
            let line = std::mem::take(&mut self.line);
            self.literal_left = literal_length(&line);
            out.extend(rectify_line(line));
        }
        out
    }
}

/// The length of a literal announced at the end of a line: `{12}`, `{12+}`
/// or `~{12}` for literal8.
fn literal_length(line: &[u8]) -> usize {
    let body = line
        .strip_suffix(b"\r\n")
        .or_else(|| line.strip_suffix(b"\n"))
        .unwrap_or(line);
    let Some(inner) = body
        .strip_suffix(b"}")
        .and_then(|b| b.rsplit_once_byte(b'{'))
    else {
        return 0;
    };
    let digits = inner.strip_suffix(b"+").unwrap_or(inner);
    std::str::from_utf8(digits)
        .ok()
        .and_then(|d| d.parse().ok())
        .unwrap_or(0)
}

trait RsplitOnce {
    fn rsplit_once_byte(&self, byte: u8) -> Option<&[u8]>;
}

impl RsplitOnce for [u8] {
    /// What follows the last `byte`.
    fn rsplit_once_byte(&self, byte: u8) -> Option<&[u8]> {
        self.iter()
            .rposition(|&b| b == byte)
            .map(|at| &self[at + 1..])
    }
}

fn rectify_line(line: Vec<u8>) -> Vec<u8> {
    let Ok(text) = std::str::from_utf8(&line) else {
        return line;
    };
    let body = text.trim_end_matches(['\r', '\n']);
    let fixed = if let Some(rest) = body.strip_prefix("* XLIST ") {
        format!("* LIST {rest}")
    } else if body == "* ID" || body == "* ID " {
        "* ID NIL".to_owned()
    } else if is_bare_status(body) {
        format!("{} done", body.trim_end())
    } else if body.contains("MODSEQ (") && body.contains(" FETCH (") {
        zimbra_modseq(body)
    } else {
        return line;
    };
    format!("{fixed}\r\n").into_bytes()
}

/// `tag OK`, `* NO`, `A1 BAD` with no text after the status.
fn is_bare_status(body: &str) -> bool {
    let mut words = body.split_whitespace();
    let (Some(_tag), Some(status), None) = (words.next(), words.next(), words.next()) else {
        return false;
    };
    matches!(status.to_ascii_uppercase().as_str(), "OK" | "NO" | "BAD")
}

/// `UID 5MODSEQ (7)` → `UID 5 MODSEQ (7)`.
fn zimbra_modseq(body: &str) -> String {
    let mut out = String::with_capacity(body.len() + 1);
    let mut rest = body;
    while let Some(at) = rest.find("MODSEQ (") {
        let before = &rest[..at];
        out.push_str(before);
        if before.ends_with(|c: char| c.is_ascii_digit()) {
            out.push(' ');
        }
        out.push_str("MODSEQ (");
        rest = &rest[at + "MODSEQ (".len()..];
    }
    out.push_str(rest);
    out
}

#[cfg(test)]
#[path = "rectify_tests.rs"]
mod tests;
