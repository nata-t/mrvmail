//! Port of `TB/mailnews/imap/test/unit/test_imapChunks.js` (bug 92111): the
//! server under-reports `RFC822.SIZE`; the body is still fetched whole,
//! chunk after chunk, and the bytes match the original.
#![allow(clippy::unwrap_used)]

use std::fmt::Write as _;

mod support;

use mrv_sync::MailBackend;
use mrv_testkit::fake_imap::model::FakeMessage;
use mrv_testkit::fake_imap::{FakeImap, Profile};
use mrv_types::AdaptiveSize;
use support::{Rig, connect};

fn long_message() -> String {
    let mut raw = String::from(
        "From: a@example.org\r\nSubject: bug92111\r\nMessage-ID: <c@example.org>\r\n\r\n",
    );
    for n in 0..1_400 {
        let _ = write!(raw, "{n:056}\r\n");
    }
    raw
}

#[tokio::test]
async fn a_lying_rfc822_size_doesnt_cut_the_download_short() {
    let raw = long_message();
    let lying = FakeMessage::new(raw.clone()).with_size_short_by(100);
    let rig = Rig::start(FakeImap::profile(Profile::Dovecot), vec![lying]).await;
    // Through the backend, with its learned chunk size.
    let bytes = rig.backend.fetch_message("INBOX", 1, None).await.unwrap();
    assert_eq!(bytes, raw.as_bytes());
    // And with chunks of 1,000 bytes, as the Thunderbird test sets `chunk_size`.
    let mut conn = connect(rig.server.addr()).await.unwrap();
    conn.execute_ok(imap_next::imap_types::command::CommandBody::select("INBOX").unwrap())
        .await
        .unwrap();
    let mut sizes = AdaptiveSize::new(1_000, 0);
    let bytes = mrv_imap::fetch_message(&mut conn, 1, &mut sizes, None)
        .await
        .unwrap();
    assert_eq!(
        bytes.len(),
        raw.len(),
        "content intact past the announced size"
    );
    assert_eq!(bytes, raw.as_bytes());
}
