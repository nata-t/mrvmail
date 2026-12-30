//! NOTIFY on the IDLE connection (10.2.5): set once per connection when the
//! server has it, so changes in other folders arrive as `* STATUS` while
//! the Inbox idles. A refusal or an overflow turns it off for that
//! connection, and the account is polled as before.
use mrv_imap::{CapabilityFlags, IdleEvent, ImapConnection, ImapError, NotifySpec, notify_set};

/// NOTIFY on one connection.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) enum NotifyMode {
    /// Not tried yet.
    #[default]
    Unset,
    On,
    /// Not offered, refused, or overflowed: poll instead.
    Off,
}

// ANCHOR: ensure_notify
/// Turns NOTIFY on for a connection that hasn't tried yet, with the changes
/// the server reported in its reply (see `notify_set`).
///
/// # Errors
///
/// Connection errors; a `NO` or `BAD` only turns it off.
pub(crate) async fn ensure_notify(
    conn: &mut ImapConnection,
    mode: NotifyMode,
) -> Result<(NotifyMode, Vec<IdleEvent>), ImapError> {
    if mode != NotifyMode::Unset {
        return Ok((mode, Vec::new()));
    }
    if !conn.capabilities().has(CapabilityFlags::NOTIFY) {
        return Ok((NotifyMode::Off, Vec::new()));
    }
    match notify_set(conn, &NotifySpec::default()).await {
        Ok(events) => Ok((NotifyMode::On, events)),
        Err(ImapError::No { text } | ImapError::Bad { text }) => {
            tracing::info!(%text, "the server refused NOTIFY; polling the other folders");
            Ok((NotifyMode::Off, Vec::new()))
        }
        Err(error) => Err(error),
    }
}
// ANCHOR_END: ensure_notify
