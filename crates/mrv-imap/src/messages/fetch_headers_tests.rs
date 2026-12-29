//! `fetch_headers` against the fake server, and the parsing of one reply.
use futures_util::StreamExt;
use imap_codec::ResponseCodec;
use imap_codec::decode::Decoder;
use imap_next::imap_types::command::CommandBody;
use imap_next::imap_types::response::{Data, Response};
use mrv_net::TlsPolicy;
use mrv_net::testing::MapDialer;
use mrv_testkit::fake_imap::model::FakeMessage;
use mrv_testkit::fake_imap::{FakeImap, Profile};
use mrv_types::{AuthMethod, FetchedHeader, MessageFlags, Security, UidSet};

use super::fetch_headers::collect;
use super::*;
use crate::{AccountImapSettings, Credential, Endpoint, ImapConnection, ImapError, Login};

const PLAIN: &str = "From: Ann <ann@example.org>\r\nTo: bob@example.org\r\nSubject: =?utf-8?q?Caf=C3=A9?=\r\n\
Date: Mon, 01 Jan 2024 10:00:00 +0000\r\nMessage-ID: <a@example.org>\r\nReferences: <root@example.org>\r\n\
List-Id: <dev.example.org>\r\nContent-Type: text/plain; charset=utf-8\r\n\r\nHello\r\n";

const MIXED: &str = "From: bob@example.org\r\nSubject: Report\r\nMessage-ID: <b@example.org>\r\n\
Content-Type: multipart/mixed; boundary=\"b\"\r\n\r\n--b\r\nContent-Type: text/plain\r\n\r\nSee attached\r\n\
--b\r\nContent-Type: application/pdf; name=\"q.pdf\"\r\nContent-Disposition: attachment; filename=\"q.pdf\"\r\n\
Content-Transfer-Encoding: base64\r\n\r\nAAAA\r\n--b--\r\n";

/// A connection on a selected INBOX holding `PLAIN` (UID 1, seen and
/// forwarded) and `MIXED` (UID 2, with a keyword).
async fn selected(options: FakeImap) -> (mrv_testkit::FakeServer, ImapConnection) {
    {
        let mut daemon = options.daemon.lock().unwrap();
        let inbox = daemon.mailbox_mut("INBOX").unwrap();
        inbox.add_message(FakeMessage::new(PLAIN).with_flags(&["\\Seen", "$Forwarded"]));
        inbox.add_message(FakeMessage::new(MIXED).with_flags(&["work"]));
    }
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
    conn.execute_ok(CommandBody::select("INBOX").unwrap())
        .await
        .unwrap();
    (server, conn)
}

async fn all(conn: &mut ImapConnection, set: &str, modseq: bool) -> Vec<FetchedHeader> {
    let uids = UidSet::parse_sequence_set(set).unwrap();
    fetch_headers(conn, &uids, modseq)
        .map(Result::unwrap)
        .collect()
        .await
}

// FolderHeaderDump: the fields the database stores, with the UID absent
// from the mailbox simply not reported.
#[tokio::test]
async fn headers_carry_flags_sizes_envelope_fields_and_structure() {
    let (_server, mut conn) = selected(FakeImap::profile(Profile::Dovecot)).await;
    let headers = all(&mut conn, "1:3", false).await;
    assert_eq!(headers.len(), 2);
    let plain = &headers[0];
    assert_eq!(plain.uid, 1);
    assert_eq!(plain.flags, MessageFlags::READ | MessageFlags::FORWARDED);
    assert_eq!(plain.size, Some(u32::try_from(PLAIN.len()).unwrap()));
    assert!(plain.internal_date.is_some());
    assert_eq!(plain.modseq, None, "no MODSEQ without CONDSTORE");
    let envelope = plain.envelope.as_ref().unwrap();
    assert_eq!(envelope.subject.as_deref(), Some("=?utf-8?q?Caf=C3=A9?="));
    assert_eq!(envelope.from[0].email().as_deref(), Some("ann@example.org"));
    assert_eq!(envelope.from[0].name.as_deref(), Some("Ann"));
    assert_eq!(envelope.message_id.as_deref(), Some("<a@example.org>"));
    let fields = String::from_utf8(plain.header_fields.clone()).unwrap();
    assert!(
        fields.contains("References: <root@example.org>"),
        "{fields}"
    );
    assert!(fields.contains("List-Id:"), "{fields}");
    assert!(!fields.contains("Subject:"), "ENVELOPE covers the subject");
    let body = plain.body_structure.as_ref().unwrap();
    assert_eq!(
        (body.part_id.as_str(), body.mime_type.as_str()),
        ("1", "text/plain")
    );
    assert_eq!(body.charset.as_deref(), Some("utf-8"));

    let mixed = &headers[1];
    assert_eq!(mixed.keywords, vec!["work"]);
    let body = mixed.body_structure.as_ref().unwrap();
    assert_eq!(body.mime_type, "multipart/mixed");
    let ids: Vec<_> = body.leaves().map(|p| p.part_id.clone()).collect();
    assert_eq!(ids, ["1", "2"]);
    let pdf = &body.children[1];
    assert_eq!(pdf.filename.as_deref(), Some("q.pdf"));
    assert_eq!(pdf.disposition.as_deref(), Some("attachment"));
    assert_eq!(pdf.encoding.as_deref(), Some("base64"));
}

#[tokio::test]
async fn modseq_comes_along_on_a_condstore_server() {
    let (_server, mut conn) = selected(FakeImap::profile(Profile::ModernDovecot)).await;
    let headers = all(&mut conn, "2", true).await;
    assert_eq!(headers.len(), 1);
    assert!(headers[0].modseq.is_some());
    assert_eq!(
        all(&mut conn, "7:9", true).await,
        Vec::<FetchedHeader>::new()
    );
}

#[tokio::test]
async fn a_refused_fetch_ends_the_stream_with_the_error() {
    let options = FakeImap::profile(Profile::Dovecot);
    let faults = options.faults.clone();
    let (_server, mut conn) = selected(options).await;
    faults.arm(mrv_testkit::fake_imap::Fault::RespondNo("busy"));
    let uids = UidSet::single(1);
    let items: Vec<_> = fetch_headers(&mut conn, &uids, false).collect().await;
    assert_eq!(items.len(), 1);
    assert!(matches!(items[0], Err(ImapError::No { .. })));
}

fn parse(line: &str) -> Data<'_> {
    let codec = ResponseCodec::default();
    let (_, response) = codec.decode(line.as_bytes()).unwrap();
    match response {
        Response::Data(data) => data,
        other => panic!("{other:?}"),
    }
}

// An unsolicited `* 7 FETCH (UID 99 FLAGS (\Seen))` for a message outside
// the batch is dropped; a line without a UID can't be placed and is too.
#[test]
fn unsolicited_fetch_replies_are_ignored() {
    let lines = [
        "* 1 FETCH (UID 5 FLAGS (\\Seen) RFC822.SIZE 10)\r\n",
        "* 7 FETCH (UID 99 FLAGS (\\Seen))\r\n",
        "* 2 FETCH (FLAGS (\\Flagged))\r\n",
    ];
    let data: Vec<_> = lines.iter().map(|line| parse(line)).collect();
    let uids = UidSet::parse_sequence_set("1:10").unwrap();
    let headers = collect(&data, &uids);
    assert_eq!(headers.len(), 1);
    assert_eq!((headers[0].uid, headers[0].size), (5, Some(10)));
}
