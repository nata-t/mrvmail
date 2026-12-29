//! QRESYNC against the fake server (`Profile::ModernDovecot`) and the
//! `VANISHED` parser on both forms (RFC 7162 §3.2.10).
use imap_codec::ResponseCodec;
use imap_codec::decode::Decoder;
use imap_next::imap_types::response::{Data, Response};
use mrv_net::TlsPolicy;
use mrv_net::testing::MapDialer;
use mrv_testkit::fake_imap::model::FakeMessage;
use mrv_testkit::fake_imap::{FakeImap, Profile};
use mrv_types::{AuthMethod, MessageFlags, Security, SelectMode, UidSet};

use super::*;
use crate::{AccountImapSettings, Credential, Endpoint, ImapConnection, Login, select_mailbox};

fn parse(line: &str) -> Data<'_> {
    let (_, response) = ResponseCodec::default().decode(line.as_bytes()).unwrap();
    match response {
        Response::Data(data) => data,
        other => panic!("{other:?}"),
    }
}

#[test]
fn vanished_parses_both_forms_with_singles_and_ranges() {
    let earlier = parse_vanished(&parse("* VANISHED (EARLIER) 3,5:7,20\r\n")).unwrap();
    assert_eq!(earlier.uids.to_sequence_set(), "3,5:7,20");
    assert!(earlier.earlier);
    let now = parse_vanished(&parse("* VANISHED 9\r\n")).unwrap();
    assert_eq!(
        (now.uids.to_sequence_set().as_str(), now.earlier),
        ("9", false)
    );
    assert_eq!(parse_vanished(&parse("* 3 EXISTS\r\n")), None);
}

fn message(n: u32) -> FakeMessage {
    FakeMessage::new(format!(
        "From: a@example.org\r\nSubject: M{n}\r\nMessage-ID: <m{n}@example.org>\r\n\r\nbody\r\n"
    ))
}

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

// §3.2.5.1: after an expunge and a flag change, one SELECT names the
// vanished UIDs and the changed flags since our MODSEQ.
#[tokio::test]
async fn select_qresync_replays_expunges_and_flag_changes() {
    let options = FakeImap::profile(Profile::ModernDovecot);
    let daemon = options.daemon.clone();
    {
        let mut daemon = daemon.lock().unwrap();
        let inbox = daemon.mailbox_mut("INBOX").unwrap();
        for n in 1..=5 {
            inbox.add_message(message(n));
        }
    }
    let (_server, mut conn) = connected(options).await;
    let first = select_mailbox(&mut conn, "INBOX", &SelectMode::Condstore)
        .await
        .unwrap();
    let modseq = first.highest_modseq.unwrap();
    assert!(first.vanished.is_empty() && first.changed.is_empty());
    {
        let mut daemon = daemon.lock().unwrap();
        let inbox = daemon.mailbox_mut("INBOX").unwrap();
        inbox.remove_uids(&[2, 3]);
        let bump = inbox.bump_modseq();
        let fourth = inbox.messages.iter_mut().find(|m| m.uid == 4).unwrap();
        fourth.set_flag("\\Seen");
        fourth.modseq = bump;
    }
    let params = QresyncParams {
        uid_validity: first.uid_validity,
        modseq,
        known_uids: UidSet::range(1, 5),
    };
    let info = select_qresync(&mut conn, "INBOX", params).await.unwrap();
    assert_eq!(info.vanished.to_sequence_set(), "2:3");
    assert_eq!(info.changed.len(), 1);
    assert_eq!(
        (info.changed[0].uid, info.changed[0].flags),
        (4, MessageFlags::READ)
    );
    assert!(info.changed[0].modseq.unwrap() > modseq);
    assert_eq!(info.exists, 3);
    assert!(info.highest_modseq.unwrap() > modseq);
}

#[tokio::test]
async fn select_qresync_needs_the_capability() {
    let (_server, mut conn) = connected(FakeImap::profile(Profile::Dovecot)).await;
    let params = QresyncParams {
        uid_validity: 1,
        modseq: 1,
        known_uids: UidSet::new(),
    };
    let error = select_qresync(&mut conn, "INBOX", params)
        .await
        .unwrap_err();
    assert!(matches!(error, crate::ImapError::Protocol(_)));
}
