//! Random server changes between syncs always converge (9.10.1): after each
//! sync the store's UID → flags and keywords equal the server's, no message
//! is stored twice, and a second sync writes nothing. On every profile
//! (QRESYNC, CONDSTORE only, plain Dovecot, Zimbra), with and without the
//! connection dropping mid-sync.
#![allow(clippy::unwrap_used)]

mod support;

use mrv_testkit::fake_imap::extensions::{CondStore, Enable};
use mrv_testkit::fake_imap::{FakeImap, Fault, Profile};
use proptest::prelude::*;
use support::{Rig, message};

/// One thing another client did to the mailbox.
#[derive(Debug, Clone)]
enum Mutation {
    Append,
    Expunge(usize),
    SetFlag(usize, &'static str),
    ClearFlag(usize, &'static str),
    BumpUidValidity,
}

const FLAGS: [&str; 5] = [
    "\\Seen",
    "\\Flagged",
    "\\Answered",
    "$Forwarded",
    "randomtag",
];

fn mutation() -> impl Strategy<Value = Mutation> {
    prop_oneof![
        3 => Just(Mutation::Append),
        2 => (0_usize..8).prop_map(Mutation::Expunge),
        4 => ((0_usize..8), (0_usize..5)).prop_map(|(i, f)| Mutation::SetFlag(i, FLAGS[f])),
        2 => ((0_usize..8), (0_usize..5)).prop_map(|(i, f)| Mutation::ClearFlag(i, FLAGS[f])),
        1 => Just(Mutation::BumpUidValidity),
    ]
}

/// Up to four rounds of up to four changes each, between syncs.
fn rounds() -> impl Strategy<Value = Vec<Vec<Mutation>>> {
    prop::collection::vec(prop::collection::vec(mutation(), 1..4), 1..4)
}

#[derive(Debug, Clone, Copy)]
enum Server {
    Qresync,
    Condstore,
    Plain,
    Zimbra,
}

fn options(server: Server) -> FakeImap {
    match server {
        Server::Qresync => FakeImap::profile(Profile::ModernDovecot),
        Server::Condstore => FakeImap::profile(Profile::Dovecot)
            .extension(Enable)
            .extension(CondStore),
        Server::Plain => FakeImap::profile(Profile::Dovecot),
        Server::Zimbra => FakeImap::profile(Profile::Zimbra),
    }
}

fn apply(rig: &Rig, mutation: &Mutation, next: &mut u32) {
    rig.on_server(|inbox| match mutation {
        Mutation::Append => {
            *next += 1;
            inbox.add_message(message(*next, 1));
        }
        Mutation::Expunge(i) => {
            if let Some(uid) = inbox.messages.get(*i).map(|m| m.uid) {
                inbox.remove_uids(&[uid]);
            }
        }
        Mutation::SetFlag(i, flag) | Mutation::ClearFlag(i, flag) => {
            let set = matches!(mutation, Mutation::SetFlag(..));
            let modseq = inbox.bump_modseq();
            if let Some(m) = inbox.messages.get_mut(*i) {
                let changed = if set {
                    m.set_flag(flag)
                } else {
                    m.clear_flag(flag)
                };
                if changed {
                    m.modseq = modseq;
                }
            }
        }
        Mutation::BumpUidValidity => {
            inbox.uid_validity += 1;
        }
    });
}

// ANCHOR: converges
/// Syncs, applies each round of mutations, syncs again (through a dropped
/// connection first when `drop_mid_sync`), and checks the three
/// convergence properties after every successful sync.
async fn converges(server: Server, rounds: Vec<Vec<Mutation>>, drop_mid_sync: bool) {
    let messages = (1..=4).map(|n| message(n, 1)).collect();
    let mut rig = Rig::start(options(server), messages).await;
    let mut next = 4;
    rig.sync().await.unwrap();
    check(&rig).await;
    for round in &rounds {
        for mutation in round {
            apply(&rig, mutation, &mut next);
        }
        if drop_mid_sync {
            rig.faults.arm(Fault::DropAfterBytes(300));
            // Whatever happens here, nothing may be left half-applied.
            let _ = rig.sync().await;
            rig.faults.clear();
        }
        sync_and_check(&mut rig, server).await;
    }
}
// ANCHOR_END: converges

async fn sync_and_check(rig: &mut Rig, server: Server) {
    rig.sync().await.unwrap();
    check(rig).await;
    let again = rig.sync().await.unwrap();
    assert_eq!(
        (again.added, again.vanished, again.flags_changed),
        (0, 0, 0),
        "{server:?}: a second sync wrote something: {again:?}"
    );
}

async fn check(rig: &Rig) {
    let local = rig.local_view().await;
    let server = rig.server_view();
    assert_eq!(local, server, "local state differs from the server");
    let (messages, locations) = rig.counts().await;
    assert_eq!(messages, locations, "a message is stored twice or orphaned");
    assert_eq!(usize::try_from(locations).unwrap(), server.len());
}

fn cases() -> u32 {
    std::env::var("PROPTEST_CASES")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(24)
}

fn run(server: Server, rounds: Vec<Vec<Mutation>>, drop_mid_sync: bool) {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap();
    runtime.block_on(converges(server, rounds, drop_mid_sync));
}

proptest! {
    #![proptest_config(ProptestConfig {
        cases: cases(),
        failure_persistence: None,
        ..ProptestConfig::default()
    })]

    #[test]
    fn qresync_converges(rounds in rounds(), drop in any::<bool>()) {
        run(Server::Qresync, rounds, drop);
    }

    #[test]
    fn condstore_converges(rounds in rounds(), drop in any::<bool>()) {
        run(Server::Condstore, rounds, drop);
    }

    #[test]
    fn plain_dovecot_converges(rounds in rounds(), drop in any::<bool>()) {
        run(Server::Plain, rounds, drop);
    }

    #[test]
    fn zimbra_converges(rounds in rounds(), drop in any::<bool>()) {
        run(Server::Zimbra, rounds, drop);
    }
}
