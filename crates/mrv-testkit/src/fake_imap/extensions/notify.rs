//! NOTIFY (RFC 5465): `NOTIFY SET` turns it on for the session; while the
//! session idles, a mailbox other than the selected one that gains or
//! loses messages is reported as `* STATUS name (MESSAGES … UIDNEXT …
//! UNSEEN …)` (§5.2). Thunderbird's fake server has no NOTIFY.
use std::collections::BTreeMap;
use std::io;

use imap_codec::imap_types::command::Command;

use super::ImapExtension;
use super::raw_args::arguments;
use crate::fake_imap::handler::status_line_named;
use crate::fake_imap::{Flow, SessionCtx};

/// The extension; `refuse` answers every NOTIFY with `BAD`, for tests of
/// the client's fallback. `report_selected` puts the selected mailbox's
/// `* n EXISTS` in the reply to `NOTIFY SET`, as Dovecot sends the changes
/// it held back there.
#[derive(Debug, Clone, Copy, Default)]
pub struct Notify {
    pub refuse: bool,
    pub report_selected: bool,
}

#[async_trait::async_trait]
impl ImapExtension for Notify {
    fn capabilities(&self) -> Vec<String> {
        vec!["NOTIFY".to_owned()]
    }

    async fn handle(&self, _: &Command<'static>, _: &mut SessionCtx) -> io::Result<Option<Flow>> {
        Ok(None)
    }

    // ANCHOR: fake_notify
    async fn handle_unparsed(
        &self,
        tag: &str,
        line: &str,
        ctx: &mut SessionCtx,
    ) -> io::Result<Option<Flow>> {
        let args = arguments(line);
        let [_, verb, what, ..] = args.as_slice() else {
            return Ok(None);
        };
        if !verb.eq_ignore_ascii_case("NOTIFY") {
            return Ok(None);
        }
        if self.refuse {
            ctx.tagged(tag, "BAD NOTIFY not today").await?;
            return Ok(Some(Flow::Continue));
        }
        ctx.enabled.retain(|name| name != "NOTIFY");
        if what.eq_ignore_ascii_case("SET") {
            ctx.enabled.push("NOTIFY".to_owned());
            if self.report_selected {
                ctx.report_selected_count().await?;
            }
        }
        ctx.tagged(tag, "OK NOTIFY completed").await?;
        Ok(Some(Flow::Continue))
    }
    // ANCHOR_END: fake_notify
}

/// Message counts of the mailboxes other than `selected`.
pub(crate) type OtherCounts = BTreeMap<String, usize>;

impl SessionCtx {
    /// What NOTIFY watches, when the session turned it on.
    pub(crate) fn other_counts(&self, selected: &str) -> Option<OtherCounts> {
        if !self.is_enabled("NOTIFY") {
            return None;
        }
        Some(self.daemon(|daemon| {
            daemon
                .mailboxes
                .values()
                .filter(|m| m.name != selected && m.is_selectable())
                .map(|m| (m.name.clone(), m.messages.len()))
                .collect()
        }))
    }

    /// Sends `* n EXISTS` for the selected mailbox.
    async fn report_selected_count(&mut self) -> io::Result<()> {
        let Some((name, _)) = self.selected() else {
            return Ok(());
        };
        let count = self.daemon(|d| d.mailbox(&name).map(|m| m.messages.len()));
        match count {
            Some(count) => self.send(&format!("* {count} EXISTS")).await,
            None => Ok(()),
        }
    }

    /// Sends `* STATUS` for every watched mailbox whose count changed.
    pub(crate) async fn notify_others(
        &mut self,
        selected: &str,
        known: &mut Option<OtherCounts>,
    ) -> io::Result<()> {
        let Some(before) = known.as_ref() else {
            return Ok(());
        };
        let now = self.other_counts(selected).unwrap_or_default();
        let items = ["MESSAGES", "UIDNEXT", "UNSEEN"].map(String::from);
        let changed: Vec<String> = now
            .iter()
            .filter(|(name, count)| before.get(*name) != Some(count))
            .map(|(name, _)| name.clone())
            .collect();
        for name in changed {
            let line = self.daemon(|d| d.mailbox(&name).map(|m| status_line_named(m, &items)));
            if let Some(line) = line {
                self.send(&line).await?;
            }
        }
        *known = Some(now);
        Ok(())
    }
}
