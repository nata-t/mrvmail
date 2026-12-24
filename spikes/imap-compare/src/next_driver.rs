//! An I/O driver for imap-next's sans-IO `Client`: TLS from tokio-rustls,
//! plus RFC 4978 raw DEFLATE once COMPRESS is accepted.
use anyhow::{Result, bail};
use flate2::{Compress, Compression, Decompress, FlushCompress, FlushDecompress};
use imap_next::client::{Client, Event};
use imap_next::{Interrupt, Io, State};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;
use tokio_rustls::client::TlsStream;

pub struct Driver {
    io: TlsStream<TcpStream>,
    deflate: Option<(Compress, Decompress)>,
    pub bytes_on_wire: usize,
}

impl Driver {
    pub fn new(io: TlsStream<TcpStream>) -> Self {
        Self { io, deflate: None, bytes_on_wire: 0 }
    }

    /// Switch both directions to DEFLATE (after the tagged OK to COMPRESS).
    pub fn start_compression(&mut self) {
        self.deflate = Some((Compress::new(Compression::default(), false), Decompress::new(false)));
    }

    pub async fn next(&mut self, client: &mut Client) -> Result<Event> {
        loop {
            match client.next() {
                Ok(event) => return Ok(event),
                Err(Interrupt::Io(Io::Output(bytes))) => self.write(&bytes).await?,
                Err(Interrupt::Io(Io::NeedMoreInput)) => {
                    let bytes = self.read().await?;
                    client.enqueue_input(&bytes);
                }
                Err(Interrupt::Error(error)) => bail!("imap-next: {error:?}"),
            }
        }
    }

    /// Bytes the client didn't produce (to try commands imap-types can't express).
    pub async fn write(&mut self, plain: &[u8]) -> Result<()> {
        let wire = match &mut self.deflate {
            Some((compress, _)) => deflate(compress, plain)?,
            None => plain.to_vec(),
        };
        self.bytes_on_wire += wire.len();
        self.io.write_all(&wire).await?;
        Ok(self.io.flush().await?)
    }

    async fn read(&mut self) -> Result<Vec<u8>> {
        let mut buf = vec![0; 16 * 1024];
        let n = self.io.read(&mut buf).await?;
        if n == 0 {
            bail!("connection closed");
        }
        self.bytes_on_wire += n;
        buf.truncate(n);
        match &mut self.deflate {
            Some((_, decompress)) => inflate(decompress, &buf),
            None => Ok(buf),
        }
    }
}

fn deflate(compress: &mut Compress, input: &[u8]) -> Result<Vec<u8>> {
    let mut out = Vec::with_capacity(input.len() + 64);
    let start = compress.total_in();
    loop {
        let consumed = usize::try_from(compress.total_in() - start)?;
        out.reserve(256);
        compress.compress_vec(&input[consumed..], &mut out, FlushCompress::Sync)?;
        if usize::try_from(compress.total_in() - start)? == input.len() && out.len() < out.capacity() {
            return Ok(out);
        }
    }
}

fn inflate(decompress: &mut Decompress, input: &[u8]) -> Result<Vec<u8>> {
    let mut out = Vec::with_capacity(input.len() * 4);
    let start = decompress.total_in();
    loop {
        let consumed = usize::try_from(decompress.total_in() - start)?;
        out.reserve(4096);
        decompress.decompress_vec(&input[consumed..], &mut out, FlushDecompress::Sync)?;
        if usize::try_from(decompress.total_in() - start)? == input.len() && out.len() < out.capacity() {
            return Ok(out);
        }
    }
}
