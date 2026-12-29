//! `test_imapChunks.js`, `test_chunkLastLF.js`, `test_imapTruncatedOfflineBody.js`
//! and the part fetch, against the fake server.
use std::fmt::Write;

use imap_next::imap_types::command::CommandBody;
use mrv_net::TlsPolicy;
use mrv_net::testing::MapDialer;
use mrv_testkit::fake_imap::extensions::Binary;
use mrv_testkit::fake_imap::model::FakeMessage;
use mrv_testkit::fake_imap::{FakeImap, Fault, Profile};
use mrv_types::{AdaptiveSize, AuthMethod, Security};

use super::*;
use crate::{AccountImapSettings, Credential, Endpoint, ImapConnection, ImapError, Login};

const MIXED: &str = "From: bob@example.org\r\nSubject: Report\r\nMessage-ID: <b@example.org>\r\n\
Content-Type: multipart/mixed; boundary=\"b\"\r\n\r\n--b\r\nContent-Type: text/plain\r\n\r\nSee attached\r\n\
--b\r\nContent-Type: application/octet-stream; name=\"q.bin\"\r\nContent-Transfer-Encoding: base64\r\n\r\n\
AAECAwQFBgcICQ==\r\n--b--\r\n";

/// 800 lines of 58 bytes, as `test_imapTruncatedOfflineBody.js` builds it.
fn long_message() -> String {
    let mut raw =
        String::from("From: a@example.org\r\nSubject: Long\r\nMessage-ID: <l@example.org>\r\n\r\n");
    for n in 0..800 {
        write!(raw, "{n:056}\r\n").ok();
    }
    raw
}

async fn selected(
    options: FakeImap,
    messages: Vec<FakeMessage>,
) -> (mrv_testkit::FakeServer, ImapConnection) {
    {
        let mut daemon = options.daemon.lock().unwrap();
        let inbox = daemon.mailbox_mut("INBOX").unwrap();
        for message in messages {
            inbox.add_message(message);
        }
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

fn small_chunks() -> AdaptiveSize {
    AdaptiveSize::new(1_000, 0)
}

// test_imapChunks.js (bug 92111): the server under-reports RFC822.SIZE by
// 100 bytes; chunking goes on until a short chunk, and the bytes match.
#[tokio::test]
async fn chunks_continue_past_a_lying_size_and_the_bytes_match() {
    let raw = long_message();
    let message = FakeMessage::new(raw.clone()).with_size_short_by(100);
    let (_server, mut conn) = selected(FakeImap::profile(Profile::Dovecot), vec![message]).await;
    let mut sizes = small_chunks();
    let bytes = fetch_message(&mut conn, 1, &mut sizes, None).await.unwrap();
    assert_eq!(bytes, raw.as_bytes());
}

// test_chunkLastLF.js: a chunk boundary that falls between the CR and the
// LF of a line end changes nothing in what comes back.
#[tokio::test]
async fn a_chunk_ending_between_cr_and_lf_keeps_every_byte() {
    let raw = long_message();
    let header_len = raw.find("\r\n\r\n").unwrap() + 4;
    // Lines are 58 bytes; a chunk of header + 57 ends right after a CR.
    let mut sizes = AdaptiveSize::new((header_len + 57) as u64, 0);
    let (_server, mut conn) = selected(
        FakeImap::profile(Profile::Dovecot),
        vec![FakeMessage::new(raw.clone())],
    )
    .await;
    let bytes = fetch_message(&mut conn, 1, &mut sizes, None).await.unwrap();
    assert_eq!(bytes, raw.as_bytes());
}

// test_imapTruncatedOfflineBody.js (bug 770888): the connection dies in the
// middle of a literal; the fetch fails and nothing is returned to keep.
#[tokio::test]
async fn a_connection_lost_mid_literal_fails_the_fetch() {
    let options = FakeImap::profile(Profile::Dovecot);
    let faults = options.faults.clone();
    let (_server, mut conn) = selected(options, vec![FakeMessage::new(long_message())]).await;
    faults.arm(Fault::DropAfterBytes(20_000));
    let mut sizes = AdaptiveSize::new(4_000, 0);
    let error = fetch_message(&mut conn, 1, &mut sizes, None)
        .await
        .unwrap_err();
    assert!(
        matches!(error, ImapError::Network(_) | ImapError::Bye),
        "{error:?}"
    );
}

#[tokio::test]
async fn a_limit_stops_the_fetch_and_a_missing_message_is_an_error() {
    let raw = long_message();
    let (_server, mut conn) = selected(
        FakeImap::profile(Profile::Dovecot),
        vec![FakeMessage::new(raw.clone())],
    )
    .await;
    let mut sizes = small_chunks();
    let bytes = fetch_message(&mut conn, 1, &mut sizes, Some(2_500))
        .await
        .unwrap();
    assert_eq!(bytes, &raw.as_bytes()[..2_500]);
    let missing = fetch_message(&mut conn, 9, &mut sizes, None)
        .await
        .unwrap_err();
    assert!(matches!(missing, ImapError::Protocol(_)));
}

#[tokio::test]
async fn parts_decode_with_binary_and_without() {
    let plain = FakeImap::profile(Profile::Dovecot);
    let (_server, mut conn) = selected(plain, vec![FakeMessage::new(MIXED)]).await;
    let part = fetch_part(&mut conn, 1, "2").await.unwrap();
    assert_eq!(
        part.bytes,
        (0_u8..10).collect::<Vec<_>>(),
        "base64 undone locally"
    );
    let text = fetch_part(&mut conn, 1, "1").await.unwrap();
    assert_eq!(
        text.bytes, b"See attached",
        "the CRLF before the boundary belongs to it"
    );
    assert!(fetch_part(&mut conn, 1, "7").await.is_err());

    let binary = FakeImap::profile(Profile::Dovecot).extension(Binary);
    let (_server, mut conn) = selected(binary, vec![FakeMessage::new(MIXED)]).await;
    let part = fetch_part(&mut conn, 1, "2").await.unwrap();
    assert_eq!(
        (part.part_id.as_str(), part.bytes),
        ("2", (0_u8..10).collect::<Vec<_>>())
    );
}
