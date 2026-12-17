# Data model

Two migrations, and two tables start being filled.

| Migration | What |
|---|---|
| `0501_attachment_index` | `CREATE INDEX attachments_message ON attachments(message_id)`: every message's attachment rows are read and replaced by message, and without the index a 500,000-message import went quadratic |
| `0502_remote_content` | `remote_content_senders(pattern PRIMARY KEY, action, created_at)`: senders and domains allowed (1) or denied (2) remote content (decision 0019) |

Filled from Phase 5 on:

- `messages.snippet` and `messages.has_attachments`, at ingest; the
  `body_summary_backfill` job fills older messages.
- `attachments`: one row per part `attachment_list` returns, inline `cid:`
  images included and flagged `is_inline`.
- `message_properties` with name `remote_content_policy`: 1 (blocked) or
  2 (allowed) per message, as Thunderbird's `kBlockRemoteContent` and
  `kAllowRemoteContent`.

New settings (scope `app`): `reading.prefer_plaintext`,
`reading.show_all_headers`, `reading.conversation_view`,
`privacy.remote_content.trusted_domains`, `ui.reader.panel`.
