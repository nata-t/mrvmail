//! SEARCH (RFC 3501 §6.4.4), for the keys the client and the tests use.
use std::io;

use imap_codec::imap_types::command::CommandBody;
use imap_codec::imap_types::core::AString;
use imap_codec::imap_types::search::SearchKey;
use jiff::civil::Date;
use jiff::tz::TimeZone;

use super::mailbox_cmds::Reply;
use super::sections::{header_fields, text};
use super::seqset::{resolve, seq};
use super::session::{Flow, SessionCtx};
use crate::fake_imap::model::{FakeMailbox, FakeMessage};

impl SessionCtx {
    /// Runs `body` if it's SEARCH; `None` otherwise.
    pub(crate) async fn search_command(
        &mut self,
        tag: &str,
        body: &CommandBody<'static>,
    ) -> io::Result<Option<Flow>> {
        let CommandBody::Search { criteria, uid, .. } = body else {
            return Ok(None);
        };
        let Some((name, _)) = self.selected() else {
            return Ok(None);
        };
        let found = self.daemon(|daemon| {
            let mailbox = daemon.mailbox(&name)?;
            let hits = (0..mailbox.messages.len())
                .filter(|&index| {
                    criteria
                        .as_ref()
                        .iter()
                        .all(|key| matches(key, mailbox, index))
                })
                .map(|index| {
                    if *uid {
                        mailbox.messages[index].uid
                    } else {
                        seq(index)
                    }
                });
            Some(hits.map(|n| n.to_string()).collect::<Vec<_>>())
        });
        let reply = match found {
            None => Reply::tagged("NO mailbox no longer exists"),
            Some(hits) => {
                let line = format!("* SEARCH {}", hits.join(" ")).trim_end().to_owned();
                Reply::lines(vec![line, "OK SEARCH completed".to_owned()])
            }
        };
        self.reply(tag, reply).await?;
        Ok(Some(Flow::Continue))
    }
}

fn matches(key: &SearchKey<'_>, mailbox: &FakeMailbox, index: usize) -> bool {
    let message = &mailbox.messages[index];
    match key {
        SearchKey::All => true,
        SearchKey::SequenceSet(set) => resolve(mailbox, set, false).contains(&index),
        SearchKey::Uid(set) => resolve(mailbox, set, true).contains(&index),
        SearchKey::Not(inner) => !matches(inner, mailbox, index),
        SearchKey::Or(left, right) => {
            matches(left, mailbox, index) || matches(right, mailbox, index)
        }
        SearchKey::And(keys) => keys.as_ref().iter().all(|k| matches(k, mailbox, index)),
        _ => flag_key(key, message)
            .or_else(|| content_key(key, message))
            .unwrap_or(false),
    }
}

fn flag_key(key: &SearchKey<'_>, message: &FakeMessage) -> Option<bool> {
    let (flag, wanted) = match key {
        SearchKey::Seen => ("\\Seen", true),
        SearchKey::Unseen => ("\\Seen", false),
        SearchKey::Deleted => ("\\Deleted", true),
        SearchKey::Undeleted => ("\\Deleted", false),
        SearchKey::Flagged => ("\\Flagged", true),
        SearchKey::Unflagged => ("\\Flagged", false),
        SearchKey::Answered => ("\\Answered", true),
        SearchKey::Unanswered => ("\\Answered", false),
        SearchKey::Draft => ("\\Draft", true),
        SearchKey::Undraft => ("\\Draft", false),
        SearchKey::Keyword(word) => return Some(message.has_flag(word.as_ref())),
        SearchKey::Unkeyword(word) => return Some(!message.has_flag(word.as_ref())),
        _ => return None,
    };
    Some(message.has_flag(flag) == wanted)
}

fn content_key(key: &SearchKey<'_>, message: &FakeMessage) -> Option<bool> {
    let header = |name: &str, value: &AString<'_>| {
        contains(
            &header_fields(&message.raw, &[name.to_owned()], true),
            value,
        )
    };
    Some(match key {
        SearchKey::Header(name, value) => header(&String::from_utf8_lossy(name.as_ref()), value),
        SearchKey::Subject(value) => header("Subject", value),
        SearchKey::From(value) => header("From", value),
        SearchKey::To(value) => header("To", value),
        SearchKey::Cc(value) => header("Cc", value),
        SearchKey::Bcc(value) => header("Bcc", value),
        SearchKey::Body(value) => contains(text(&message.raw), value),
        SearchKey::Text(value) => contains(&message.raw, value),
        SearchKey::Larger(size) => message.size() > usize::try_from(*size).unwrap_or(usize::MAX),
        SearchKey::Smaller(size) => message.size() < usize::try_from(*size).unwrap_or(0),
        SearchKey::Since(date) => internal_day(message) >= day(date.as_ref())?,
        SearchKey::Before(date) => internal_day(message) < day(date.as_ref())?,
        SearchKey::On(date) => internal_day(message) == day(date.as_ref())?,
        _ => return None,
    })
}

/// Case-insensitive substring search, as RFC 3501 §6.4.4 asks.
fn contains(haystack: &[u8], needle: &AString<'_>) -> bool {
    let needle = needle.as_ref().to_ascii_lowercase();
    needle.is_empty()
        || haystack
            .to_ascii_lowercase()
            .windows(needle.len())
            .any(|w| w == needle)
}

/// SINCE, BEFORE and ON compare dates only, here in UTC.
fn internal_day(message: &FakeMessage) -> Date {
    message
        .internal_date
        .to_zoned_datetime(TimeZone::UTC)
        .date()
}

fn day(date: &impl ToString) -> Option<Date> {
    date.to_string().parse().ok()
}
