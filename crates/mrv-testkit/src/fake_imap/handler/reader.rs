//! Reads one command at a time with `imap_codec::CommandCodec`, asking for
//! synchronizing literals with a `+` continuation (RFC 3501 §7.5).
use std::io;

use imap_codec::CommandCodec;
use imap_codec::decode::{CommandDecodeError, Decoder};
use imap_codec::imap_types::command::Command;
use imap_codec::imap_types::core::LiteralMode;

use crate::fake_server::Conn;

/// The largest literal the fake accepts (APPEND of a big message).
const MAX_LITERAL: u32 = 64 * 1024 * 1024;

pub(crate) enum Incoming {
    /// A command and its text as received, for the transcript.
    Command {
        command: Command<'static>,
        raw: String,
    },
    /// A line the codec can't parse; answered with `<tag> BAD`.
    Unparsed { tag: String, line: String },
}

// ANCHOR: read_command
/// The next command, or `None` when the client hung up.
pub(crate) async fn read_command(conn: &mut Conn) -> io::Result<Option<Incoming>> {
    let Some(mut buffer) = conn.read_raw_line().await? else {
        return Ok(None);
    };
    loop {
        match CommandCodec::default().decode_static(&buffer) {
            Ok((_, command)) => {
                let raw = String::from_utf8_lossy(&buffer).into_owned();
                return Ok(Some(Incoming::Command { command, raw }));
            }
            Err(CommandDecodeError::LiteralFound { length, mode, .. }) if length <= MAX_LITERAL => {
                if mode == LiteralMode::Sync {
                    conn.write_line("+ Ready for literal data").await?;
                }
                let length = usize::try_from(length).map_err(io::Error::other)?;
                buffer.extend(conn.read_bytes(length).await?);
            }
            Err(CommandDecodeError::Incomplete) => {}
            Err(_) => return Ok(Some(unparsed(&buffer))),
        }
        let Some(more) = conn.read_raw_line().await? else {
            return Ok(None);
        };
        buffer.extend(more);
    }
}
// ANCHOR_END: read_command

fn unparsed(buffer: &[u8]) -> Incoming {
    let line = String::from_utf8_lossy(buffer).trim_end().to_owned();
    let tag = line
        .split(' ')
        .next()
        .filter(|t| !t.is_empty())
        .unwrap_or("*")
        .to_owned();
    Incoming::Unparsed { tag, line }
}
