use mrv_store::{RemoteAction, SettingScope, StoreError, get_setting, permission, set_permission};
use mrv_types::MessageId;
use rusqlite::{Connection, OptionalExtension, params};

use super::{
    POLICY_BLOCK, RemoteDecision, RemoteMeta, decide, normalize_sender_address,
    normalize_sender_domain, records_block,
};
use crate::{MailboxError, MailboxService};

/// `mail.trusteddomains`: hosts whose content loads in every message.
pub const TRUSTED_DOMAINS: &str = "privacy.remote_content.trusted_domains";

impl MailboxService {
    // ANCHOR: remote_decision
    /// Decides whether message `id` may load remote content, from its stored
    /// policy, the session's "Show once" choice, the trusted domains and the
    /// sender's permissions; a first block is recorded on the message.
    ///
    /// # Errors
    ///
    /// [`MailboxError::Store`] if the database can't be read or written.
    pub async fn remote_decision(
        &self,
        id: MessageId,
        allowed_this_session: bool,
    ) -> Result<RemoteDecision, MailboxError> {
        let decision = self
            .writer()
            .write(move |tx| {
                let meta = remote_meta(tx, id, allowed_this_session)?;
                let decision = decide(&meta, &|pattern| permission(tx, pattern).ok().flatten());
                if records_block(&meta, &decision) {
                    set_message_policy(tx, id, POLICY_BLOCK)?;
                }
                Ok(decision)
            })
            .await?;
        Ok(decision)
    }
    // ANCHOR_END: remote_decision

    /// Allows remote content for the sender of message `id`, by address or by
    /// domain, and returns the pattern stored (`ana@x.example` or
    /// `@x.example`).
    ///
    /// # Errors
    ///
    /// [`MailboxError::NoRemoteSender`] if the message has no usable sender
    /// or its domain is a public suffix; [`MailboxError::Store`] on a
    /// database failure.
    pub async fn allow_sender(
        &self,
        id: MessageId,
        whole_domain: bool,
        now: i64,
    ) -> Result<String, MailboxError> {
        let stored = self
            .writer()
            .write(move |tx| {
                let Some(pattern) = sender_pattern(tx, id, whole_domain)? else {
                    return Ok(None);
                };
                set_permission(tx, &pattern, RemoteAction::Allow, now)?;
                Ok(Some(pattern))
            })
            .await?;
        stored.ok_or(MailboxError::NoRemoteSender(id))
    }
}

/// The pattern for a message's sender: its normalized address, or
/// `@domain` when `whole_domain` (refused for a public suffix).
fn sender_pattern(
    conn: &Connection,
    id: MessageId,
    whole_domain: bool,
) -> Result<Option<String>, StoreError> {
    let sender: Option<String> = conn
        .query_row("SELECT sender FROM messages WHERE id = ?1", [id.0], |r| {
            r.get(0)
        })
        .optional()?
        .flatten();
    let Some(address) = sender.as_deref().and_then(address_of) else {
        return Ok(None);
    };
    if !whole_domain {
        return Ok(Some(normalize_sender_address(&address)));
    }
    let domain = address.rsplit_once('@').map_or_default(|(_, d)| d);
    Ok(normalize_sender_domain(domain)
        .ok()
        .map(|d| format!("@{d}")))
}

fn remote_meta(
    conn: &Connection,
    id: MessageId,
    allowed_this_session: bool,
) -> Result<RemoteMeta, StoreError> {
    let message_policy = conn
        .query_row(
            "SELECT value FROM message_properties WHERE message_id = ?1 AND name = 'remote_content_policy'",
            [id.0],
            |r| r.get::<_, i64>(0),
        )
        .optional()?;
    let sender: Option<String> = conn
        .query_row("SELECT sender FROM messages WHERE id = ?1", [id.0], |r| {
            r.get(0)
        })
        .optional()?
        .flatten();
    Ok(RemoteMeta {
        message_policy,
        allowed_this_session,
        sender: sender.as_deref().and_then(address_of),
        trusted_domains: trusted_domains(conn)?,
        load_all: get_setting(conn, &SettingScope::App, LOAD_ALL)?.as_deref() == Some("true"),
    })
}

/// The setting that loads remote content for every message.
pub const LOAD_ALL: &str = "privacy.remote_content.load_all";

/// Sets `remote_content_policy` on a message.
///
/// # Errors
///
/// [`StoreError::Sqlite`] if the write fails.
pub fn set_message_policy(conn: &Connection, id: MessageId, policy: i64) -> Result<(), StoreError> {
    conn.prepare_cached(
        "INSERT INTO message_properties (message_id, name, value) VALUES (?1, 'remote_content_policy', ?2)
         ON CONFLICT (message_id, name) DO UPDATE SET value = excluded.value",
    )?
    .execute(params![id.0, policy])?;
    Ok(())
}

/// The address in a stored `From`: `Ana <ana@x>` → `ana@x`.
#[must_use]
pub fn address_of(sender: &str) -> Option<String> {
    let address = match (sender.rfind('<'), sender.rfind('>')) {
        (Some(open), Some(close)) if open < close => &sender[open + 1..close],
        _ => sender,
    };
    let address = address.trim();
    address.contains('@').then(|| address.to_owned())
}

/// The trusted domains setting: a JSON list, or a comma-separated string as
/// Thunderbird writes `mail.trusteddomains`. Invalid entries are skipped.
fn trusted_domains(conn: &Connection) -> Result<Vec<String>, StoreError> {
    let Some(text) = get_setting(conn, &SettingScope::App, TRUSTED_DOMAINS)? else {
        return Ok(Vec::new());
    };
    let entries: Vec<String> = match serde_json::from_str::<serde_json::Value>(&text) {
        Ok(serde_json::Value::Array(items)) => items
            .iter()
            .filter_map(|v| v.as_str().map(str::to_owned))
            .collect(),
        Ok(serde_json::Value::String(list)) => list.split(',').map(str::to_owned).collect(),
        _ => Vec::new(),
    };
    Ok(entries
        .iter()
        .filter_map(|domain| normalize_sender_domain(domain.trim()).ok())
        .collect())
}

#[cfg(test)]
mod tests {
    use super::address_of;

    #[test]
    fn addresses_from_stored_senders() {
        assert_eq!(
            address_of("Ana Lee <ana@x.example>").as_deref(),
            Some("ana@x.example")
        );
        assert_eq!(
            address_of("ana@x.example").as_deref(),
            Some("ana@x.example")
        );
        assert_eq!(address_of("Ana Lee").as_deref(), None);
    }
}
