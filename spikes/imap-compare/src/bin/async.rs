//! The spike session through async-imap (imap-proto parser, tokio runtime).
use std::time::{Duration, Instant};

use anyhow::{Result, anyhow, bail};
use async_imap::extensions::idle::IdleResponse;
use async_imap::imap_proto::Response;
use async_imap::{Client, Session};
use futures_util::StreamExt;
use imap_compare::tls::{self, PASSWORD, USER};

fn message(n: u32) -> String {
    format!("From: spike@mrv.test\r\nTo: {USER}\r\nSubject: async {n}\r\n\r\nbody {n}\r\n")
}

/// Read responses of a command sent with `run_command` up to its tagged
/// status, printing what imap-proto made of each one.
async fn drain<T>(session: &mut Session<T>, limit: usize) -> Result<()>
where
    T: tokio::io::AsyncRead + tokio::io::AsyncWrite + Unpin + std::fmt::Debug + Send,
{
    let mut shown = 0;
    loop {
        let data = session.read_response().await?.ok_or_else(|| anyhow!("closed"))?;
        match data.parsed() {
            Response::Done { status, outcome, .. } => {
                println!("  done: {status:?} {outcome:?}");
                return Ok(());
            }
            parsed if shown < limit => {
                shown += 1;
                println!("    * {parsed:?}");
            }
            _ => {}
        }
    }
}

async fn seed<T>(session: &mut Session<T>) -> Result<()>
where
    T: tokio::io::AsyncRead + tokio::io::AsyncWrite + Unpin + std::fmt::Debug + Send,
{
    for n in 1..=3 {
        session.append("INBOX", None, None, message(n)).await?;
    }
    println!("  APPEND x3: ok (synchronizing literals only)");
    let mailbox = session.select("INBOX").await?;
    let last = mailbox.exists;
    let seen: Vec<_> = session.store(format!("{}", last - 2), "+FLAGS (\\Seen)").await?.collect().await;
    println!("  STORE \\Seen: {} fetch responses", seen.len());
    let deleted: Vec<_> = session.store(format!("{}", last - 1), "+FLAGS.SILENT (\\Deleted)").await?.collect().await;
    println!("  STORE \\Deleted: {} fetch responses", deleted.len());
    let expunged: Vec<_> = session.expunge().await?.collect().await;
    println!("  EXPUNGE: {expunged:?}");
    session.run_command_and_check_ok("UNSELECT").await?;
    Ok(())
}

async fn qresync<T>(session: &mut Session<T>) -> Result<()>
where
    T: tokio::io::AsyncRead + tokio::io::AsyncWrite + Unpin + std::fmt::Debug + Send,
{
    session.run_command("ENABLE QRESYNC").await?;
    drain(session, 3).await?;
    let status = session.status("INBOX", "(UIDVALIDITY HIGHESTMODSEQ)").await?;
    println!("  STATUS: uid_validity {:?} highest_modseq {:?}", status.uid_validity, status.highest_modseq);
    let uid_validity = status.uid_validity.ok_or_else(|| anyhow!("no UIDVALIDITY"))?;
    // No SELECT parameters in the API: send it as text and read the raw responses.
    session.run_command(format!("SELECT INBOX (QRESYNC ({uid_validity} 1))")).await?;
    drain(session, 12).await?;
    let fetched: Vec<_> = session.uid_fetch("1:*", "(FLAGS) (CHANGEDSINCE 1 VANISHED)").await?.collect().await;
    for fetch in &fetched {
        println!("    fetch: {fetch:?}");
    }
    while let Ok(unsolicited) = session.unsolicited_responses.try_recv() {
        println!("    unsolicited: {unsolicited:?}");
    }
    Ok(())
}

async fn list_extended<T>(session: &mut Session<T>) -> Result<()>
where
    T: tokio::io::AsyncRead + tokio::io::AsyncWrite + Unpin + std::fmt::Debug + Send,
{
    session.run_command("LIST \"\" \"*\" RETURN (SUBSCRIBED SPECIAL-USE)").await?;
    drain(session, 5).await
}

#[tokio::main(flavor = "current_thread")]
async fn main() -> Result<()> {
    let started = Instant::now();
    let mut client = Client::new(tls::connect().await?);
    let greeting = client.read_response().await?.ok_or_else(|| anyhow!("no greeting"))?;
    println!("greeting: {:?}", greeting.parsed());
    let mut session = client.login(USER, PASSWORD).await.map_err(|(e, _)| e)?;
    println!("  LOGIN: ok");
    let caps = session.capabilities().await?;
    println!("  CAPABILITY: {} items, QRESYNC {}", caps.len(), caps.has_str("QRESYNC"));
    seed(&mut session).await?;
    qresync(&mut session).await?;
    list_extended(&mut session).await?;

    let mut idle = session.idle();
    idle.init().await?;
    let idle_started = Instant::now();
    let (wait, _stop) = idle.wait_with_timeout(Duration::from_secs(5));
    match wait.await? {
        IdleResponse::Timeout => println!("  IDLE: timed out after {:?}", idle_started.elapsed()),
        other => println!("  IDLE: {other:?}"),
    }
    let session = idle.done().await?;
    println!("  DONE: ok");

    let mut session = session.compress(|stream| stream).await?;
    println!("  COMPRESS: ok");
    session.noop().await?;
    let names: Vec<_> = session.list(Some(""), Some("*")).await?.collect().await;
    println!("  LIST over DEFLATE: {names:?}");
    session.logout().await?;
    if started.elapsed() > Duration::from_secs(30) {
        bail!("too slow");
    }
    println!("async: finished in {:?}", started.elapsed());
    Ok(())
}
