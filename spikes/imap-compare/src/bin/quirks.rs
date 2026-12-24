//! Runs every fixture through both parsers, fed chunk by chunk, as the
//! clients would see it from the socket.
use std::pin::Pin;
use std::task::{Context, Poll};

use imap_compare::fixtures::{self, Fixture};
use imap_next::client::{Client, Event, Options};
use imap_next::{Interrupt, Io, State};
use tokio::io::{AsyncRead, AsyncWrite, ReadBuf};

fn short(text: String) -> String {
    if text.len() > 160 { format!("{}… ({} chars)", &text[..160], text.len()) } else { text }
}

fn run_next(fixture: &Fixture, max_response_size: u32) -> Vec<String> {
    let mut options = Options::default();
    options.max_response_size = max_response_size;
    let mut client = Client::new(options);
    client.enqueue_input(b"* OK ready\r\n");
    let mut out = vec![];
    let mut chunks = fixture.chunks.iter();
    loop {
        match client.next() {
            Ok(Event::GreetingReceived { .. }) => {}
            Ok(event) => out.push(short(format!("{event:?}"))),
            Err(Interrupt::Io(Io::NeedMoreInput)) => match chunks.next() {
                Some(chunk) => client.enqueue_input(chunk),
                None => return out,
            },
            Err(Interrupt::Io(Io::Output(_))) => {}
            // Keep going: the line is discarded, the next one may parse.
            Err(Interrupt::Error(error)) => out.push(short(format!("ERROR {error:?}"))),
        }
    }
}

/// Hands async-imap one chunk per read, as a socket would.
#[derive(Debug)]
struct Chunks(Vec<Vec<u8>>);

impl AsyncRead for Chunks {
    fn poll_read(mut self: Pin<&mut Self>, _: &mut Context<'_>, buf: &mut ReadBuf<'_>) -> Poll<std::io::Result<()>> {
        if !self.0.is_empty() {
            let mut chunk = self.0.remove(0);
            if chunk.len() > buf.remaining() {
                let rest = chunk.split_off(buf.remaining());
                self.0.insert(0, rest);
            }
            buf.put_slice(&chunk);
        }
        Poll::Ready(Ok(()))
    }
}

impl AsyncWrite for Chunks {
    fn poll_write(self: Pin<&mut Self>, _: &mut Context<'_>, buf: &[u8]) -> Poll<std::io::Result<usize>> {
        Poll::Ready(Ok(buf.len()))
    }
    fn poll_flush(self: Pin<&mut Self>, _: &mut Context<'_>) -> Poll<std::io::Result<()>> {
        Poll::Ready(Ok(()))
    }
    fn poll_shutdown(self: Pin<&mut Self>, _: &mut Context<'_>) -> Poll<std::io::Result<()>> {
        Poll::Ready(Ok(()))
    }
}

async fn run_async(fixture: &Fixture) -> Vec<String> {
    let mut client = async_imap::Client::new(Chunks(fixture.chunks.clone()));
    let mut out = vec![];
    for _ in 0..8 {
        match client.read_response().await {
            Ok(Some(data)) => out.push(short(format!("{:?}", data.parsed()))),
            Ok(None) => return out,
            Err(error) => out.push(short(format!("ERROR {error}"))),
        }
    }
    out
}

/// The fix path imap-next leaves open: rewrite the discarded line and
/// decode it again with imap-codec's `ResponseCodec`.
fn reparse(line: &[u8]) -> String {
    use imap_codec::ResponseCodec;
    use imap_codec::decode::Decoder;
    let text = String::from_utf8_lossy(line)
        .replace("MODSEQ (", " MODSEQ (")
        .replace("  MODSEQ", " MODSEQ")
        .replacen("* XLIST ", "* LIST ", 1);
    match ResponseCodec::default().decode(text.as_bytes()) {
        Ok((_, response)) => short(format!("{response:?}")),
        Err(error) => short(format!("ERROR {error:?}")),
    }
}

#[tokio::main(flavor = "current_thread")]
async fn main() {
    println!("== rewrite and decode again");
    println!("  {}", reparse(b"* 1 FETCH (UID 5MODSEQ (7) FLAGS (\\Seen))\r\n"));
    println!("  {}", reparse(b"* XLIST (\\HasNoChildren \\AllMail) \"/\" \"[Gmail]/All Mail\"\r\n"));
    for fixture in fixtures::all() {
        println!("== {}", fixture.name);
        for line in run_next(&fixture, Options::default().max_response_size) {
            println!("  next : {line}");
        }
        if fixture.name == "100 kB line" {
            // Thunderbird's mailnews.max_response_line_length is 64 kB.
            for line in run_next(&fixture, 64 * 1024) {
                println!("  next (64 kB limit): {line}");
            }
        }
        for line in run_async(&fixture).await {
            println!("  async: {line}");
        }
    }
}
