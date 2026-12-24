//! RFC 4978 COMPRESS=DEFLATE: raw DEFLATE (no zlib header) both ways, with a
//! sync flush after every write so the server sees each command at once.
use flate2::{Compress, Compression, Decompress, FlushCompress, FlushDecompress, Status};

use crate::ImapError;

pub(crate) struct Deflate {
    compress: Compress,
    decompress: Decompress,
}

impl Deflate {
    pub(crate) fn new() -> Self {
        Self {
            compress: Compress::new(Compression::default(), false),
            decompress: Decompress::new(false),
        }
    }

    /// `plain` compressed and flushed, ready to write.
    pub(crate) fn deflate(&mut self, plain: &[u8]) -> Result<Vec<u8>, ImapError> {
        let mut out = Vec::with_capacity(plain.len() / 2 + 64);
        let start = self.compress.total_in();
        loop {
            let used = consumed(self.compress.total_in() - start)?;
            out.reserve(1024);
            let status =
                self.compress
                    .compress_vec(&plain[used..], &mut out, FlushCompress::Sync)?;
            let done = consumed(self.compress.total_in() - start)? == plain.len();
            if done && out.len() < out.capacity() || status == Status::StreamEnd {
                return Ok(out);
            }
        }
    }

    /// The plain bytes of what was read.
    pub(crate) fn inflate(&mut self, compressed: &[u8]) -> Result<Vec<u8>, ImapError> {
        let mut out = Vec::with_capacity(compressed.len() * 4 + 64);
        let start = self.decompress.total_in();
        loop {
            let used = consumed(self.decompress.total_in() - start)?;
            out.reserve(16 * 1024);
            let status = self.decompress.decompress_vec(
                &compressed[used..],
                &mut out,
                FlushDecompress::Sync,
            )?;
            let done = consumed(self.decompress.total_in() - start)? == compressed.len();
            if done && out.len() < out.capacity() || status == Status::StreamEnd {
                return Ok(out);
            }
        }
    }
}

fn consumed(total: u64) -> Result<usize, ImapError> {
    usize::try_from(total).map_err(|_| ImapError::protocol("compressed stream too long"))
}

impl From<flate2::CompressError> for ImapError {
    fn from(_: flate2::CompressError) -> Self {
        Self::protocol("DEFLATE failed")
    }
}

impl From<flate2::DecompressError> for ImapError {
    fn from(_: flate2::DecompressError) -> Self {
        Self::protocol("the server's DEFLATE stream is broken")
    }
}
