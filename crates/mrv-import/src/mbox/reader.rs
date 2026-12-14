// Ported from Thunderbird's MboxParser
// (mailnews/base/src/MboxMsgInputStream.cpp), MPL-2.0.

use std::io::BufRead;

use super::envelope::parse_envelope;
use super::from_line::{LOOKAHEAD, is_from_line, is_really_from_line};
use super::lines::Lines;
use super::unescape::unescape_line;
use crate::ImportError;

/// One message from an mbox file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MboxMessage {
    /// The address on the `From ` separator line, if any.
    pub envelope_sender: Option<String>,
    /// The date on the separator line, in Unix seconds, if readable.
    pub envelope_date: Option<i64>,
    /// Byte offset of the separator line in the file.
    pub offset: u64,
    /// The message as it was before it went into the mbox.
    pub raw: Vec<u8>,
}

/// Reads messages one at a time from an mbox file. An empty file has no
/// messages; a file that doesn't start with `From ` is an error.
pub struct MboxReader<R> {
    lines: Lines<R>,
    started: bool,
    done: bool,
}

impl<R: BufRead> MboxReader<R> {
    pub fn new(inner: R) -> Self {
        Self {
            lines: Lines::new(inner),
            started: false,
            done: false,
        }
    }

    fn read_next(&mut self) -> Result<Option<MboxMessage>, ImportError> {
        let offset = self.lines.offset();
        let Some(separator) = self.lines.next_line()? else {
            return Ok(None);
        };
        if !self.started && !is_from_line(&separator) {
            return Err(ImportError::MboxMalformed);
        }
        self.started = true;
        let envelope = parse_envelope(&separator);
        let mut raw = Vec::new();
        if self.read_headers(&mut raw)? {
            self.read_body(&mut raw)?;
        }
        Ok(Some(MboxMessage {
            envelope_sender: envelope.sender,
            envelope_date: envelope.date,
            offset,
            raw,
        }))
    }

    /// Copies header lines up to and including the blank line. Returns
    /// whether a body may follow (false at the end of the file).
    fn read_headers(&mut self, raw: &mut Vec<u8>) -> Result<bool, ImportError> {
        while let Some(line) = self.lines.next_line()? {
            raw.extend_from_slice(&line);
            if is_blank(&line) {
                return Ok(true);
            }
        }
        Ok(false)
    }

    // ANCHOR: read_body
    /// Copies body lines until the next real separator or the end of the
    /// file. The blank line before a separator belongs to the mbox, not the
    /// message, and so does a blank line at the very end of the file.
    fn read_body(&mut self, raw: &mut Vec<u8>) -> Result<(), ImportError> {
        while let Some(line) = self.lines.next_line()? {
            if line.first() == Some(&b'>') {
                raw.extend_from_slice(unescape_line(&line));
            } else if is_blank(&line) {
                let ahead = self.lines.peek(LOOKAHEAD + 1)?;
                match ahead.split_first() {
                    None => return Ok(()),
                    Some((next, rest)) if is_really_from_line(next, rest) => return Ok(()),
                    Some(_) => raw.extend_from_slice(&line),
                }
            } else if is_from_line(&line) && is_really_from_line(&line, self.lines.peek(LOOKAHEAD)?)
            {
                self.lines.put_back(line);
                return Ok(());
            } else {
                raw.extend_from_slice(&line);
            }
        }
        Ok(())
    }
    // ANCHOR_END: read_body
}

impl<R: BufRead> Iterator for MboxReader<R> {
    type Item = Result<MboxMessage, ImportError>;

    fn next(&mut self) -> Option<Self::Item> {
        if self.done {
            return None;
        }
        let result = self.read_next().transpose();
        self.done = !matches!(result, Some(Ok(_)));
        result
    }
}

fn is_blank(line: &[u8]) -> bool {
    line == b"\n" || line == b"\r\n"
}
