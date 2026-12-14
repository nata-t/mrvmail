use super::container::{Arena, Cid};

// ANCHOR: effective_root
/// The message at the top of a thread once placeholders are pruned, without
/// changing the tree: placeholders with no messages below them vanish, an
/// empty container with one remaining child is replaced by that child, and
/// an empty root with several children stays (so the thread has no root
/// message, `threads.root_message_id` NULL).
#[must_use]
pub fn effective_root(arena: &Arena, root: Cid) -> Option<usize> {
    let mut current = root;
    loop {
        if let Some(message) = arena.containers[current].message {
            return Some(message);
        }
        let mut kept = arena.containers[current]
            .children
            .iter()
            .copied()
            .filter(|&child| holds_a_message(arena, child));
        match (kept.next(), kept.next()) {
            (Some(only), None) => current = only,
            _ => return None,
        }
    }
}
// ANCHOR_END: effective_root

/// Whether `cid` or anything below it holds a message.
fn holds_a_message(arena: &Arena, cid: Cid) -> bool {
    let container = &arena.containers[cid];
    container.message.is_some()
        || container
            .children
            .iter()
            .any(|&c| holds_a_message(arena, c))
}
