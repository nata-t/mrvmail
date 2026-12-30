//! `NOTIFY SET` (RFC 5465 §5): which events the server sends, for which
//! mailboxes.
use crate::idle::from_data;
use crate::{IdleEvent, ImapConnection, ImapError};

// ANCHOR: notify_spec
/// The events asked for: everything in the selected mailbox, and new or
/// expunged messages in every personal mailbox (§5.4).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NotifySpec {
    pub selected: &'static str,
    pub personal: &'static str,
}

impl Default for NotifySpec {
    fn default() -> Self {
        Self {
            selected: "MessageNew (UID FLAGS) MessageExpunge FlagChange",
            personal: "MessageNew MessageExpunge",
        }
    }
}
// ANCHOR_END: notify_spec

impl NotifySpec {
    /// The command text after the tag.
    #[must_use]
    pub fn command(&self) -> String {
        format!(
            "NOTIFY SET (selected ({})) (personal ({}))",
            self.selected, self.personal
        )
    }
}

// ANCHOR: notify_set
/// Sends `NOTIFY SET`. From then on the server may send `* STATUS` for
/// other mailboxes at any time, and `* OK [NOTIFICATIONOVERFLOW]` when it
/// gives up (§5.8). Returns the changes the reply itself carried: Dovecot
/// sends the selected mailbox's held-back `* n EXISTS` here, and a caller
/// that dropped it would IDLE past mail that already arrived.
///
/// # Errors
///
/// [`ImapError::No`] or [`ImapError::Bad`] when the server refuses it: the
/// caller polls instead. Connection errors as they happen.
pub async fn notify_set(
    conn: &mut ImapConnection,
    spec: &NotifySpec,
) -> Result<Vec<IdleEvent>, ImapError> {
    let completed = conn.execute_raw(&spec.command()).await?.into_ok()?;
    let events = completed.data.iter().map(from_data);
    Ok(events.filter(|e| *e != IdleEvent::Ignored).collect())
}
// ANCHOR_END: notify_set

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_default_spec_is_the_plans_command() {
        assert_eq!(
            NotifySpec::default().command(),
            "NOTIFY SET (selected (MessageNew (UID FLAGS) MessageExpunge FlagChange)) \
             (personal (MessageNew MessageExpunge))"
        );
    }
}

#[cfg(test)]
#[path = "notify_set_tests.rs"]
mod reply_tests;
