//! Port of `TB/mailnews/imap/test/unit/test_autosync_date_constraints.js`:
//! with `autosync_max_age_days` 4, messages 2 days old are downloaded and
//! those 8 and 10 days old are left alone.
#![allow(clippy::unwrap_used)]

mod support;

use jiff::{Timestamp, ToSpan};
use mrv_jobs::JobHandler;
use mrv_store::{SettingScope, set_setting};
use mrv_testkit::fake_imap::model::FakeMessage;
use mrv_testkit::fake_imap::{FakeImap, Profile};
use support::{Rig, prefetch};

fn aged(n: u32, days: i64) -> FakeMessage {
    let when = Timestamp::now()
        .checked_sub((days * 24 + 1).hours())
        .unwrap();
    let date = when.strftime("%a, %d %b %Y %H:%M:%S +0000");
    FakeMessage::new(format!(
        "From: a{n}@example.org\r\nSubject: {days} days old\r\nMessage-ID: <age{n}@example.org>\r\n\
         Date: {date}\r\n\r\nbody\r\n"
    ))
    .with_internal_date(when)
}

#[tokio::test]
async fn messages_past_the_age_limit_are_not_downloaded() {
    let mut rig = Rig::start(
        FakeImap::profile(Profile::ModernDovecot),
        vec![aged(1, 2), aged(2, 8), aged(3, 10)],
    )
    .await;
    rig.sync().await.unwrap();
    let account = rig.folder.account;
    rig.store
        .writer()
        .write(move |tx| {
            set_setting(
                tx,
                &SettingScope::Account(account),
                "sync.prefetch_max_age_days",
                "4",
            )
        })
        .await
        .unwrap();
    let (job, row, ctx) = prefetch(&rig);
    job.run(row, ctx).await.unwrap();
    let states: Vec<(u32, i64)> = rig
        .store
        .readers()
        .read(|c| {
            let mut stmt = c.prepare(
                "SELECT l.remote_uid, m.body_state FROM messages m JOIN message_locations l ON l.message_id = m.id ORDER BY l.remote_uid",
            )?;
            Ok(stmt.query_map([], |r| Ok((r.get(0)?, r.get(1)?)))?.collect::<Result<_, _>>()?)
        })
        .await
        .unwrap();
    assert_eq!(
        states,
        vec![(1, 3), (2, 1), (3, 1)],
        "only the 2-day-old message is offline"
    );
}
