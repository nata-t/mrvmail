//! Port of `TB/mailnews/imap/test/unit/test_missingDateUsesReceived.js`:
//! a message with no `Date` header is dated by the server's arrival time
//! (Thunderbird reads the topmost `Received`; we take `INTERNALDATE`, which
//! says the same), not by the sync time.
#![allow(clippy::unwrap_used)]

mod support;

use jiff::Timestamp;
use mrv_testkit::fake_imap::model::FakeMessage;
use mrv_testkit::fake_imap::{FakeImap, Profile};
use support::Rig;

#[tokio::test]
async fn a_message_without_a_date_takes_the_internal_date() {
    let raw = "From: a@example.org\r\nSubject: No date\r\nMessage-ID: <nd@example.org>\r\n\
               Received: from relay by here; Sat, 01 Jan 2000 00:00:00 +0000\r\n\r\nbody\r\n";
    let arrived = Timestamp::from_second(946_684_800).unwrap();
    let message = FakeMessage::new(raw).with_internal_date(arrived);
    let mut rig = Rig::start(FakeImap::profile(Profile::ModernDovecot), vec![message]).await;
    rig.sync().await.unwrap();
    let date: i64 = rig
        .store
        .readers()
        .read(|c| Ok(c.query_row("SELECT date FROM messages", [], |r| r.get(0))?))
        .await
        .unwrap();
    assert_eq!(date, 946_684_800, "dateInSeconds == 946684800");
}
