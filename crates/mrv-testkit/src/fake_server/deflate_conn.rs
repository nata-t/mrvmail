//! A connection after COMPRESS=DEFLATE (RFC 4978; `startCompression` in
//! `Maild.sys.mjs`): raw DEFLATE both ways, flushed after every write.
use std::io;

use flate2::{Compress, Compression, Decompress, FlushCompress, FlushDecompress};

use super::conn::{Conn, MAX_LINE};

pub(crate) struct DeflateConn {
    inner: Conn,
    /// Inflated bytes not read yet.
    plain: Vec<u8>,
    compress: Compress,
    decompress: Decompress,
}

impl DeflateConn {
    /// Writes `last_plain` (the `OK` to COMPRESS) and the first, empty
    /// DEFLATE block in one write, as Dovecot does, then compresses.
    pub(crate) async fn start(mut inner: Conn, last_plain: &[u8]) -> io::Result<Self> {
        let mut compress = Compress::new(Compression::default(), false);
        let mut first = last_plain.to_vec();
        first.extend(deflate(&mut compress, &[])?);
        inner.raw_write(&first).await?;
        Ok(Self {
            inner,
            plain: Vec::new(),
            compress,
            decompress: Decompress::new(false),
        })
    }

    pub(crate) fn is_tls(&self) -> bool {
        self.inner.is_tls()
    }

    /// Inflates one read into `plain`; `false` when the client hung up.
    async fn fill(&mut self) -> io::Result<bool> {
        let mut buffer = vec![0; 16 * 1024];
        let read = self.inner.raw_read(&mut buffer).await?;
        if read == 0 {
            return Ok(false);
        }
        let mut out = Vec::with_capacity(read * 4);
        let start = self.decompress.total_in();
        while usize::try_from(self.decompress.total_in() - start).map_err(io::Error::other)? < read
        {
            let used =
                usize::try_from(self.decompress.total_in() - start).map_err(io::Error::other)?;
            out.reserve(16 * 1024);
            self.decompress
                .decompress_vec(&buffer[used..read], &mut out, FlushDecompress::Sync)
                .map_err(io::Error::other)?;
        }
        self.plain.extend(out);
        Ok(true)
    }

    pub(crate) async fn read_raw_line(&mut self) -> io::Result<Option<Vec<u8>>> {
        loop {
            if let Some(end) = self.plain.iter().position(|&b| b == b'\n') {
                return Ok(Some(self.plain.drain(..=end).collect()));
            }
            let too_long = self.plain.len() as u64 > MAX_LINE;
            if too_long || !self.fill().await? {
                return Ok((!self.plain.is_empty()).then(|| std::mem::take(&mut self.plain)));
            }
        }
    }

    pub(crate) async fn read_bytes(&mut self, len: usize) -> io::Result<Vec<u8>> {
        while self.plain.len() < len {
            if !self.fill().await? {
                return Err(io::ErrorKind::UnexpectedEof.into());
            }
        }
        Ok(self.plain.drain(..len).collect())
    }

    pub(crate) async fn write_bytes(&mut self, bytes: &[u8]) -> io::Result<()> {
        let compressed = deflate(&mut self.compress, bytes)?;
        self.inner.raw_write(&compressed).await
    }
}

fn deflate(compress: &mut Compress, plain: &[u8]) -> io::Result<Vec<u8>> {
    let mut out = Vec::with_capacity(plain.len() + 64);
    let start = compress.total_in();
    loop {
        let used = usize::try_from(compress.total_in() - start).map_err(io::Error::other)?;
        out.reserve(1024);
        compress
            .compress_vec(&plain[used..], &mut out, FlushCompress::Sync)
            .map_err(io::Error::other)?;
        let done =
            usize::try_from(compress.total_in() - start).map_err(io::Error::other)? == plain.len();
        if done && out.len() < out.capacity() {
            return Ok(out);
        }
    }
}
