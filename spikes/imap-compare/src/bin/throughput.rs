//! Parse 100k FETCH lines (the shape of a Phase 9 flag sync) through both
//! parsers, fed in 16 kB chunks.
use std::time::Instant;

use imap_next::client::{Client, Event, Options};
use imap_next::{Interrupt, Io, State};

fn lines(count: u32) -> Vec<Vec<u8>> {
    let mut all = Vec::new();
    for n in 1..=count {
        all.extend(format!("* {n} FETCH (UID {n} FLAGS (\\Seen $Junk) MODSEQ ({}))\r\n", n + 1000).bytes());
    }
    all.chunks(16 * 1024).map(<[u8]>::to_vec).collect()
}

fn next(chunks: &[Vec<u8>]) -> usize {
    let mut client = Client::new(Options::default());
    client.enqueue_input(b"* OK ready\r\n");
    let (mut count, mut chunks) = (0, chunks.iter());
    loop {
        match client.next() {
            Ok(Event::DataReceived { .. }) => count += 1,
            Ok(_) | Err(Interrupt::Io(Io::Output(_))) => {}
            Err(Interrupt::Io(Io::NeedMoreInput)) => match chunks.next() {
                Some(chunk) => client.enqueue_input(chunk),
                None => return count,
            },
            Err(Interrupt::Error(e)) => panic!("{e:?}"),
        }
    }
}

#[derive(Debug)]
struct Chunks(Vec<Vec<u8>>);
impl tokio::io::AsyncRead for Chunks {
    fn poll_read(mut self: std::pin::Pin<&mut Self>, _: &mut std::task::Context<'_>, buf: &mut tokio::io::ReadBuf<'_>) -> std::task::Poll<std::io::Result<()>> {
        if !self.0.is_empty() {
            let mut chunk = self.0.remove(0);
            if chunk.len() > buf.remaining() {
                let rest = chunk.split_off(buf.remaining());
                self.0.insert(0, rest);
            }
            buf.put_slice(&chunk);
        }
        std::task::Poll::Ready(Ok(()))
    }
}
impl tokio::io::AsyncWrite for Chunks {
    fn poll_write(self: std::pin::Pin<&mut Self>, _: &mut std::task::Context<'_>, b: &[u8]) -> std::task::Poll<std::io::Result<usize>> { std::task::Poll::Ready(Ok(b.len())) }
    fn poll_flush(self: std::pin::Pin<&mut Self>, _: &mut std::task::Context<'_>) -> std::task::Poll<std::io::Result<()>> { std::task::Poll::Ready(Ok(())) }
    fn poll_shutdown(self: std::pin::Pin<&mut Self>, _: &mut std::task::Context<'_>) -> std::task::Poll<std::io::Result<()>> { std::task::Poll::Ready(Ok(())) }
}

async fn async_imap(chunks: Vec<Vec<u8>>) -> usize {
    let mut client = async_imap::Client::new(Chunks(chunks));
    let mut count = 0;
    while let Ok(Some(_)) = client.read_response().await {
        count += 1;
    }
    count
}

#[tokio::main(flavor = "current_thread")]
async fn main() {
    let chunks = lines(100_000);
    let bytes: usize = chunks.iter().map(Vec::len).sum();
    println!("{bytes} bytes");
    for _ in 0..3 {
        let t = Instant::now();
        let n = next(&chunks);
        println!("next : {n} responses in {:?}", t.elapsed());
        let t = Instant::now();
        let n = async_imap(chunks.clone()).await;
        println!("async: {n} responses in {:?}", t.elapsed());
    }
}
