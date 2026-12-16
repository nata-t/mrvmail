//! B3: open the corpus's Inbox and fetch its first window of rows.
#![allow(clippy::unwrap_used, missing_docs)]

use criterion::{Criterion, criterion_group, criterion_main};
use mrv_bench::{bench_data, largest_folder, open_core, open_first_window};
use mrv_types::{Grouping, SortColumn, ViewOptions};

const NEWEST_FIRST: ViewOptions = ViewOptions {
    sort: SortColumn::Date,
    descending: true,
    grouping: Grouping::Unthreaded,
};

fn open_view(c: &mut Criterion) {
    let runtime = tokio::runtime::Runtime::new().unwrap();
    let core = open_core(&bench_data().unwrap()).unwrap();
    let folder = runtime.block_on(largest_folder(&core)).unwrap();
    c.benchmark_group("B3")
        .bench_function("open_first_window", |b| {
            b.to_async(&runtime).iter(|| async {
                let view = open_first_window(&core, folder, NEWEST_FIRST)
                    .await
                    .unwrap();
                core.mailbox().views().close_view(view.handle).await;
            });
        });
}

criterion_group!(benches, open_view);
criterion_main!(benches);
