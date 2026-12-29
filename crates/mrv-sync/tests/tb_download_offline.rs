//! Port of `TB/mailnews/imap/test/unit/test_downloadOffline.js`: after
//! "download all for offline", every message has its body, including one
//! whose size the server over-reports, and each opens from the local copy.
#![allow(clippy::unwrap_used)]

mod support;

use mrv_jobs::JobHandler;
use mrv_store::BlobHash;
use mrv_testkit::fake_imap::{FakeImap, Profile};
use support::{Rig, message, prefetch};

#[tokio::test]
async fn download_all_for_offline_stores_every_body_and_reads_it_back() {
    let over_reported = {
        let mut m = message(2, 3);
        m.reported_size = Some(5_000);
        m
    };
    let mut rig = Rig::start(
        FakeImap::profile(Profile::ModernDovecot),
        vec![message(1, 3), over_reported],
    )
    .await;
    rig.sync().await.unwrap();
    let (job, row, ctx) = prefetch(&rig);
    job.run(row, ctx).await.unwrap();
    let rows: Vec<(i64, String)> = rig
        .store
        .readers()
        .read(|c| {
            let mut stmt = c.prepare("SELECT body_state, blob_hash FROM messages ORDER BY id")?;
            Ok(stmt
                .query_map([], |r| Ok((r.get(0)?, r.get(1)?)))?
                .collect::<Result<_, _>>()?)
        })
        .await
        .unwrap();
    assert_eq!(rows.len(), 2);
    for (state, hash) in rows {
        assert_eq!(state, 3, "every message has the Offline flag");
        let raw = rig
            .store
            .blobs()
            .get(&hash.parse::<BlobHash>().unwrap())
            .unwrap();
        assert!(raw.starts_with(b"From: a"), "readable with localOnly");
    }
}
