//! What one IDLE round's events ask for (10.2.5): a sync of the watched
//! folder, of other folders the server named in NOTIFY `STATUS` lines, or
//! an end to NOTIFY after `NOTIFICATIONOVERFLOW` (RFC 5465 §5.8).
use mrv_imap::IdleEvent;

/// The work a round's events point to.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct NotifyHints {
    /// The watched folder changed.
    pub watched: bool,
    /// Other folders that changed, by server name, each once.
    pub elsewhere: Vec<String>,
    /// The server stopped sending NOTIFY events: poll again.
    pub overflow: bool,
}

// ANCHOR: notify_hints
/// Sorts `events` by where they point. A `STATUS` for the watched folder
/// itself counts as a change there.
#[must_use]
pub fn notify_hints(events: &[IdleEvent], watched: &str) -> NotifyHints {
    let mut hints = NotifyHints::default();
    for event in events {
        match event {
            IdleEvent::Status(name) if same_folder(name, watched) => hints.watched = true,
            IdleEvent::Status(name) => {
                if !hints.elsewhere.contains(name) {
                    hints.elsewhere.push(name.clone());
                }
            }
            IdleEvent::Exists(_)
            | IdleEvent::Expunge(_)
            | IdleEvent::Vanished(_)
            | IdleEvent::Fetch(_) => hints.watched = true,
            IdleEvent::Overflow => hints.overflow = true,
            IdleEvent::Bye | IdleEvent::Ignored => {}
        }
    }
    hints
}
// ANCHOR_END: notify_hints

/// Whether an event ends the wait: anything but noise.
#[must_use]
pub(crate) fn ends_wait(event: &IdleEvent) -> bool {
    !matches!(event, IdleEvent::Ignored)
}

fn same_folder(a: &str, b: &str) -> bool {
    a == b || (a.eq_ignore_ascii_case("INBOX") && b.eq_ignore_ascii_case("INBOX"))
}

#[cfg(test)]
mod tests {
    use mrv_types::UidSet;

    use super::*;

    #[test]
    fn notify_hints_sort_events_by_folder() {
        let events = [
            IdleEvent::Ignored,
            IdleEvent::Status("Work".into()),
            IdleEvent::Status("Lists/Rust".into()),
            IdleEvent::Status("Work".into()),
        ];
        let hints = notify_hints(&events, "INBOX");
        assert!(!hints.watched && !hints.overflow);
        assert_eq!(hints.elsewhere, ["Work", "Lists/Rust"]);
    }

    #[test]
    fn notify_hints_see_the_watched_folder_and_an_overflow() {
        let events = [
            IdleEvent::Vanished(UidSet::single(3)),
            IdleEvent::Status("inbox".into()),
            IdleEvent::Overflow,
        ];
        let hints = notify_hints(&events, "INBOX");
        assert!(hints.watched && hints.overflow && hints.elsewhere.is_empty());
        assert!(!notify_hints(&[IdleEvent::Ignored], "INBOX").watched);
    }
}
