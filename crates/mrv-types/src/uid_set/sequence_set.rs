//! The wire form of a [`UidSet`]: RFC 9051 §9 `sequence-set`, such as
//! `1:5,8,10:12`. Both directions, so a `VANISHED` reply parses into a set
//! and a set prints straight into `UID FETCH`.
use std::fmt::{self, Write};

use super::UidSet;

/// Why a `sequence-set` couldn't be read into a [`UidSet`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UidSetParseError {
    /// Nothing but whitespace.
    Empty,
    /// `*` means "the largest UID in the mailbox", which only the server
    /// knows; a set of known UIDs can't hold it.
    Star,
    /// A UID is `nz-number`: 0 is never valid.
    Zero,
    /// Not a decimal number, or beyond `u32`.
    NotANumber(String),
}

impl fmt::Display for UidSetParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Empty => f.write_str("empty sequence set"),
            Self::Star => f.write_str("'*' is not a known UID"),
            Self::Zero => f.write_str("UID 0 is not valid"),
            Self::NotANumber(text) => write!(f, "{text:?} is not a UID"),
        }
    }
}

impl std::error::Error for UidSetParseError {}

impl UidSet {
    // ANCHOR: parse_sequence_set
    /// Reads `1:5,8,10:12`. A range may be written high first (`5:1`),
    /// and items may overlap; the result is normalized.
    ///
    /// # Errors
    ///
    /// [`UidSetParseError`] for an empty string, `*`, `0`, or a non-number.
    pub fn parse_sequence_set(text: &str) -> Result<Self, UidSetParseError> {
        let text = text.trim();
        if text.is_empty() {
            return Err(UidSetParseError::Empty);
        }
        let mut set = Self::new();
        for item in text.split(',') {
            let (low, high) = parse_item(item)?;
            set.insert_range(low, high);
        }
        Ok(set)
    }
    // ANCHOR_END: parse_sequence_set

    /// The shortest `sequence-set` for this set: `1:5,8,10:12`. Empty for
    /// an empty set, which no IMAP command accepts; callers check first.
    #[must_use]
    pub fn to_sequence_set(&self) -> String {
        let mut text = String::new();
        for (index, &(low, high)) in self.ranges().iter().enumerate() {
            if index > 0 {
                text.push(',');
            }
            if low == high {
                write!(text, "{low}").ok();
            } else {
                write!(text, "{low}:{high}").ok();
            }
        }
        text
    }
}

impl fmt::Display for UidSet {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.to_sequence_set())
    }
}

/// One `seq-number` or `seq-range` item.
fn parse_item(item: &str) -> Result<(u32, u32), UidSetParseError> {
    let Some((low, high)) = item.split_once(':') else {
        let uid = parse_uid(item)?;
        return Ok((uid, uid));
    };
    Ok((parse_uid(low)?, parse_uid(high)?))
}

fn parse_uid(text: &str) -> Result<u32, UidSetParseError> {
    let text = text.trim();
    if text == "*" {
        return Err(UidSetParseError::Star);
    }
    let uid: u32 = text
        .parse()
        .map_err(|_| UidSetParseError::NotANumber(text.to_owned()))?;
    if uid == 0 {
        return Err(UidSetParseError::Zero);
    }
    Ok(uid)
}
