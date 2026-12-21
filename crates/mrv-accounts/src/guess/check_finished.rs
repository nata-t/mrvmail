use mrv_types::Protocol;

use super::HostTry;

/// Where one try stands while the detector runs.
#[derive(Debug)]
pub(crate) enum Outcome<T> {
    /// Not started or still running (`kNotTried`, `kOngoing`).
    Pending,
    Failed,
    Found(T),
}

// ANCHOR: check_finished
/// The winner, once it is certain (`_checkFinished`): walking the tries in
/// preference order, a success counts only if no earlier try is still
/// pending. SMTP stops at the first such success. Incoming waits for a
/// success of another protocol, the alternative, or for every try to end.
/// Returns the indexes of the best try and the alternative.
pub(crate) fn check_finished<T>(
    tries: &[HostTry],
    outcomes: &[Outcome<T>],
) -> Option<(usize, Option<usize>)> {
    let mut unfinished = false;
    let mut best: Option<usize> = None;
    for (index, outcome) in outcomes.iter().enumerate() {
        if matches!(outcome, Outcome::Pending) {
            unfinished = true;
        }
        if unfinished || !matches!(outcome, Outcome::Found(_)) {
            continue;
        }
        let Some(first) = best else {
            best = Some(index);
            if tries[index].protocol == Protocol::Smtp {
                break;
            }
            continue;
        };
        if tries[first].protocol != tries[index].protocol {
            return Some((first, Some(index)));
        }
    }
    best.filter(|_| !unfinished).map(|first| (first, None))
}
// ANCHOR_END: check_finished

#[cfg(test)]
mod tests {
    use mrv_types::Security;

    use super::Outcome::{Failed, Found, Pending};
    use super::*;

    fn tries(protocol: Protocol, count: usize) -> Vec<HostTry> {
        (0..count)
            .map(|_| HostTry::new(protocol, Security::Tls, 993))
            .collect()
    }

    #[test]
    fn a_pending_better_try_blocks_a_success() {
        let outcomes = [Pending, Found(()), Failed];
        assert_eq!(check_finished(&tries(Protocol::Smtp, 3), &outcomes), None);
        let outcomes = [Failed, Found(()), Pending];
        assert_eq!(
            check_finished(&tries(Protocol::Smtp, 3), &outcomes),
            Some((1, None))
        );
    }

    #[test]
    fn incoming_waits_for_the_rest_without_another_protocol() {
        let outcomes = [Failed, Found(()), Pending];
        assert_eq!(check_finished(&tries(Protocol::Imap, 3), &outcomes), None);
        let outcomes = [Failed, Found(()), Found(())];
        assert_eq!(
            check_finished(&tries(Protocol::Imap, 3), &outcomes),
            Some((1, None))
        );
    }

    // POP3 alternatives (Phase 20) come through this branch.
    #[test]
    fn a_success_of_another_protocol_is_the_alternative() {
        let mut mixed = tries(Protocol::Imap, 3);
        mixed[1].protocol = Protocol::Smtp;
        let outcomes = [Found(()), Found(()), Pending];
        assert_eq!(check_finished(&mixed, &outcomes), Some((0, Some(1))));
    }

    #[test]
    fn nothing_is_found_when_all_failed() {
        let outcomes: [Outcome<()>; 2] = [Failed, Failed];
        assert_eq!(check_finished(&tries(Protocol::Imap, 2), &outcomes), None);
    }
}
