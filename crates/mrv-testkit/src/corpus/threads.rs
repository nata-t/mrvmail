use rand::RngExt;
use rand_chacha::ChaCha8Rng;

use super::spec::{CorpusSpec, MAX_THREAD_LEN, NEWEST, YEARS};

const TOPICS: [&str; 12] = [
    "Budget review",
    "Plans for the offsite",
    "Weekly report",
    "Contract renewal",
    "Photos from the trip",
    "Lunch on Friday?",
    "Release checklist",
    "Invoice question",
    "New office layout",
    "Interview schedule",
    "Server maintenance",
    "Reading list",
];
const DAY: i64 = 86_400;

/// One message's place in the corpus, before it is written.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Planned {
    pub id: u32,
    pub thread: u32,
    /// Earlier messages of the thread it replies to, oldest first (`References`).
    pub references: Vec<u32>,
    pub from: usize,
    pub to: usize,
    /// Unix seconds.
    pub date: i64,
    pub subject: String,
    /// 0 is the Inbox.
    pub folder: u32,
}

/// Most threads are one message, many a short exchange, and a few long
/// discussions (up to 40): about 3.4 messages a thread on average.
fn thread_len(rng: &mut ChaCha8Rng) -> u32 {
    let roll = rng.random_range(0..100);
    if roll < 60 {
        return 1;
    }
    if roll < 90 {
        return rng.random_range(2..=5);
    }
    let a = rng.random_range(6..=MAX_THREAD_LEN);
    a.min(rng.random_range(6..=MAX_THREAD_LEN))
}

// ANCHOR: plan_threads
/// Every message of the corpus, thread by thread. A reply answers the
/// previous message, or now and then an earlier one, so threads branch; its
/// `References` are its parent's plus the parent.
pub fn plan_threads(rng: &mut ChaCha8Rng, spec: &CorpusSpec, people: usize) -> Vec<Planned> {
    let mut planned: Vec<Planned> = Vec::with_capacity(spec.messages as usize);
    let mut thread = 0;
    while (planned.len() as u64) < u64::from(spec.messages) {
        let left = u64::from(spec.messages) - planned.len() as u64;
        let len = u64::from(thread_len(rng)).min(left);
        let start = planned.len();
        let mut date = NEWEST - rng.random_range(0..YEARS * 365 * DAY);
        let topic = TOPICS
            .get(rng.random_range(0..TOPICS.len()))
            .copied()
            .unwrap_or_default();
        for n in 0..len {
            let references = parent_chain(rng, &planned[start..], n);
            let id = u32::try_from(planned.len()).unwrap_or(u32::MAX);
            let subject = if n == 0 {
                topic.to_owned()
            } else {
                format!("Re: {topic}")
            };
            planned.push(Planned {
                id,
                thread,
                references,
                from: rng.random_range(0..people),
                to: rng.random_range(0..people),
                date: date.min(NEWEST),
                subject,
                folder: folder_for(spec, id, thread),
            });
            date += rng.random_range(600..3 * DAY);
        }
        thread += 1;
    }
    planned
}
// ANCHOR_END: plan_threads

/// The `References` of message `n` of a thread whose earlier messages are `thread`.
fn parent_chain(rng: &mut ChaCha8Rng, thread: &[Planned], n: u64) -> Vec<u32> {
    if n == 0 {
        return Vec::new();
    }
    let last = thread.len() - 1;
    let parent = if rng.random_ratio(80, 100) {
        last
    } else {
        rng.random_range(0..=last)
    };
    thread.get(parent).map_or_else(Vec::new, |p| {
        let mut chain = p.references.clone();
        chain.push(p.id);
        chain
    })
}

/// The Inbox fills first; later threads go to the other folders in turn.
fn folder_for(spec: &CorpusSpec, id: u32, thread: u32) -> u32 {
    if id < spec.inbox || spec.folders <= 1 {
        0
    } else {
        1 + thread % (spec.folders - 1)
    }
}
