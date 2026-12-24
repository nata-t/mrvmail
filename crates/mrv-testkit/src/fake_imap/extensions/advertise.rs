//! Advertises capability names and handles nothing: for tests where only
//! the announcement matters, such as `CONDSTORE` before 8.7.1 implements it.
use std::io;

use imap_codec::imap_types::command::Command;

use super::ImapExtension;
use crate::fake_imap::{Flow, SessionCtx};

pub struct Advertise(pub Vec<String>);

impl Advertise {
    #[must_use]
    pub fn names(names: &[&str]) -> Self {
        Self(names.iter().map(|n| (*n).to_owned()).collect())
    }
}

#[async_trait::async_trait]
impl ImapExtension for Advertise {
    fn capabilities(&self) -> Vec<String> {
        self.0.clone()
    }

    async fn handle(&self, _: &Command<'static>, _: &mut SessionCtx) -> io::Result<Option<Flow>> {
        Ok(None)
    }
}
