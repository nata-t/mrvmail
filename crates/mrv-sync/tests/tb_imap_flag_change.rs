//! Port of `TB/mailnews/imap/test/unit/test_imapFlagChange.js`: flags set
//! and cleared on the server (`$Forwarded`, `\Seen`, `\Answered`, a custom
//! keyword) each show locally after the next sync, on every strategy.
#![allow(clippy::unwrap_used)]

mod support;

use mrv_testkit::fake_imap::extensions::{CondStore, Enable};
use mrv_testkit::fake_imap::{FakeImap, Profile};
use mrv_types::MessageFlags;
use support::{Rig, message};

async fn flip(rig: &mut Rig, flag: &str, set: bool) {
    rig.on_server(|inbox| {
        let modseq = inbox.bump_modseq();
        let message = &mut inbox.messages[0];
        if set {
            message.set_flag(flag);
        } else {
            message.clear_flag(flag);
        }
        message.modseq = modseq;
    });
    rig.sync().await.unwrap();
}

async fn local(rig: &Rig) -> (MessageFlags, Vec<String>) {
    rig.local_view().await.remove(&1).unwrap()
}

/// Each step: the flag flipped, set or cleared, and the local flags and
/// keywords expected after the sync.
const STEPS: [(&str, bool, MessageFlags, &[&str]); 6] = [
    ("$Forwarded", true, MessageFlags::FORWARDED, &[]),
    ("$Forwarded", false, MessageFlags::empty(), &[]),
    ("\\Seen", true, MessageFlags::READ, &[]),
    (
        "\\Answered",
        true,
        MessageFlags::READ.union(MessageFlags::REPLIED),
        &[],
    ),
    (
        "randomtag",
        true,
        MessageFlags::READ.union(MessageFlags::REPLIED),
        &["randomtag"],
    ),
    (
        "randomtag",
        false,
        MessageFlags::READ.union(MessageFlags::REPLIED),
        &[],
    ),
];

async fn scenario(options: FakeImap) {
    let mut rig = Rig::start(options, vec![message(1, 1)]).await;
    rig.sync().await.unwrap();
    for (flag, set, flags, keywords) in STEPS {
        flip(&mut rig, flag, set).await;
        let (local_flags, local_keywords) = local(&rig).await;
        let local_keywords: Vec<&str> = local_keywords.iter().map(String::as_str).collect();
        assert_eq!(
            (local_flags, local_keywords),
            (flags, keywords.to_vec()),
            "{flag} {set}"
        );
    }
}

#[tokio::test]
async fn server_flag_changes_show_locally_on_every_strategy() {
    scenario(FakeImap::profile(Profile::ModernDovecot)).await;
    scenario(
        FakeImap::profile(Profile::Dovecot)
            .extension(Enable)
            .extension(CondStore),
    )
    .await;
    scenario(FakeImap::profile(Profile::Dovecot)).await;
}
