//! B5: change an open Inbox view's sort or threading, and fetch the first window.
#![allow(clippy::unwrap_used, missing_docs)]

use criterion::{Criterion, criterion_group, criterion_main};
use mrv_bench::{bench_data, largest_folder, open_core, open_first_window, switch_options};
use mrv_types::{Grouping, SortColumn, ViewOptions};

/// Each iteration moves to the next of these, so every switch changes something.
const OPTIONS: [ViewOptions; 3] = [
    ViewOptions {
        sort: SortColumn::Subject,
        descending: false,
        grouping: Grouping::Unthreaded,
    },
    ViewOptions {
        sort: SortColumn::Date,
        descending: true,
        grouping: Grouping::Threaded,
    },
    ViewOptions {
        sort: SortColumn::Date,
        descending: true,
        grouping: Grouping::Unthreaded,
    },
];

fn sort_switch(c: &mut Criterion) {
    let runtime = tokio::runtime::Runtime::new().unwrap();
    let core = open_core(&bench_data().unwrap()).unwrap();
    let folder = runtime.block_on(largest_folder(&core)).unwrap();
    let view = runtime
        .block_on(open_first_window(&core, folder, OPTIONS[2]))
        .unwrap();
    let mut next = 0;
    c.benchmark_group("B5")
        .bench_function("switch_sort_or_threading", |b| {
            b.to_async(&runtime).iter(|| {
                let options = OPTIONS[next % OPTIONS.len()];
                next += 1;
                let core = &core;
                async move { switch_options(core, view.handle, options).await.unwrap() }
            });
        });
}

criterion_group!(benches, sort_switch);
criterion_main!(benches);
