//! NAMESPACE (RFC 2342; `IMAP_RFC2342_extension`), from the daemon's
//! namespaces.
use std::io;

use imap_codec::imap_types::command::{Command, CommandBody};

use super::ImapExtension;
use crate::fake_imap::model::{FakeNamespace, NamespaceKind};
use crate::fake_imap::{Flow, SessionCtx, mutf7};

pub struct Namespace;

#[async_trait::async_trait]
impl ImapExtension for Namespace {
    fn capabilities(&self) -> Vec<String> {
        vec!["NAMESPACE".to_owned()]
    }

    async fn handle(
        &self,
        command: &Command<'static>,
        ctx: &mut SessionCtx,
    ) -> io::Result<Option<Flow>> {
        if command.body != CommandBody::Namespace {
            return Ok(None);
        }
        let line = ctx.daemon(|daemon| {
            let group = |kind| group(daemon.namespaces.iter().filter(|n| n.kind == kind));
            let personal = group(NamespaceKind::Personal);
            let (other, shared) = (
                group(NamespaceKind::OtherUsers),
                group(NamespaceKind::Shared),
            );
            format!("* NAMESPACE {personal} {other} {shared}")
        });
        ctx.send(&line).await?;
        ctx.tagged(command.tag.as_ref(), "OK NAMESPACE command completed")
            .await?;
        Ok(Some(Flow::Continue))
    }
}

/// `(("prefix" "/") …)` or `NIL`.
fn group<'a>(namespaces: impl Iterator<Item = &'a FakeNamespace>) -> String {
    let items: Vec<String> = namespaces
        .map(|n| {
            let prefix = mutf7::encode(&n.prefix)
                .replace('\\', "\\\\")
                .replace('"', "\\\"");
            format!("(\"{prefix}\" \"{}\")", n.delimiter)
        })
        .collect();
    if items.is_empty() {
        "NIL".to_owned()
    } else {
        format!("({})", items.concat())
    }
}
