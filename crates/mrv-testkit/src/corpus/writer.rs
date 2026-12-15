use std::fs::File;
use std::io::{self, BufWriter, Write};
use std::path::Path;

use jiff::Timestamp;
use serde::Serialize;

/// `corpus.json`: what was generated, for benchmarks and tests to check against.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct Manifest {
    pub seed: u64,
    pub messages: u32,
    pub threads: u32,
    pub attachments: u32,
    pub html_only: u32,
    pub non_utf8: u32,
    pub folders: Vec<FolderEntry>,
}

/// One folder: its name, its mbox file, and how many messages it holds.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct FolderEntry {
    pub name: String,
    pub file: String,
    pub messages: u32,
}

/// The folder's name: "Inbox", then "Folder 001" onwards.
#[must_use]
pub fn folder_name(folder: u32) -> String {
    if folder == 0 {
        "Inbox".into()
    } else {
        format!("Folder {folder:03}")
    }
}

// ANCHOR: mbox_writer
/// Appends messages to one mbox file the way Thunderbird writes Local Folders:
/// a `From -` line with the date, the message, a blank line. A body line that
/// starts with "From " gets a `>` so it can't be mistaken for the next message.
pub struct MboxWriter {
    out: BufWriter<File>,
}

impl MboxWriter {
    /// # Errors
    ///
    /// If the file can't be created.
    pub fn create(path: &Path) -> io::Result<Self> {
        Ok(Self {
            out: BufWriter::new(File::create(path)?),
        })
    }

    /// # Errors
    ///
    /// If the file can't be written.
    pub fn append(&mut self, date: i64, message: &[u8]) -> io::Result<()> {
        let when = Timestamp::from_second(date).unwrap_or_default();
        writeln!(self.out, "From - {}", when.strftime("%a %b %e %H:%M:%S %Y"))?;
        for line in message.split_inclusive(|b| *b == b'\n') {
            if line.starts_with(b"From ") {
                self.out.write_all(b">")?;
            }
            self.out.write_all(line)?;
        }
        self.out.write_all(b"\n")
    }

    /// # Errors
    ///
    /// If the buffered bytes can't be written.
    pub fn finish(mut self) -> io::Result<()> {
        self.out.flush()
    }
}
// ANCHOR_END: mbox_writer
