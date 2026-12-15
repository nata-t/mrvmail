use std::path::PathBuf;
use std::time::Instant;

use anyhow::ensure;
use clap::{Args, Subcommand};
use mrv_testkit::corpus::{CorpusSpec, Manifest, generate_corpus};

/// `mrv corpus …`
#[derive(Debug, Subcommand)]
pub enum CorpusCommand {
    /// Write the benchmark corpus: one mbox per folder and corpus.json
    Generate(GenerateArgs),
}

/// The corpus's size and seed. The defaults are the standard corpus the
/// performance budgets are measured on (13-performance-budgets).
#[derive(Debug, Args)]
pub struct GenerateArgs {
    /// Messages in all
    #[arg(long, default_value_t = CorpusSpec::standard(0).messages)]
    pub messages: u32,
    /// Folders in all, the Inbox included
    #[arg(long, default_value_t = CorpusSpec::standard(0).folders)]
    pub folders: u32,
    /// Messages in the Inbox [default: 200000, or every message if fewer]
    #[arg(long)]
    pub inbox: Option<u32>,
    /// The same seed writes the same bytes
    #[arg(long, default_value_t = 42)]
    pub seed: u64,
    /// The folder to write into; created if missing
    #[arg(long)]
    pub out: PathBuf,
}

impl GenerateArgs {
    /// The spec these flags ask for, if it makes sense.
    ///
    /// # Errors
    ///
    /// If there are no folders or the Inbox would hold more than every message.
    pub fn spec(&self) -> anyhow::Result<CorpusSpec> {
        ensure!(self.folders >= 1, "--folders must be at least 1");
        let standard = CorpusSpec::standard(self.seed).inbox.min(self.messages);
        let inbox = self.inbox.unwrap_or(standard);
        ensure!(inbox <= self.messages, "--inbox can't exceed --messages");
        Ok(CorpusSpec {
            messages: self.messages,
            folders: self.folders,
            inbox,
            seed: self.seed,
        })
    }
}

// ANCHOR: corpus_generate
/// Runs a `corpus` subcommand and prints what it wrote.
pub fn run(command: CorpusCommand) -> anyhow::Result<()> {
    let CorpusCommand::Generate(args) = command;
    let spec = args.spec()?;
    let started = Instant::now();
    let manifest = generate_corpus(&spec, &args.out)?;
    println!("{}", summary(&manifest, started.elapsed().as_secs_f64()));
    println!("wrote {}", args.out.display());
    Ok(())
}
// ANCHOR_END: corpus_generate

fn summary(manifest: &Manifest, seconds: f64) -> String {
    let folders = manifest.folders.len();
    let plural = if folders == 1 { "" } else { "s" };
    format!(
        "{} messages in {folders} folder{plural}, {} threads ({} with attachments, {} HTML-only, {} non-UTF-8), seed {}, in {seconds:.1} s",
        manifest.messages,
        manifest.threads,
        manifest.attachments,
        manifest.html_only,
        manifest.non_utf8,
        manifest.seed,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(messages: u32, folders: u32, inbox: Option<u32>) -> GenerateArgs {
        GenerateArgs {
            messages,
            folders,
            inbox,
            seed: 42,
            out: PathBuf::new(),
        }
    }

    #[test]
    fn defaults_are_the_standard_corpus() {
        let standard = CorpusSpec::standard(42);
        assert_eq!(
            args(standard.messages, standard.folders, None)
                .spec()
                .unwrap(),
            standard
        );
    }

    #[test]
    fn impossible_sizes_are_refused() {
        assert!(args(10, 0, None).spec().is_err());
        assert!(args(10, 2, Some(11)).spec().is_err());
    }

    #[test]
    fn a_small_corpus_puts_every_message_in_the_inbox_by_default() {
        assert_eq!(args(100_000, 1, None).spec().unwrap().inbox, 100_000);
    }

    #[test]
    fn generating_writes_the_mboxes_and_the_manifest() {
        let dir = tempfile::tempdir().unwrap();
        let generate = GenerateArgs {
            out: dir.path().to_owned(),
            ..args(200, 3, Some(120))
        };
        run(CorpusCommand::Generate(generate)).unwrap();
        for file in [
            "Inbox.mbox",
            "Folder 001.mbox",
            "Folder 002.mbox",
            "corpus.json",
        ] {
            assert!(dir.path().join(file).is_file(), "{file}");
        }
    }
}
