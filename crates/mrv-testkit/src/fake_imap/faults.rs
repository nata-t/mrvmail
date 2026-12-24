//! Making the fake server misbehave on purpose: the quirks Thunderbird's
//! parser works around (`nsImapServerResponseParser.cpp`), hangs and drops.
//! A test arms a fault; the writer applies it to what the server sends.
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

/// One way the server can go wrong.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Fault {
    /// Close the connection once this many bytes have been sent.
    DropAfterBytes(usize),
    /// Wait this long before every write.
    Delay(Duration),
    /// Send the CR and the LF of each line in separate writes, so a reply
    /// arrives split across reads.
    SplitCrlf,
    /// Send the first half of a literal's data, then the rest.
    SplitLiteral,
    /// Answer the next command with `NO <text>` instead of running it.
    RespondNo(&'static str),
    /// Answer the next command with `BAD <text>` instead of running it.
    RespondBad(&'static str),
    /// Leave `[UIDNEXT n]` out of SELECT, as some servers do.
    OmitUidNext,
    /// List mailbox names with the delimiter on the end (`"Projects/"`),
    /// as `nsImapIncomingServer::PossibleImapMailbox` has seen.
    TrailingDelimiter,
    /// `UID 5MODSEQ (7)`: pre-5.08 Zimbra drops the space
    /// (`nsImapServerResponseParser::msg_fetch`).
    ZimbraUidModseq,
}

/// The faults armed on one server. Cloning shares them.
#[derive(Debug, Clone, Default)]
pub struct Faults {
    armed: Arc<Mutex<Vec<Fault>>>,
    sent: Arc<Mutex<usize>>,
}

impl Faults {
    /// Turns a fault on. `RespondNo` and `RespondBad` apply to one command;
    /// the others stay until [`Faults::clear`].
    pub fn arm(&self, fault: Fault) {
        self.lock().push(fault);
        if let Fault::DropAfterBytes(_) = fault {
            *self.sent.lock().unwrap_or_else(PoisonError::into_inner) = 0;
        }
    }

    /// Turns every fault off.
    pub fn clear(&self) {
        self.lock().clear();
    }

    #[must_use]
    pub fn has(&self, fault: Fault) -> bool {
        self.lock().contains(&fault)
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.lock().is_empty()
    }

    /// The canned reply for the next command, taking it out of the list.
    pub(crate) fn take_response(&self) -> Option<String> {
        let mut armed = self.lock();
        let at = armed
            .iter()
            .position(|f| matches!(f, Fault::RespondNo(_) | Fault::RespondBad(_)))?;
        Some(match armed.remove(at) {
            Fault::RespondNo(text) => format!("NO {text}"),
            Fault::RespondBad(text) => format!("BAD {text}"),
            _ => return None,
        })
    }

    pub(crate) fn delay(&self) -> Option<Duration> {
        self.lock().iter().find_map(|f| match f {
            Fault::Delay(wait) => Some(*wait),
            _ => None,
        })
    }

    /// Counts `bytes` as sent; `true` when the drop point is now passed.
    pub(crate) fn drops_after(&self, bytes: usize) -> bool {
        let Some(limit) = self.lock().iter().find_map(|f| match f {
            Fault::DropAfterBytes(limit) => Some(*limit),
            _ => None,
        }) else {
            return false;
        };
        let mut sent = self.sent.lock().unwrap_or_else(PoisonError::into_inner);
        *sent += bytes;
        *sent > limit
    }

    /// The text faults applied to one response line (without its CRLF).
    pub(crate) fn rewrite(&self, line: &[u8]) -> Vec<u8> {
        let mut text = String::from_utf8_lossy(line).into_owned();
        if self.has(Fault::TrailingDelimiter) {
            text = trailing_delimiter(&text);
        }
        if self.has(Fault::ZimbraUidModseq) {
            text = zimbra_uid_modseq(&text);
        }
        text.into_bytes()
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, Vec<Fault>> {
        self.armed.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// `* LIST (…) "/" "Projects"` → `* LIST (…) "/" "Projects/"`.
fn trailing_delimiter(line: &str) -> String {
    if !(line.starts_with("* LIST ") || line.starts_with("* LSUB ")) {
        return line.to_owned();
    }
    let Some((head, name)) = line.rsplit_once(" \"") else {
        return line.to_owned();
    };
    let Some(name) = name.strip_suffix('"') else {
        return line.to_owned();
    };
    let delimiter = head
        .strip_suffix('"')
        .and_then(|h| h.rsplit('"').next())
        .unwrap_or_default();
    if name.is_empty() || delimiter.is_empty() || name.ends_with(delimiter) {
        return line.to_owned();
    }
    format!("{head} \"{name}{delimiter}\"")
}

/// `UID 5 MODSEQ (7)` → `UID 5MODSEQ (7)` in FETCH lines.
fn zimbra_uid_modseq(line: &str) -> String {
    if !line.contains(" FETCH (") {
        return line.to_owned();
    }
    let Some(at) = line.find(" MODSEQ (") else {
        return line.to_owned();
    };
    let head = &line[..at];
    let digits = head.trim_end_matches(|c: char| c.is_ascii_digit());
    if digits.len() < head.len() && digits.ends_with("UID ") {
        return format!("{head}{}", &line[at + 1..]);
    }
    line.to_owned()
}

/// Where to cut a response so a literal's data arrives in two writes:
/// `{n}\r\n` plus half the data. `None` when there is no literal.
pub(crate) fn literal_split(bytes: &[u8]) -> Option<usize> {
    let open = bytes.iter().position(|&b| b == b'{')?;
    let close = open + bytes[open..].iter().position(|&b| b == b'}')?;
    let length: usize = std::str::from_utf8(&bytes[open + 1..close])
        .ok()?
        .parse()
        .ok()?;
    let data_start = close + 3;
    (length > 1 && data_start < bytes.len()).then_some(data_start + length / 2)
}

#[cfg(test)]
#[path = "faults_tests.rs"]
mod tests;
