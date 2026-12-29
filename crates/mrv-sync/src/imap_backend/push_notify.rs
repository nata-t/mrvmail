//! NOTIFY on the IDLE connection (10.2.5): set once per connection when the
//! server has it, so changes in other folders arrive as `* STATUS` while
//! the Inbox idles. A refusal or an overflow turns it off for that
//! connection, and the account is polled as before.
use mrv_imap::{CapabilityFlags, ImapConnection, ImapError, NotifySpec, notify_set};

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
/// Turns NOTIFY on for a connection that hasn't tried yet.
///
/// # Errors
///
/// Connection errors; a `NO` or `BAD` only turns it off.
pub(crate) async fn ensure_notify(
    conn: &mut ImapConnection,
    mode: NotifyMode,
) -> Result<NotifyMode, ImapError> {
    if mode != NotifyMode::Unset {
        return Ok(mode);
    }
    if !conn.capabilities().has(CapabilityFlags::NOTIFY) {
        return Ok(NotifyMode::Off);
    }
    match notify_set(conn, &NotifySpec::default()).await {
        Ok(()) => Ok(NotifyMode::On),
        Err(ImapError::No { text } | ImapError::Bad { text }) => {
            tracing::info!(%text, "the server refused NOTIFY; polling the other folders");
            Ok(NotifyMode::Off)
        }
        Err(error) => Err(error),
    }
}
// ANCHOR_END: ensure_notify
