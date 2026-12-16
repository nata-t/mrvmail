//! B7 in small: import a 2,000-message corpus into a fresh data folder. The
//! full figure comes from `mrv-bench import`, a single timed run on the
//! prepared corpus, which the report projects to 500,000 messages.
#![allow(clippy::unwrap_used, missing_docs)]

use criterion::{BatchSize, Criterion, criterion_group, criterion_main};
use mrv_bench::timed_import;
use mrv_testkit::corpus::{CorpusSpec, generate_corpus};

fn import(c: &mut Criterion) {
    let runtime = tokio::runtime::Runtime::new().unwrap();
    let corpus = tempfile::tempdir().unwrap();
    let spec = CorpusSpec {
        messages: 2_000,
        folders: 1,
        inbox: 2_000,
        seed: 42,
    };
    generate_corpus(&spec, corpus.path()).unwrap();
    let source = corpus.path();
    let mut group = c.benchmark_group("B7");
    group.sample_size(10);
    group.bench_function("import_2000", |b| {
        b.to_async(&runtime).iter_batched(
            || tempfile::tempdir().unwrap(),
            |data| async move { timed_import(source, data.path()).await.unwrap() },
            BatchSize::PerIteration,
        );
    });
    group.finish();
}

criterion_group!(benches, import);
criterion_main!(benches);
