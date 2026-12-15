//! The corpus generator: the same seed writes the same bytes.
#![allow(clippy::unwrap_used)]

use std::fs;
use std::path::Path;

use mrv_testkit::corpus::{CorpusSpec, generate_corpus};

const SPEC: CorpusSpec = CorpusSpec {
    messages: 1_000,
    folders: 4,
    inbox: 400,
    seed: 42,
};

fn files(dir: &Path) -> Vec<(String, Vec<u8>)> {
    let mut files: Vec<_> = fs::read_dir(dir)
        .unwrap()
        .map(|entry| {
            let path = entry.unwrap().path();
            let name = path.file_name().unwrap().to_string_lossy().into_owned();
            (name, fs::read(&path).unwrap())
        })
        .collect();
    files.sort();
    files
}

// ANCHOR: byte_identical
#[test]
fn the_same_seed_writes_byte_identical_files() {
    let (first, second) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    generate_corpus(&SPEC, first.path()).unwrap();
    generate_corpus(&SPEC, second.path()).unwrap();
    let (a, b) = (files(first.path()), files(second.path()));
    assert_eq!(a.len(), 5, "four mboxes and corpus.json");
    // A bool, so a failure doesn't print two copies of every mbox.
    let identical = a == b;
    assert!(identical, "the two runs differ");
}
// ANCHOR_END: byte_identical

#[test]
fn another_seed_writes_different_mail() {
    let (first, second) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    generate_corpus(&SPEC, first.path()).unwrap();
    generate_corpus(&CorpusSpec { seed: 7, ..SPEC }, second.path()).unwrap();
    let differ = files(first.path()) != files(second.path());
    assert!(differ, "another seed wrote the same files");
}

#[test]
fn the_manifest_matches_the_spec_and_the_mboxes() {
    let dir = tempfile::tempdir().unwrap();
    let manifest = generate_corpus(&SPEC, dir.path()).unwrap();
    let inbox = &manifest.folders[0];
    assert_eq!((inbox.name.as_str(), inbox.messages), ("Inbox", 400));
    let total: u32 = manifest.folders.iter().map(|f| f.messages).sum();
    assert_eq!(total, 1_000);
    for folder in &manifest.folders {
        let mbox = fs::read(dir.path().join(&folder.file)).unwrap();
        let froms = mbox
            .split(|b| *b == b'\n')
            .filter(|l| l.starts_with(b"From - "))
            .count();
        assert_eq!(
            u32::try_from(froms).unwrap(),
            folder.messages,
            "{}",
            folder.name
        );
    }
    // Shares within a few points of 20%, 30% and 10% (HTML-only excludes legacy charsets).
    assert!(
        (150..=250).contains(&manifest.attachments),
        "{}",
        manifest.attachments
    );
    assert!(
        (220..=330).contains(&manifest.html_only),
        "{}",
        manifest.html_only
    );
    assert!(
        (60..=140).contains(&manifest.non_utf8),
        "{}",
        manifest.non_utf8
    );
    // About 3.4 messages a thread.
    assert!(
        (200..=450).contains(&manifest.threads),
        "{}",
        manifest.threads
    );
}
