//! How long the server may stay silent: inactivity limits, time since the
//! last byte read or written, as `nsImapProtocol::LoadImapUrlInternal` sets
//! them on the socket (`mailnews.tcptimeout`).
use std::time::Duration;

use imap_next::imap_types::command::CommandBody;
use imap_next::imap_types::sequence::{SeqOrUid, Sequence, SequenceSet};

/// Dial, TLS and the greeting: `mailnews.tcptimeout` + 60 s.
pub(crate) const CONNECT: Duration = Duration::from_secs(160);
/// Any command: `mailnews.tcptimeout`.
pub(crate) const COMMAND: Duration = Duration::from_secs(100);
/// APPEND gets a fifth of it, because it should answer at once
/// (`gAppendTimeout`).
pub(crate) const APPEND: Duration = Duration::from_secs(20);

/// COPY or MOVE of more than this many messages gets longer.
const LARGE_COPY: u64 = 2400;

/// The limit while `body` runs.
pub(crate) fn for_command(body: &CommandBody<'_>) -> Duration {
    match body {
        CommandBody::Append { .. } => APPEND,
        CommandBody::Copy { sequence_set, .. } | CommandBody::Move { sequence_set, .. } => {
            copy(sequence_set)
        }
        _ => COMMAND,
    }
}

/// 40 messages a second for a large copy (`CountMessagesInIdString`); a
/// set with `*` can't be counted and keeps the default.
fn copy(set: &SequenceSet) -> Duration {
    let count = message_count(set).unwrap_or(0);
    if count <= LARGE_COPY {
        return COMMAND;
    }
    COMMAND.max(Duration::from_secs(count / 40))
}

fn message_count(set: &SequenceSet) -> Option<u64> {
    let value = |bound: &SeqOrUid| match bound {
        SeqOrUid::Value(n) => Some(u64::from(n.get())),
        SeqOrUid::Asterisk => None,
    };
    set.0.as_ref().iter().try_fold(0, |total, sequence| {
        let size = match sequence {
            Sequence::Single(single) => value(single).map(|_| 1)?,
            Sequence::Range(from, to) => value(from)?.abs_diff(value(to)?) + 1,
        };
        Some(total + size)
    })
}

#[cfg(test)]
#[path = "timeouts_tests.rs"]
mod scenario_tests;

#[cfg(test)]
mod tests {
    use imap_next::imap_types::mailbox::Mailbox;

    use super::*;

    fn copy_of(set: &str) -> CommandBody<'static> {
        CommandBody::Copy {
            sequence_set: set.try_into().unwrap(),
            mailbox: Mailbox::Inbox,
            uid: true,
        }
    }

    #[test]
    fn each_command_gets_thunderbirds_limit() {
        assert_eq!(for_command(&CommandBody::Noop), COMMAND);
        assert_eq!(for_command(&copy_of("1:2400")), COMMAND);
        // 8000 messages at 40 a second: 200 s.
        assert_eq!(
            for_command(&copy_of("1:4000,5001:9000")),
            Duration::from_secs(200)
        );
        assert_eq!(for_command(&copy_of("1:*")), COMMAND);
    }
}
