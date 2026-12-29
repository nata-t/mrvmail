//! `STATUS` against the fake server, with and without `HIGHESTMODSEQ`.
use mrv_net::TlsPolicy;
use mrv_net::testing::MapDialer;
use mrv_testkit::fake_imap::model::FakeMessage;
use mrv_testkit::fake_imap::{FakeImap, Profile};
use mrv_types::{AuthMethod, Security};

use super::*;
use crate::{AccountImapSettings, Credential, Endpoint, Login};

async fn connected(options: FakeImap) -> (mrv_testkit::FakeServer, ImapConnection) {
    let server = options.start().await.unwrap();
    let dialer = MapDialer::new().route("localhost", 143, server.addr());
    let endpoint = Endpoint::new("localhost", 143, Security::None);
    let mut conn = ImapConnection::connect(&dialer, &endpoint, TlsPolicy::Verify)
        .await
        .unwrap();
    let login = Login {
        username: "user",
        auth: AuthMethod::Password,
        credential: Credential::Password("password"),
    };
    conn.authenticate(&login).await.unwrap();
    conn.after_authenticated(&AccountImapSettings::default())
        .await
        .unwrap();
    (server, conn)
}

fn with_work_messages(options: &FakeImap, count: u32) {
    let mut daemon = options.daemon.lock().unwrap();
    let work = daemon.create_mailbox("Work").unwrap();
    for n in 0..count {
        let raw = format!("Subject: m{n}\r\nMessage-ID: <m{n}@x>\r\n\r\nbody\r\n");
        work.add_message(FakeMessage::new(raw));
    }
}

#[tokio::test]
async fn status_reports_counts_uids_and_highestmodseq() {
    let options = FakeImap::profile(Profile::ModernDovecot);
    with_work_messages(&options, 3);
    let (_server, mut conn) = connected(options).await;
    let items = StatusItems {
        highest_modseq: true,
    };
    let status = status(&mut conn, "Work", items).await.unwrap();
    assert_eq!(
        (status.messages, status.unseen, status.uid_next),
        (Some(3), Some(3), Some(4))
    );
    assert!(status.uid_validity.is_some());
    assert!(status.highest_modseq.is_some());
}

#[tokio::test]
async fn status_without_condstore_leaves_highestmodseq_out() {
    let options = FakeImap::default();
    with_work_messages(&options, 1);
    let (_server, mut conn) = connected(options).await;
    let status = status(&mut conn, "Work", StatusItems::default())
        .await
        .unwrap();
    assert_eq!(status.messages, Some(1));
    assert_eq!(status.highest_modseq, None);
}

#[tokio::test]
async fn status_of_a_missing_mailbox_is_no() {
    let (_server, mut conn) = connected(FakeImap::default()).await;
    let error = status(&mut conn, "Gone", StatusItems::default())
        .await
        .unwrap_err();
    assert!(matches!(error, ImapError::No { .. }), "{error:?}");
}
