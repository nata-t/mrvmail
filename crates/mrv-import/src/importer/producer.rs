use std::fs::File;
use std::io::BufReader;
use std::path::PathBuf;

use mrv_mailbox::{PrepareContext, PreparedMessage, RawMessage, prepare_all};
use mrv_store::BlobStore;
use mrv_types::{CancelToken, MessageFlags};
use tokio::sync::mpsc;

use super::plan::{Content, PlannedFolder};
use crate::{ImportError, MboxReader, read_eml, read_maildir_message};

/// Messages per chunk, matching ingest's transaction size.
const CHUNK_MESSAGES: usize = 1_000;
/// A chunk also closes at this many raw bytes, so huge messages don't pile
/// up in memory.
const CHUNK_BYTES: u64 = 64 * 1024 * 1024;

/// Prepared messages for one folder, ready to commit.
pub struct Chunk {
    pub folder: usize,
    pub messages: Vec<PreparedMessage>,
    pub bytes: u64,
}

pub type ChunkSender = mpsc::Sender<Result<Chunk, ImportError>>;

/// Reads and prepares every planned folder on the calling (blocking) thread,
/// sending chunks as they fill. Stops early when cancelled or when the
/// receiver is gone; sends the first error and stops.
pub struct Producer {
    pub blobs: BlobStore,
    pub ctx: PrepareContext,
    pub cancel: CancelToken,
    pub tx: ChunkSender,
}

impl Producer {
    // ANCHOR: producer_run
    pub fn run(self, folders: Vec<PlannedFolder>) {
        for (index, folder) in folders.into_iter().enumerate() {
            let mut chunk = Pending {
                producer: &self,
                folder: index,
                raws: Vec::new(),
                bytes: 0,
            };
            let read = match folder.content {
                Content::Mbox(path) => read_mbox(&mut chunk, path),
                Content::Eml(files) => {
                    read_files(&mut chunk, files, |p| Ok(read_eml(p)?.raw.into()))
                }
                Content::Maildir(files) => read_files(&mut chunk, files, |p| {
                    let m = read_maildir_message(p)?;
                    Ok(RawMessage {
                        raw: m.raw,
                        fallback_date: None,
                        flags: m.flags,
                    })
                }),
            };
            let finished = read.and_then(|go_on| Ok(go_on && chunk.flush()?));
            match finished {
                Ok(true) => {}
                Ok(false) => return,
                Err(error) => return drop(self.tx.blocking_send(Err(error))),
            }
        }
    }
    // ANCHOR_END: producer_run

    fn stopped(&self) -> bool {
        self.cancel.is_cancelled() || self.tx.is_closed()
    }
}

/// Raw messages waiting to be prepared for one folder.
struct Pending<'a> {
    producer: &'a Producer,
    folder: usize,
    raws: Vec<RawMessage>,
    bytes: u64,
}

impl Pending<'_> {
    /// Adds a message; returns whether to keep reading.
    fn push(&mut self, raw: RawMessage) -> Result<bool, ImportError> {
        self.bytes += raw.raw.len() as u64;
        self.raws.push(raw);
        if self.raws.len() >= CHUNK_MESSAGES || self.bytes >= CHUNK_BYTES {
            return self.flush();
        }
        Ok(!self.producer.stopped())
    }

    /// Prepares and sends what is pending; returns whether to keep going.
    fn flush(&mut self) -> Result<bool, ImportError> {
        if self.producer.stopped() {
            return Ok(false);
        }
        let raws = std::mem::take(&mut self.raws);
        let bytes = std::mem::take(&mut self.bytes);
        let p = self.producer;
        let messages = prepare_all(&raws, &p.blobs, &p.ctx)
            .into_iter()
            .collect::<Result<_, _>>()?;
        let chunk = Chunk {
            folder: self.folder,
            messages,
            bytes,
        };
        Ok(p.tx.blocking_send(Ok(chunk)).is_ok())
    }
}

fn read_mbox(chunk: &mut Pending<'_>, path: PathBuf) -> Result<bool, ImportError> {
    let file = BufReader::with_capacity(1 << 16, File::open(path)?);
    for message in MboxReader::new(file) {
        let message = message?;
        let raw = RawMessage {
            raw: message.raw,
            fallback_date: message.envelope_date,
            flags: MessageFlags::default(),
        };
        if !chunk.push(raw)? {
            return Ok(false);
        }
    }
    Ok(true)
}

fn read_files(
    chunk: &mut Pending<'_>,
    files: Vec<PathBuf>,
    read: impl Fn(&std::path::Path) -> Result<RawMessage, ImportError>,
) -> Result<bool, ImportError> {
    for path in files {
        if !chunk.push(read(&path)?)? {
            return Ok(false);
        }
    }
    Ok(true)
}
