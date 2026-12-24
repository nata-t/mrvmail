//! SPECIAL-USE (RFC 6154): announces it; the roles themselves are mailbox
//! attributes in the model (`\Sent`, `\Trash`…), which every LIST shows.
use std::io;

use imap_codec::imap_types::command::Command;

use super::ImapExtension;
use crate::fake_imap::{Flow, SessionCtx};

pub struct SpecialUse;

#[async_trait::async_trait]
impl ImapExtension for SpecialUse {
    fn capabilities(&self) -> Vec<String> {
        vec!["SPECIAL-USE".to_owned()]
    }

    async fn handle(&self, _: &Command<'static>, _: &mut SessionCtx) -> io::Result<Option<Flow>> {
        Ok(None)
    }
}
