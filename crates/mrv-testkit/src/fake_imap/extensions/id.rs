//! ID (RFC 2971; `IMAP_RFC2971_extension`): answers with a fixed
//! `* ID …` and keeps the client's list for tests to check.
use std::io;
use std::sync::{Arc, Mutex, PoisonError};

use imap_codec::imap_types::command::{Command, CommandBody};

use super::ImapExtension;
use crate::fake_imap::{Flow, SessionCtx};

pub struct Id {
    /// What follows `* ID `: `NIL`, a list such as `("name" "GImap")`, or
    /// nothing at all (`test_imapIDNoParenGroup.js`).
    response: String,
    client: Arc<Mutex<Option<String>>>,
}

impl Id {
    #[must_use]
    pub fn new(response: &str) -> Self {
        Self {
            response: response.to_owned(),
            client: Arc::default(),
        }
    }

    /// Where the client's ID list will be, as `("name" "value" …)`.
    #[must_use]
    pub fn client_id(&self) -> Arc<Mutex<Option<String>>> {
        Arc::clone(&self.client)
    }
}

#[async_trait::async_trait]
impl ImapExtension for Id {
    fn capabilities(&self) -> Vec<String> {
        vec!["ID".to_owned()]
    }

    async fn handle(
        &self,
        command: &Command<'static>,
        ctx: &mut SessionCtx,
    ) -> io::Result<Option<Flow>> {
        let CommandBody::Id { parameters } = &command.body else {
            return Ok(None);
        };
        let pairs: Vec<String> = parameters
            .iter()
            .flatten()
            .map(|(key, value)| {
                let key = String::from_utf8_lossy(key.as_ref());
                let value = value.0.as_ref().map_or_else(
                    || "NIL".to_owned(),
                    |v| format!("\"{}\"", String::from_utf8_lossy(v.as_ref())),
                );
                format!("\"{key}\" {value}")
            })
            .collect();
        *self.client.lock().unwrap_or_else(PoisonError::into_inner) =
            Some(format!("({})", pairs.join(" ")));
        ctx.send(&format!("* ID {}", self.response)).await?;
        ctx.tagged(command.tag.as_ref(), "OK Success").await?;
        Ok(Some(Flow::Continue))
    }
}
