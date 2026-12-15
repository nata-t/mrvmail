//! The benchmark corpus (13-performance-budgets): made-up mail with real
//! threads, attachments, HTML and legacy charsets, the same bytes for the
//! same seed.

mod charsets;
mod message_builder;
mod people;
mod spec;
mod threads;
mod writer;

use std::fs;
use std::io;
use std::path::Path;

use rand::{RngExt, SeedableRng};
use rand_chacha::ChaCha8Rng;

pub use charsets::{CHARSETS, Charset};
pub use message_builder::{Dress, build_message, message_id};
pub use spec::{
    ATTACHMENT_PERCENT, CorpusSpec, HTML_ONLY_PERCENT, MAX_THREAD_LEN, NEWEST, NON_UTF8_PERCENT,
    YEARS,
};
pub use threads::Planned;
pub use writer::{FolderEntry, Manifest, MboxWriter, folder_name};

/// How many people write and receive the corpus's mail.
const PEOPLE: usize = 400;

/// Decides one message's dress from the random stream.
fn dress(rng: &mut ChaCha8Rng) -> Dress {
    let html_only = rng.random_ratio(HTML_ONLY_PERCENT, 100);
    let attachment = rng.random_ratio(ATTACHMENT_PERCENT, 100);
    let legacy = rng.random_ratio(NON_UTF8_PERCENT, 100);
    let charset = CHARSETS.get(rng.random_range(0..CHARSETS.len()));
    Dress {
        html_only: html_only && !legacy,
        attachment,
        charset: if legacy { charset } else { None },
    }
}

// ANCHOR: generate_corpus
/// Writes one mbox per folder and `corpus.json` into `out`. All randomness
/// comes from `ChaCha8Rng::seed_from_u64(seed)`, drawn in a fixed order, so
/// the same spec writes byte-identical files on every machine.
///
/// # Errors
///
/// If `out` can't be created or a file can't be written.
pub fn generate_corpus(spec: &CorpusSpec, out: &Path) -> io::Result<Manifest> {
    let mut rng = ChaCha8Rng::seed_from_u64(spec.seed);
    let people = people::people(&mut rng, PEOPLE);
    let planned = threads::plan_threads(&mut rng, spec, people.len());
    let dresses: Vec<Dress> = planned.iter().map(|_| dress(&mut rng)).collect();
    fs::create_dir_all(out)?;
    let mut manifest = Manifest {
        seed: spec.seed,
        messages: spec.messages,
        threads: planned.last().map_or(0, |m| m.thread + 1),
        ..Manifest::default()
    };
    let corpus = Corpus {
        planned: &planned,
        dresses: &dresses,
        people: &people,
        seed: spec.seed,
    };
    for folder in 0..spec.folders {
        let entry = write_folder(out, folder, &corpus)?;
        if entry.messages > 0 {
            manifest.folders.push(entry);
        }
    }
    count_dress(&mut manifest, &dresses);
    let json = serde_json::to_vec_pretty(&manifest).map_err(io::Error::other)?;
    fs::write(out.join("corpus.json"), json)?;
    Ok(manifest)
}
// ANCHOR_END: generate_corpus

/// Everything generated, ready to write.
struct Corpus<'a> {
    planned: &'a [Planned],
    dresses: &'a [Dress],
    people: &'a [people::Person],
    seed: u64,
}

/// One folder's mbox, its messages oldest first, as a mail program files them.
fn write_folder(out: &Path, folder: u32, corpus: &Corpus<'_>) -> io::Result<FolderEntry> {
    let planned = corpus.planned;
    let mut members: Vec<usize> = (0..planned.len())
        .filter(|&i| planned[i].folder == folder)
        .collect();
    members.sort_by_key(|&i| (planned[i].date, planned[i].id));
    let name = folder_name(folder);
    let file = format!("{name}.mbox");
    let mut mbox = MboxWriter::create(&out.join(&file))?;
    for &i in &members {
        let bytes = build_message(&planned[i], corpus.people, corpus.dresses[i], corpus.seed)?;
        mbox.append(planned[i].date, &bytes)?;
    }
    mbox.finish()?;
    let messages = u32::try_from(members.len()).unwrap_or(u32::MAX);
    Ok(FolderEntry {
        name,
        file,
        messages,
    })
}

fn count_dress(manifest: &mut Manifest, dresses: &[Dress]) {
    let count = |f: fn(&Dress) -> bool| {
        u32::try_from(dresses.iter().filter(|d| f(d)).count()).unwrap_or(u32::MAX)
    };
    manifest.attachments = count(|d| d.attachment);
    manifest.html_only = count(|d| d.html_only);
    manifest.non_utf8 = count(|d| d.charset.is_some());
}
