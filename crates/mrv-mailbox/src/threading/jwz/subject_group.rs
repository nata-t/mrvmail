use super::JwzMessage;

// ANCHOR: group_by_subject
/// Subject threading, used only when strict threading is off. A thread whose
/// top message had a reply prefix (any message when `without_re`) joins the
/// first thread with the same subject key, as Thunderbird's `ThreadNewHdr`
/// does through `GetThreadForSubject`. The joining thread keeps no root of
/// its own; the first thread's root stays.
#[must_use]
pub fn group_by_subject(
    threads: Vec<(Option<usize>, Vec<usize>)>,
    messages: &[JwzMessage],
    without_re: bool,
) -> Vec<(Option<usize>, Vec<usize>)> {
    let mut out: Vec<(Option<usize>, Vec<usize>)> = Vec::new();
    for (root, members) in ordered(threads) {
        let top = root.unwrap_or(members[0]);
        let subject = &messages[top].subject_key;
        let joins = without_re || messages[top].has_re;
        let target = out
            .iter()
            .position(|(r, m)| &messages[r.unwrap_or(m[0])].subject_key == subject);
        match target.filter(|_| joins && !subject.is_empty()) {
            Some(t) => out[t].1.extend(members),
            None => out.push((root, members)),
        }
    }
    out
}
// ANCHOR_END: group_by_subject

/// Threads in input order of their first message, so "first" is stable.
fn ordered(mut threads: Vec<(Option<usize>, Vec<usize>)>) -> Vec<(Option<usize>, Vec<usize>)> {
    for (_, members) in &mut threads {
        members.sort_unstable();
    }
    threads.sort_by_key(|(_, members)| members[0]);
    threads
}
