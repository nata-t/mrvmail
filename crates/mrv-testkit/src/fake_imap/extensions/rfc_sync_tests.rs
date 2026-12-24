//! CONDSTORE and QRESYNC (RFC 7162) against the fake server: the examples
//! of §3.1 and §3.2, run as a client would.
use super::rfc_tests::selected;
use super::{CondStore, Enable, QResync};
use crate::fake_imap::FakeImap;

/// The value of `* OK [HIGHESTMODSEQ n]` in a SELECT reply.
fn highest_modseq(select: &[String]) -> String {
    select
        .iter()
        .find_map(|l| l.strip_prefix("* OK [HIGHESTMODSEQ ")?.split(']').next())
        .unwrap()
        .to_owned()
}

#[tokio::test]
async fn condstore_reports_modseqs_and_conditional_stores() {
    let options = FakeImap::default().extension(Enable).extension(CondStore);
    let (_server, mut client, _daemon) = selected(options).await;
    let select = client.ask("3 SELECT INBOX", "3 ").await;
    let highest = highest_modseq(&select);
    client.ask("4 ENABLE CONDSTORE", "4 ").await;
    let fetch = client.ask("5 FETCH 1 (FLAGS)", "5 ").await;
    assert!(
        fetch[0].contains("MODSEQ ("),
        "MODSEQ once enabled: {fetch:?}"
    );
    // A STORE moves message 1 past the mailbox's MODSEQ; UNCHANGEDSINCE that
    // value then fails for it and succeeds for the others (§3.1.3 example).
    client.ask("6 STORE 1 +FLAGS (\\Flagged)", "6 ").await;
    let store = format!("7 STORE 1:3 (UNCHANGEDSINCE {highest}) +FLAGS (\\Answered)");
    let conditional = client.ask(&store, "7 ").await;
    assert_eq!(
        conditional.last().unwrap(),
        "7 OK [MODIFIED 1] Conditional STORE failed"
    );
    assert_eq!(conditional.len(), 3, "two FETCH lines for the changed ones");
    let changed = client
        .ask(
            &format!("8 FETCH 1:3 (FLAGS) (CHANGEDSINCE {highest})"),
            "8 ",
        )
        .await;
    assert_eq!(changed.len(), 4, "every message changed after the SELECT");
    let nothing = client
        .ask("9 FETCH 1:3 (FLAGS) (CHANGEDSINCE 99)", "9 ")
        .await;
    assert_eq!(nothing, ["9 OK FETCH completed"]);
}

#[tokio::test]
async fn qresync_replays_vanished_and_changed_messages_on_select() {
    let options = FakeImap::default().extension(Enable).extension(QResync);
    let (_server, mut client, daemon) = selected(options).await;
    client.ask("3 ENABLE QRESYNC", "3 ").await;
    let select = client.ask("4 SELECT INBOX", "4 ").await;
    let highest = highest_modseq(&select);
    let uid_validity = daemon
        .lock()
        .unwrap()
        .mailbox("INBOX")
        .unwrap()
        .uid_validity;
    // Another client flags message 3 and expunges message 2.
    client.ask("5 STORE 3 +FLAGS (\\Flagged)", "5 ").await;
    client.ask("6 STORE 2 +FLAGS (\\Deleted)", "6 ").await;
    let expunge = client.ask("7 EXPUNGE", "7 ").await;
    assert_eq!(expunge, ["* VANISHED 2", "7 OK EXPUNGE completed"]);
    let resync = client
        .ask(
            &format!("8 SELECT INBOX (QRESYNC ({uid_validity} {highest}))"),
            "8 ",
        )
        .await;
    assert!(
        resync.contains(&"* VANISHED (EARLIER) 2".to_owned()),
        "{resync:?}"
    );
    let changed: Vec<&String> = resync
        .iter()
        .filter(|l| l.contains("FETCH (UID 3"))
        .collect();
    assert_eq!(changed.len(), 1, "{resync:?}");
    assert!(changed[0].contains("\\Flagged") && changed[0].contains("MODSEQ ("));
    let fetch = client
        .ask(
            &format!("9 UID FETCH 1:* (FLAGS) (CHANGEDSINCE {highest} VANISHED)"),
            "9 ",
        )
        .await;
    assert_eq!(fetch[0], "* VANISHED (EARLIER) 2");
    assert!(fetch[1].contains("UID 3"));
}

#[tokio::test]
async fn a_stale_uidvalidity_gets_no_replay() {
    let options = FakeImap::default().extension(Enable).extension(QResync);
    let (_server, mut client, _daemon) = selected(options).await;
    client.ask("3 ENABLE QRESYNC", "3 ").await;
    let resync = client.ask("4 SELECT INBOX (QRESYNC (999 1))", "4 ").await;
    assert!(
        !resync.iter().any(|l| l.starts_with("* VANISHED")),
        "{resync:?}"
    );
    assert!(resync.iter().any(|l| l.starts_with("* OK [HIGHESTMODSEQ")));
}
