//! B8 and B9 in small, on the fake `ModernDovecot`: the first header sync
//! of a 2,000-message INBOX into a fresh store, and the QRESYNC sync that
//! follows when nothing changed. The full figures, a 50k Inbox on the local
//! Dovecot, come from `mrv-bench imap-sync` (`just bench-imap`).
#![allow(clippy::unwrap_used, missing_docs)]

use std::time::{Duration, Instant};

use criterion::{Criterion, criterion_group, criterion_main};
use mrv_bench::fake_rig;

const MESSAGES: u32 = 2_000;

fn imap_sync(c: &mut Criterion) {
    let runtime = tokio::runtime::Runtime::new().unwrap();
    let mut group = c.benchmark_group("B8");
    group.sample_size(10);
    group.bench_function("first_header_sync_2000", |b| {
        b.to_async(&runtime).iter_custom(|iters| async move {
            let mut total = Duration::ZERO;
            for _ in 0..iters {
                let (server, mut rig) = fake_rig(MESSAGES).await.unwrap();
                let start = Instant::now();
                let stats = rig.sync().await.unwrap();
                total += start.elapsed();
                assert_eq!(stats.added, u64::from(MESSAGES));
                drop(server);
            }
            total
        });
    });
    group.finish();

    let (_server, mut rig) = runtime.block_on(fake_rig(MESSAGES)).unwrap();
    runtime.block_on(rig.sync()).unwrap();
    c.benchmark_group("B9").bench_function("noop_qresync", |b| {
        b.iter(|| {
            let stats = runtime.block_on(rig.sync()).unwrap();
            assert_eq!(
                (stats.added, stats.vanished, stats.flags_changed),
                (0, 0, 0)
            );
        });
    });
}

criterion_group!(benches, imap_sync);
criterion_main!(benches);
