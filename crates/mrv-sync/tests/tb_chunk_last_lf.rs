//! Port of `TB/mailnews/imap/test/unit/test_chunkLastLF.js`: a chunk
//! boundary that falls between the CR and the LF of a line end loses no
//! byte, with the size under-reported by 55 as in the original.
#![allow(clippy::unwrap_used)]

use std::fmt::Write as _;

mod support;

use imap_next::imap_types::command::CommandBody;
use mrv_testkit::fake_imap::model::FakeMessage;
use mrv_testkit::fake_imap::{FakeImap, Profile};
use mrv_types::AdaptiveSize;
use support::{Rig, connect};

#[tokio::test]
async fn a_chunk_ending_after_the_cr_keeps_the_line_ends() {
    let mut raw = String::from(
        "From: a@example.org\r\nSubject: bug92111b\r\nMessage-ID: <d@example.org>\r\n\r\n",
    );
    for n in 0..300 {
        let _ = write!(raw, "{n:056}\r\n");
    }
    let header_len = raw.find("\r\n\r\n").unwrap() + 4;
    let message = FakeMessage::new(raw.clone()).with_size_short_by(55);
    let rig = Rig::start(FakeImap::profile(Profile::Dovecot), vec![message]).await;
    let mut conn = connect(rig.server.addr()).await.unwrap();
    conn.execute_ok(CommandBody::select("INBOX").unwrap())
        .await
        .unwrap();
    // Lines are 58 bytes: a chunk of the header plus 57 ends right after a CR.
    let mut sizes = AdaptiveSize::new(u64::try_from(header_len + 57).unwrap(), 0);
    let bytes = mrv_imap::fetch_message(&mut conn, 1, &mut sizes, None)
        .await
        .unwrap();
    let normalize = |s: &[u8]| String::from_utf8_lossy(s).replace("\r\n", "\n");
    assert_eq!(normalize(&bytes).len(), normalize(raw.as_bytes()).len());
    assert_eq!(bytes, raw.as_bytes());
}
