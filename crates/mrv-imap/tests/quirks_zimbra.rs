//! Zimbra: old versions answer `LIST (SUBSCRIBED)` wrongly
//! (`test_listSubscribed.js`, `GetListSubscribedIsBrokenOnServer`), and
//! pre-5.08 ones glue UID to MODSEQ (`nsImapServerResponseParser.cpp`).
#![allow(clippy::unwrap_used)]

mod quirks_support;

use imap_next::imap_types::command::CommandBody;
use imap_next::imap_types::fetch::{MessageDataItem, MessageDataItemName};
use imap_next::imap_types::response::Data;
use mrv_testkit::fake_imap::extensions::{CondStore, Enable};
use mrv_testkit::fake_imap::model::FakeMessage;
use mrv_testkit::fake_imap::{FakeImap, Fault, Profile};

use quirks_support::session;

#[tokio::test]
async fn an_old_zimbra_gets_plain_list_and_lsub() {
    let options = FakeImap::profile(Profile::Zimbra);
    options
        .daemon
        .lock()
        .unwrap()
        .create_mailbox("Work")
        .unwrap()
        .subscribed = true;
    let transcript = options.transcript.clone();
    let (_server, mut conn, plan) = session(options).await;
    assert!(plan.server_id.as_deref().unwrap().contains("Zimbra"));
    let mailboxes = conn.list_mailboxes(&plan).await.unwrap();
    assert!(mailboxes.iter().any(|m| m.name == "Work" && m.subscribed));
    let client_lines: Vec<String> = transcript
        .lines()
        .into_iter()
        .filter(|l| l.starts_with("C: "))
        .collect();
    assert!(
        client_lines.iter().any(|l| l.contains(" LSUB ")),
        "subscriptions come from LSUB: {client_lines:?}"
    );
    assert!(
        !client_lines
            .iter()
            .any(|l| l.contains("RETURN (SUBSCRIBED")),
        "no LIST-EXTENDED subscription option: {client_lines:?}"
    );
}

#[tokio::test]
async fn a_glued_uid_and_modseq_are_read_apart() {
    let options = FakeImap::default().extension(Enable).extension(CondStore);
    {
        let mut daemon = options.daemon.lock().unwrap();
        let inbox = daemon.mailbox_mut("INBOX").unwrap();
        inbox.add_message(FakeMessage::new("Subject: a\r\n\r\nx\r\n"));
    }
    let faults = options.faults.clone();
    let (_server, mut conn, _plan) = session(options).await;
    faults.arm(Fault::ZimbraUidModseq);
    conn.execute_ok(CommandBody::select("INBOX").unwrap())
        .await
        .unwrap();
    let items = vec![MessageDataItemName::Uid, MessageDataItemName::ModSeq];
    let fetch = CommandBody::fetch("1", items, false).unwrap();
    let completed = conn.execute_ok(fetch).await.unwrap();
    let Some(Data::Fetch { items, .. }) = completed.data.first() else {
        panic!("no FETCH in {:?}", completed.data);
    };
    let uid = items.as_ref().iter().find_map(|i| match i {
        MessageDataItem::Uid(uid) => Some(uid.get()),
        _ => None,
    });
    let modseq = items.as_ref().iter().find_map(|i| match i {
        MessageDataItem::ModSeq(m) => Some(m.get()),
        _ => None,
    });
    assert_eq!(uid, Some(1));
    assert_eq!(modseq, Some(2));
}
