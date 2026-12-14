use std::collections::BTreeMap;

use super::container::{Arena, Cid};
use super::prune::effective_root;
use super::subject_group::group_by_subject;
use super::{JwzMessage, JwzThread, Threading};
use crate::ThreadingPrefs;

// ANCHOR: thread_batch
/// Threads `messages` from scratch.
#[must_use]
pub fn thread_batch(messages: &[JwzMessage], prefs: &ThreadingPrefs) -> Threading {
    let mut arena = Arena::default();
    let cids: Vec<Cid> = (0..messages.len())
        .map(|i| place(&mut arena, messages, i))
        .collect();
    for (i, message) in messages.iter().enumerate() {
        link_references(&mut arena, message, cids[i]);
    }
    let mut groups: BTreeMap<Cid, Vec<usize>> = BTreeMap::new();
    for (i, &cid) in cids.iter().enumerate() {
        groups.entry(arena.root_of(cid)).or_default().push(i);
    }
    let mut threads: Vec<(Option<usize>, Vec<usize>)> = groups
        .into_iter()
        .map(|(root, members)| (effective_root(&arena, root), members))
        .collect();
    if !prefs.strict {
        threads = group_by_subject(threads, messages, prefs.without_re);
    }
    let parents = cids
        .iter()
        .enumerate()
        .map(|(i, &cid)| {
            (
                messages[i].key,
                arena.present_ancestor(cid).map(|p| messages[p].key),
            )
        })
        .collect();
    Threading {
        threads: finish(threads, messages),
        parents,
    }
}
// ANCHOR_END: thread_batch

/// The container for message `i`. A second message with an ID already taken
/// gets a container of its own, as if its ID were unique.
fn place(arena: &mut Arena, messages: &[JwzMessage], i: usize) -> Cid {
    let Some(id) = &messages[i].message_id else {
        return arena.add(Some(i));
    };
    let cid = arena.for_id(id);
    if arena.containers[cid].message.is_some() {
        return arena.add(Some(i));
    }
    arena.containers[cid].message = Some(i);
    cid
}

// ANCHOR: link_references
/// Links a References chain oldest to newest, never moving a container that
/// already has a parent; then makes the last reference this message's
/// parent, since a message's own References are the best evidence for it.
/// A reference to the message's own ID is ignored.
fn link_references(arena: &mut Arena, message: &JwzMessage, cid: Cid) {
    let own = message.message_id.as_deref();
    let refs: Vec<Cid> = message
        .references
        .iter()
        .filter(|r| Some(r.as_str()) != own)
        .map(|r| arena.for_id(r))
        .collect();
    for pair in refs.windows(2) {
        if arena.containers[pair[1]].parent.is_none() {
            arena.link(pair[0], pair[1]);
        }
    }
    if let Some(&last) = refs.last() {
        arena.link(last, cid);
    }
}
// ANCHOR_END: link_references

fn finish(threads: Vec<(Option<usize>, Vec<usize>)>, messages: &[JwzMessage]) -> Vec<JwzThread> {
    let mut out: Vec<JwzThread> = threads
        .into_iter()
        .map(|(root, members)| {
            let mut keys: Vec<i64> = members.iter().map(|&i| messages[i].key).collect();
            keys.sort_unstable();
            JwzThread {
                messages: keys,
                root: root.map(|r| messages[r].key),
            }
        })
        .collect();
    out.sort_by_key(|t| t.messages.first().copied());
    out
}
