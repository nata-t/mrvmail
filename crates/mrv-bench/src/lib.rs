//! Benchmarks for the performance budgets (13-performance-budgets): the
//! scenarios the Criterion benches time, the timed import, and the report.
#![cfg_attr(test, allow(clippy::unwrap_used, clippy::expect_used))]

pub mod folder_refresh;
pub mod imap_sync;
pub mod import_run;
pub mod machine;
pub mod report;
pub mod scenarios;

pub use folder_refresh::{RefreshTiming, refresh_dovecot, refresh_fake};
pub use imap_sync::{NOOP_RUNS, SyncRig, SyncTiming, dovecot_rig, fake_rig, timed_dovecot_sync};
pub use import_run::{ImportRun, timed_import};
pub use scenarios::new_mail_latency::{
    LATENCY_BUDGET_MS, LATENCY_RUNS, LatencyTiming, new_mail_latency, percentile,
};
pub use scenarios::{
    BenchView, DATA_ENV, FIRST_WINDOW, bench_data, largest_folder, open_core, open_first_window,
    switch_options,
};
