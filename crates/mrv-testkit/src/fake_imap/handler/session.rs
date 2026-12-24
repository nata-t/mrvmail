//! One connection: the state it's in, and writing responses (recorded in the
//! transcript).
use std::io;
use std::sync::{Arc, PoisonError};

use super::mailbox_cmds::Reply;
use super::reader::{Incoming, read_command};
use super::state::State;
use crate::fake_imap::FakeImap;
use crate::fake_imap::faults::{Faults, literal_split};
use crate::fake_imap::model::FakeDaemon;
use crate::fake_server::Session;

/// What to do after a command.
pub enum Flow {
    Continue,
    Close,
}

/// Everything a command handler, built-in or extension, may read or change.
pub struct SessionCtx {
    pub(crate) session: Session,
    pub(crate) options: Arc<FakeImap>,
    pub(crate) state: State,
    /// What ENABLE turned on for this connection, such as `QRESYNC`.
    pub enabled: Vec<String>,
}

/// Runs one IMAP connection until `LOGOUT` or the client hangs up.
pub(crate) async fn serve(session: Session, options: Arc<FakeImap>) -> io::Result<()> {
    let mut ctx = SessionCtx {
        session,
        options,
        state: State::NotAuthenticated,
        enabled: Vec::new(),
    };
    if ctx.options.greeting.starts_with("* PREAUTH") {
        ctx.state = State::Authenticated;
    }
    let greeting = ctx.options.greeting.clone();
    ctx.send(&greeting).await?;
    // A BYE greeting means the server won't talk (RFC 3501 §7.1.5).
    if greeting.starts_with("* BYE") {
        return Ok(());
    }
    while let Some(incoming) = read_command(&mut ctx.session.conn).await? {
        let flow = match incoming {
            Incoming::Command { command, raw } => ctx.dispatch(command, &raw).await?,
            Incoming::Unparsed { tag, line } => ctx.unparsed(&tag, &line).await?,
        };
        if let Flow::Close = flow {
            break;
        }
    }
    Ok(())
}

impl SessionCtx {
    /// Sends one line, CRLF added.
    ///
    /// # Errors
    ///
    /// When the client is gone.
    pub async fn send(&mut self, line: &str) -> io::Result<()> {
        self.options.transcript.server(line.as_bytes());
        let mut bytes = self.options.faults.rewrite(line.as_bytes());
        bytes.extend_from_slice(b"\r\n");
        self.write_out(&bytes).await
    }

    // ANCHOR: write_out
    /// Every byte the server sends goes through here, so an armed fault can
    /// delay it, split it, rewrite it or cut the connection.
    async fn write_out(&mut self, bytes: &[u8]) -> io::Result<()> {
        let faults = self.options.faults.clone();
        if faults.is_empty() {
            return self.session.conn.write_bytes(bytes).await;
        }
        if let Some(wait) = faults.delay() {
            tokio::time::sleep(wait).await;
        }
        if faults.drops_after(bytes.len()) {
            self.session.conn = crate::fake_server::Conn::Closed;
            return Err(io::ErrorKind::ConnectionAborted.into());
        }
        for piece in split_for_faults(bytes, &faults) {
            self.session.conn.write_bytes(piece).await?;
            tokio::task::yield_now().await;
        }
        Ok(())
    }
    // ANCHOR_END: write_out

    /// Sends `<tag> <text>`.
    ///
    /// # Errors
    ///
    /// When the client is gone.
    pub async fn tagged(&mut self, tag: &str, text: &str) -> io::Result<()> {
        self.send(&format!("{tag} {text}")).await
    }

    /// Whether an extension announces `name`, such as `UIDPLUS`.
    #[must_use]
    pub fn has_capability(&self, name: &str) -> bool {
        self.options
            .extensions
            .iter()
            .flat_map(|e| e.capabilities())
            .any(|c| c.eq_ignore_ascii_case(name))
    }

    /// Whether the client turned `name` on with ENABLE (`QRESYNC`).
    #[must_use]
    pub fn is_enabled(&self, name: &str) -> bool {
        self.enabled.iter().any(|e| e.eq_ignore_ascii_case(name))
    }

    /// Runs `f` on the shared account. The lock is never held across an
    /// `await`.
    pub fn daemon<R>(&self, f: impl FnOnce(&mut FakeDaemon) -> R) -> R {
        let mut daemon = self
            .options
            .daemon
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        f(&mut daemon)
    }

    /// Sends the untagged lines of `reply`, then its last line tagged.
    pub(crate) async fn reply(&mut self, tag: &str, reply: Reply) -> io::Result<()> {
        let Some((last, untagged)) = reply.0.split_last() else {
            return Ok(());
        };
        let mut bytes = Vec::new();
        for line in untagged {
            self.options.transcript.server(line);
            bytes.extend(self.options.faults.rewrite(line));
            bytes.extend_from_slice(b"\r\n");
        }
        let mut tagged = format!("{tag} ").into_bytes();
        tagged.extend_from_slice(last);
        self.options.transcript.server(&tagged);
        bytes.extend(tagged);
        bytes.extend_from_slice(b"\r\n");
        self.write_out(&bytes).await
    }
}

/// The pieces an output is sent in: cut inside a literal for `SplitLiteral`,
/// and between CR and LF for `SplitCrlf`.
fn split_for_faults<'a>(bytes: &'a [u8], faults: &Faults) -> Vec<&'a [u8]> {
    let mut cuts = Vec::new();
    if faults.has(crate::fake_imap::Fault::SplitLiteral)
        && let Some(at) = literal_split(bytes)
    {
        cuts.push(at);
    }
    if faults.has(crate::fake_imap::Fault::SplitCrlf) && bytes.ends_with(b"\r\n") {
        cuts.push(bytes.len() - 1);
    }
    cuts.sort_unstable();
    cuts.dedup();
    let mut pieces = Vec::new();
    let mut start = 0;
    for cut in cuts.into_iter().filter(|&c| c > 0 && c < bytes.len()) {
        pieces.push(&bytes[start..cut]);
        start = cut;
    }
    pieces.push(&bytes[start..]);
    pieces
}
