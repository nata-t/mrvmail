# Phase 14: Reply, forward, drafts and the send queue

> Part D: Composing · Previous: [Phase 13](phase-13-composer-send.md) · Next: [Phase 15](phase-15-search-indexing.md)

## Goal and visible result

**Goal:** Answer mail the way Thunderbird does (reply, reply all, reply to list,
forward inline or as attachment, with its recipient and quoting rules), never lose
a draft, and send through a durable outbox that works offline. Add what
Thunderbird lacks: undo send and scheduled send. Add signatures, templates and
snippets, send checks, read and delivery receipts, and an inline reply composer.

**Visible result:**

1. Open a thread and press Ctrl+R. An inline composer opens under the last
   message with the right recipients, "Re:" subject, the quote and your
   signature. Type and press Ctrl+Enter: a toast says "Sending in 10 s · Undo".
   Click Undo: the reply comes back for editing.
2. Write "see the attached report" with no attachment and send: the app asks
   "Did you forget an attachment?".
3. From the send button menu choose "Tomorrow 8:00": the message waits in the
   Outbox with its time, and goes out then.
4. Type for a while, then kill the app. Start it again: the draft is in Drafts,
   locally and on the server, and opens where you left it.
5. Turn the network off and send: the message waits in the Outbox and is sent
   when the network returns.

## Pre-phase checklist

- [ ] Phase 13 is marked done in `plan/README.md`.
- [ ] `ComposeService`, `send_now`, the Sent copy path and `ComposerApi` exist (13.3, 13.7, 13.4).
- [ ] Phase 11 `ActionService`, `AppendOp.replaces` folding (11.5.2) and the failed-ops dialog work.
- [ ] Phase 5 thread view and message cards exist (5.7), and the Phase 5.2 sanitizer can be called on a stored message.
- [ ] Read every file in "Thunderbird reference files" below.
- [ ] Open every design surface listed in "Notion Mail design reference" in `design/references/catalog.md`.
- [ ] **Design-first:** run `python3 .claude/skills/mrvmail/scripts/design.py refs 14` and open every Figma frame (Figma tools; `design.py figma <label>` gives fileKey/nodeId) and screenshot it lists. Build from those references, never from memory (rules §6).

## Thunderbird reference files

| Path | What to study | Copy / Simplify / Skip |
|---|---|---|
| `TB/mailnews/compose/src/nsMsgCompose.cpp` | `QuotingOutputStreamListener::OnStopRequest` (reply-to-self, Mail-Reply-To, Reply-To list munging with `mail.override_list_reply_to`, reply all, Mail-Followup-To, reply to list, References), `RemoveDuplicateAddresses` use (own address out of To and Cc unless auto-Cc'd), `QuoteMessage`, `ProcessSignature` (`-- ` rules, `reply_on_top`/`sig_bottom`), `BuildBodyMessageAndSignature` (which kinds get a signature), `ProcessReplyFlags`, `RemoveCurrentDraftMessage` | **Copy** the rules. **Skip** the libmime quoting stream; we quote from our own parsed parts |
| `TB/mail/modules/MailUtils.sys.mjs` | `getIdentityForHeader` (hints from recipients and Cc; author for templates) | **Copy** (13.3.2 has `best_identity`) |
| `TB/mailnews/compose/src/MimeMessageUtils.sys.mjs` | `getXMozillaDraftInfo`, `getDispositionNotificationTo`, `getReferences`, `getInReplyTo` | **Copy** the ideas as our own `X-Mrv-*` headers |
| `TB/mailnews/compose/src/nsMsgSendLater.cpp` | `BuildHeaders` (prunes Bcc, FCC and `X-Mozilla-*` before sending), `SetOrigMsgDisposition` (replied/forwarded after a queued send), `StartNextMailFileSend`, `DeleteCurrentMessage` | **Simplify** into the `outbox` table and one worker |
| `TB/mail/components/compose/content/MsgComposeCommands.js` | `AutoSave` (`mail.compose.autosave`, `autosaveinterval`), `ComposeCanClose` (Save / Cancel / Discard), `GenericSendMessage` (attachment reminder flow), `checkPublicRecipientsLimit` (move public recipients to Bcc) | **Copy** |
| `TB/mail/modules/AttachmentChecker.worker.js` | `getAttachmentKeywords`: dot-keywords match whole file names, URLs ignored, CJK keywords need no word boundary | **Copy** |
| `TB/mailnews/extensions/mdn/nsMsgMdnGenerator.cpp` | `ProcessSendMode` (never/auto/ask/deny by outside-domain and not-in-To/Cc), `MailAddrMatch` (local part case-sensitive, domain not), `NotInToOrCc`, `ValidateReturnPath`, `CreateFirstPart`/`CreateSecondPart`/`CreateThirdPart`, `StoreMDNSentFlag` (`$MDNSent`) | **Copy** |
| `TB/mailnews/mailnews.js` | `mail.identity.default.reply_on_top` (0), `sig_bottom` (true), `sig_on_reply`, `sig_on_fwd`, `suppress_signature_separator`, `auto_quote`, `mail.compose.autosave`, `autosaveinterval` (5), `mailnews.reply_header_type` (1), `mail.forward_subject_prefix`, `mail.forward_add_extension`, `mail.mdn.report.*`, `mail.dsn.*`, `mail.receipt.request_header_type` | **Copy** the defaults |
| `TB/mail/app/profile/all-thunderbird.js` | `mail.compose.attachment_reminder` (+ `_aggressive`), `mail.compose.big_attachments.threshold_kb` (5120), `mail.compose.warn_public_recipients.threshold` (15), `mail.forward_message_mode` | **Copy** the defaults |

Thunderbird has no undo send or scheduled send (10-thunderbird-map); both are new
here. FileLink for big attachments is skipped until the plugin phase.

**Thunderbird tests to port:**

- `TB/mail/test/browser/composition/browser_replyAddresses.js` (`testToCcReply`, `testToCcReplyAll`, `testToCcReplyWhenReplyToSet`, `testReplyToMungedReplyToList`, `testReplyToList`, `testMailReplyTo`, `testMailFollowupTo`, `testReplyToSelfReply`, `testReplyToSelfReplyAll`, `testReplyToSelfWithBccs`, `testReplyToOtherIdentity`, `testToFromWithReplyTo`) → `crates/mrv-compose/src/reply/reply_recipients_tests.rs`
- `TB/mail/test/browser/composition/browser_replySignature.js` → `crates/mrv-compose/src/quote/strip_signature_tests.rs`
- `TB/mailnews/compose/test/unit/test_forwardInlineRelatedAttachment.js` and `test_forwardInlineMalformedAttachment.js` → `crates/mrv-compose/tests/test_forward_inline.rs`
- `TB/mailnews/compose/test/unit/test_autoReply.js` → `crates/mrv-compose/tests/test_reply_with_template.rs`
- `TB/mailnews/imap/test/unit/test_saveImapDraft.js` and `test_offlineDraftDataloss.js`, `TB/mailnews/compose/test/unit/test_saveDraft.js` → `crates/mrv-compose/tests/test_drafts.rs`
- `TB/mailnews/compose/test/unit/test_sendMessageLater.js` and `test_sendMessageLater_dsn_message_id.js` → `crates/mrv-sync/tests/test_outbox.rs`
- `TB/mail/base/test/unit/test_attachmentChecker.js` → `crates/mrv-compose/src/send_checks/attachment_keywords_tests.rs`
- `TB/mailnews/extensions/mdn/test/unit/test_mdnFlags.js` and `test_askuser.js` → `crates/mrv-compose/tests/test_mdn.rs`

## Notion Mail design reference

| Surface | Used in steps | Notes |
|---|---|---|
| `composer-inline` | 14.8b.1–14.8b.3 | Collapsed recipients line, quote toggle, pop-out |
| `composer-full` | 14.2.3, 14.3.4, 14.6.3 | Collapsible quote, "Saved" indicator |
| `send-button-menu` | 14.5.2, 14.8a.1 | Send now, schedule presets, pick time, receipts |
| `toast` | 14.4.4, 14.5.1 | "Sending in 10 s · Undo", queued sends |
| `dialog` | 14.3.5, 14.5.2, 14.8.4 | Save/Discard, date-time picker, forgotten attachment |
| `signature-editor`, `settings-row` | 14.6.1 | Per-identity signature and placement options |
| `snippets-picker` | 14.7.4 | Snippets and templates, search, variables |
| `composer-recipients`, `composer-attachments` | 14.8.2, 14.8.3 | Public-recipients notice, big-file warning |
| `sidebar-item`, `inbox-list`, `inbox-row`, `error-state` | 14.4.5 | Outbox entry and list, failed sends |
| `thread-view`, `message-card` | 14.1.6, 14.8b.2 | Reply buttons, inline composer slot |
| `remote-content-banner` | 14.8a.5 | Nearest reference for the read-receipt request banner |

**Library entries** (from `design/references/usage-map.md`; `design.py refs 14` lists the exact Figma entries):
every icon comes from **U1** icons (Notion Icons); this phase also builds from **U2** illustrations (Notion Club, Office Club); **U3** delivery and payment illustrations (Ecommerce Club); **U4** sidebar chrome (Page 1, Page 2, Notion, Homepage); **U5** document layout (Page 1, Page 2, Wikis); **U9** option cards and security settings (Pricing, Enterprise); **U10** forms (Contact Sales); **U16** template gallery (Personal Use, Homepage).
Each UI file records the entries it used in its `// design-ref:` line.

## Data model changes

`crates/mrv-store/migrations/1401_outbox.sql` (the table from 06-data-model, plus
one index):

```sql
CREATE TABLE outbox (id INTEGER PRIMARY KEY, identity_id INTEGER NOT NULL REFERENCES identities(id),
  blob_hash TEXT NOT NULL, send_at INTEGER NOT NULL, state TEXT NOT NULL DEFAULT 'scheduled',  -- scheduled|sending|failed
  attempts INTEGER NOT NULL DEFAULT 0, last_error TEXT, created_at INTEGER NOT NULL);
CREATE INDEX outbox_due ON outbox(state, send_at);
```

- The queued blob is the full message **with** Bcc and internal headers that
  carry what Thunderbird keeps in `X-Mozilla-*` headers and message properties:
  `X-Mrv-Fcc` (folder ID), `X-Mrv-Disposition` (`replied` or `forwarded` plus
  original message IDs), `X-Mrv-Draft` (draft message ID to delete) and
  `X-Mrv-Request-Dsn`. The worker strips Bcc and every `X-Mrv-*` header before
  sending (`nsMsgSendLater::BuildHeaders`); the Sent copy keeps Bcc.
- Drafts and templates are ordinary messages in the Drafts and Templates folders,
  with `X-Mrv-Draft-Info` (kind, origin, send format) and `X-Mrv-Identity`.
  Snippets are the app setting `compose.snippets` (JSON list). No other new tables.
- Settings use the Phase 28 names: app `compose.autosave`,
  `compose.autosave_interval_min`, `compose.attachment_reminder`,
  `compose.big_attachment_kb`, `compose.public_recipients_threshold`,
  `compose.forward_mode`, `compose.undo_send_secs` (10), `receipts.*`; identity
  `compose.auto_quote`, `compose.reply_on_top`, `compose.sig_bottom`,
  `compose.sig_on_reply`, `compose.sig_on_forward`, `compose.suppress_sig_separator`.

## Sub-phases and steps

### 14.1 Reply and forward rules

**Outcome:** Reply, reply all, reply to list and both forward modes produce the
same recipients, subject and threading headers as Thunderbird.

- [ ] **14.1.1 Load the reply source.** `crates/mrv-compose/src/reply/source.rs`:
  `load_reply_source(ctx, message_id) -> ReplySource` with From, Reply-To,
  Mail-Reply-To, Mail-Followup-To, To, Cc, Bcc, List-Post, Message-ID,
  References, Subject and Date, parsed from the stored message (fetched first with
  `BodyService::ensure_body`, 9.7.3, when only headers exist). **Check:** unit test
  on fixtures in `crates/mrv-testkit/fixtures/reply/`.
- [ ] **14.1.2 Compute recipients.** `src/reply/reply_recipients.rs`:
  `reply_recipients(kind: ReplyKind, src: &ReplySource, me: &IdentityFacts) -> Recipients`,
  split into `reply_to_self.rs`, `reply_single.rs`, `reply_all.rs` and
  `dedupe.rs`, following `OnStopRequest` line by line (reply-to-self, Mail-Reply-To,
  munged list Reply-To, Mail-Followup-To, List-Post, own address removed from To
  and Cc unless in the identity's auto-Cc, Bcc deduped against To and Cc). Port
  the `browser_replyAddresses.js` cases listed above. **Check:**
  `cargo nextest run -p mrv-compose reply_recipients`.
- [ ] **14.1.3 Set subject and threading headers.** `src/reply/subject.rs`: "Re: "
  unless the subject already starts with a reply prefix (Phase 4 `subject_key`
  rules); forwards get "Fwd: " (`mail.forward_subject_prefix`). `In-Reply-To` is
  the original Message-ID and `References` is the original References plus it,
  trimmed by `references_header` (13.1.3). **Check:** unit tests.
- [ ] **14.1.4 Forward.** `src/forward/forward_inline.rs` builds the "Forwarded
  Message" header block (Subject, Date, From, To, Cc) and the body, and re-attaches
  the original's attachments and inline parts. `src/forward/forward_attached.rs`
  attaches the original as `message/rfc822` named `<subject>.eml`
  (`mail.forward_add_extension`). `compose.forward_mode` picks the default.
  Port the two forward-inline tests. **Check:** `cargo nextest run -p mrv-compose test_forward_inline`.
- [ ] **14.1.5 Record replied and forwarded.** Add
  `MessageAction::SetDisposition(Disposition::{Replied, Forwarded})` to Phase 11:
  `\Answered` and `$Forwarded` on IMAP, the `Replied` and `Forwarded` flag bits
  locally (`ProcessReplyFlags`, `SetOrigMsgDisposition`). The outbox worker runs
  it after a successful send (14.4.3). **Check:** `cargo nextest run -p mrv-sync disposition`.
- [ ] **14.1.6 Open replies and forwards.** `ComposeService::{open_reply(message, kind), open_forward(message, mode), edit_as_new(message)}`
  pick the identity with `best_identity` over the original's recipients
  (`getIdentityForHeader`). Add Reply, Reply all and Forward buttons to the
  Phase 5.7.3 message card, and commands `message.reply` (Ctrl+R),
  `message.replyAll` (Ctrl+Shift+R), `message.replyList` (Ctrl+Shift+L) and
  `message.forward` (Ctrl+L) to `default-keymap.ts` (TB `key_reply`,
  `key_replyall`, `key_replylist`, `key_forward`). **Design refs:** `message-card`,
  `thread-view`, `tooltip`. **Check:** `apps/desktop/e2e/reply.spec.ts`.
- [ ] **14.1.7 Commit.** `feat(compose): reply and forward rules`.

### 14.2 Quoting

**Outcome:** Replies quote the original in HTML or plain text with an attribution
line, in the position the identity asks for.

- [ ] **14.2.1 Build the quote.** `crates/mrv-compose/src/quote/build_quote.rs`:
  `build_quote(src, format) -> Quote`. HTML: the Phase 5.2 sanitized body
  (remote content still blocked; `cid:` images re-attached) inside
  `<blockquote type="cite">`, preceded by the attribution ("Alice Doe wrote:",
  `mailnews.reply_header_type` = 1). Plain: lines prefixed `> ` with existing
  depth kept. Quoting the reader's text selection is skipped: the sandboxed frame
  (5.3) gives the app no access to it. **Check:** snapshot tests.
- [ ] **14.2.2 Strip the original signature.** `src/quote/strip_signature.rs`
  removes everything from a `-- ` line (plain) or the signature block (HTML) of
  the quoted message. Port `browser_replySignature.js`. **Check:**
  `cargo nextest run -p mrv-compose strip_signature`.
- [ ] **14.2.3 Add a quote node to the editor.** `features/composer/editor/quote-node.ts`:
  a TipTap node for `blockquote[type=cite]`, collapsed to "•••" in the composer and
  expanded on click. `getContext()` now reports `inQuote` and `overlapsQuote`
  (13.4.4). **Design refs:** `composer-full`, `composer-inline`. **Check:**
  `quote-node.test.ts`.
- [ ] **14.2.4 Lay out the reply body.** `src/quote/reply_layout.rs`:
  `reply_layout(quote, signature, prefs: ReplyPrefs) -> BodyLayout` with
  `compose.auto_quote`, `compose.reply_on_top` (below by default) and
  `compose.sig_bottom`, and the caret position, following the `reply_on_top`
  switch in `nsMsgCompose.cpp`. **Check:** table tests for all four combinations.
- [ ] **14.2.5 Commit.** `feat(compose): quote replies`.

### 14.3 Draft autosave and IMAP APPEND

**Outcome:** Drafts save locally on a timer and on close, replace the old copy on
the server, and reopen exactly.

- [ ] **14.3.1 Write the storage decision.** `plan/decisions/0038-drafts-templates-snippets.md`:
  drafts and templates are messages in their folders with `X-Mrv-*` headers (as
  Thunderbird's `X-Mozilla-Draft-Info` and `X-Identity-Key`), so they sync and
  interoperate; snippets live in settings. **Check:** the file exists.
- [ ] **14.3.2 Build draft MIME.** `src/drafts/draft_mime.rs`:
  `build_draft(session) -> Vec<u8>` uses the 13.1 builder plus `X-Mrv-Draft-Info`
  and `X-Mrv-Identity`; Bcc and attachments are kept. **Check:** snapshot test.
- [ ] **14.3.3 Save a draft.** `src/drafts/save_draft.rs`:
  `save_draft(ctx, session) -> MessageId` in one transaction: ingest into the
  identity's Drafts folder (`copies.drafts_folder`, then the Drafts special-use
  folder, then Local Folders/Drafts) with `\Draft \Seen`, delete the session's
  previous local draft, and queue an `AppendOp { replaces: previous }` plus a
  delete for a previous server copy. Phase 11.5.2 folding drops a still-pending
  older append. Port `test_saveImapDraft.js`, `test_offlineDraftDataloss.js` and
  `test_saveDraft.js`. **Check:** `cargo nextest run -p mrv-compose test_drafts`.
- [ ] **14.3.4 Autosave.** `src/drafts/autosave.rs`: while a session is dirty, save
  every `compose.autosave_interval_min` (5) when `compose.autosave` is on
  (`AutoSave`), and always on close and on app shutdown. The composer footer shows
  "Saved · 2 min ago". **Design refs:** `composer-full`. **Check:** paused-time test.
- [ ] **14.3.5 Close a changed composer.** Resolve `TODO(phase-14.3.5)`: Save,
  Discard or Cancel (`ComposeCanClose`). Discard removes an autosaved draft
  (`RemoveCurrentDraftMessage`). **Design refs:** `dialog`. **Check:**
  `composer-close.test.tsx`.
- [ ] **14.3.6 Reopen drafts.** `ComposeService::open_draft(message_id)` parses the
  message (5.1 part tree): fields, HTML body, attachments re-staged (13.6.1),
  identity from `X-Mrv-Identity` or `best_identity` on From, and kind and origin
  from `X-Mrv-Draft-Info`. Opening a message in a Drafts folder opens it this way.
  A successful send deletes the draft. **Check:** round trip test (save, reopen,
  compare fields).
- [ ] **14.3.7 Commit.** `feat(compose): draft autosave and server copies`.

### 14.4 Outbox and send queue

**Outcome:** Every send goes through a durable outbox that retries, works offline
and chooses the transport by account kind.

- [ ] **14.4.1 Add the migration and repository.** `1401_outbox.sql` (DDL above)
  and `crates/mrv-store/src/repos/outbox/outbox_repo.rs`: `insert`,
  `next_due(now)`, `claim(id)` (`scheduled` → `sending`), `complete(id)` (delete),
  `fail(id, err, retry_at)`, `cancel(id) -> Option<OutboxRow>` (only while
  `scheduled`), `list()`, and startup release of `sending` rows. **Check:**
  `cargo nextest run -p mrv-store outbox`.
- [ ] **14.4.2 Queue sends.** `ComposeService::send(session, when: SendWhen::{Now, At(i64)})`
  builds the message with the `X-Mrv-*` headers, writes the blob, inserts the
  outbox row (`send_at` = now + undo delay, or the scheduled time), saves nothing
  to Drafts, closes the session, and emits `CoreEvent::OutboxChanged`. **Check:**
  unit test.
- [ ] **14.4.2a Queue a message built elsewhere.** `ComposeService::enqueue_raw(identity: IdentityId, bytes: Vec<u8>, when: SendWhen) -> OutboxId`
  writes the blob and inserts the outbox row for mail built outside a compose
  session (filter replies in 16.3.3, iTIP replies in 23.4.5). **Check:** unit test.
- [ ] **14.4.3 Run the outbox worker.** `crates/mrv-sync/src/outbox/outbox_worker.rs`
  wakes on `OutboxChanged` or the earliest `send_at`, runs only when online, and
  for each due row: `strip_internal_headers(bytes) -> (wire, OutboxMeta)`
  (`outbox/strip.rs`), send through
  `trait OutgoingTransport { async fn send(&self, wire: &[u8], meta: &OutboxMeta) -> Result<SendReceipt, SendError>; }`
  (`outbox/transport.rs`), chosen by `transport_for(account_kind)` (`SmtpTransport`
  wraps 13.2; Phases 21 and 33 add Exchange and NNTP arms), then the Sent copy
  (13.7, moved into `outbox/sent_copy.rs` as `save_sent_copy`), the disposition (14.1.5), draft deletion,
  address collection, row deletion, and `CoreEvent::MessageSent { sent_copy }`
  (Phase 16.4.5 listens). `send_now` becomes "queue with `send_at` = now",
  resolving `TODO(phase-14.4.3)`. Port `test_sendMessageLater.js` and
  `test_sendMessageLater_dsn_message_id.js` (ENVID equals the Message-ID).
  **Check:** `cargo nextest run -p mrv-sync test_outbox`.
- [ ] **14.4.4 Retry and go offline.** `outbox/retry.rs`: transient errors
  (`SmtpError::is_transient`) retry after 1, 5, 15 and 60 minutes, then hourly, up
  to 10 attempts; permanent errors and `RecipientRejected` fail at once with the
  reason; `AuthFailed` raises `AccountNeedsAuth` and holds the row. When the app
  comes online with queued mail, `offline.send_unsent_on_online` (`ask` by
  default) shows "Send 2 queued messages?" as a toast with Send. **Design refs:**
  `toast`. **Check:** fault tests with the fake SMTP server.
- [ ] **14.4.5 Show the Outbox.** `features/outbox/` in the standard feature
  layout: a sidebar item under All accounts, shown only when the outbox is not
  empty, and `outbox-list.tsx` with send time, state and error per row, and Send
  now, Edit (cancel and reopen as a draft) and Delete. Commands `outbox_list`,
  `outbox_send_now`, `outbox_cancel`. **Design refs:** `sidebar-item`,
  `inbox-list`, `inbox-row`, `error-state`. **Check:** `outbox-list.test.tsx`.
- [ ] **14.4.6 Commit.** `feat(sync): durable outbox and send queue`.

### 14.5 Undo send and scheduled send

**Outcome:** Sends wait a short, cancellable delay, and can be scheduled for later.

- [ ] **14.5.1 Undo send.** Follow `plan/decisions/0039-undo-and-scheduled-send.md` (recorded 2026-12-29)
  (delay window in the outbox; scheduling is local, so the app must be running;
  overdue rows send on next start). With `compose.undo_send_secs` > 0, `send`
  sets `send_at` = now + delay and the UI shows "Sending in 10 s · Undo" with a
  countdown. Undo calls `outbox_cancel` and reopens the composer from the blob as
  a draft session with attachments. Too late (`sending`) shows "Already sent".
  **Design refs:** `toast`. **Check:** paused-time test in
  `crates/mrv-sync/tests/undo_send.rs`.
- [ ] **14.5.2 Scheduled send.** `features/composer/send-button-menu/send-button-menu.tsx`:
  Send now, Tomorrow 8:00, Monday 8:00, and "Pick date and time…" (a dialog in
  local time). `schedule-presets.logic.ts` computes the presets from "now".
  Ctrl+Shift+Enter opens the menu (Thunderbird's Send Later key). Scheduled rows
  show their time in the Outbox; rows overdue at startup send then, with a toast.
  **Design refs:** `send-button-menu`, `dialog`. **Check:**
  `schedule-presets.logic.test.ts` and `send-button-menu.test.tsx`.
- [ ] **14.5.3 Commit.** `feat(compose): undo send and scheduled send`.

### 14.6 Signatures

**Outcome:** Each identity has an HTML signature placed by Thunderbird's rules.

- [ ] **14.6.1 Edit signatures.** `features/settings/signature-editor/` (standard
  layout) edits `identities.signature_html` with the composer's editor (exported
  from `features/composer/index.ts`), plus rows for `compose.sig_on_reply`,
  `compose.sig_on_forward`, `compose.sig_bottom` and
  `compose.suppress_sig_separator`. **Design refs:** `signature-editor`,
  `settings-row`. **Check:** `signature-editor.test.tsx`.
- [ ] **14.6.2 Insert signatures.** `crates/mrv-compose/src/signature/signature_block.rs`:
  `signature_block(identity, kind, quoted, prefs) -> Option<SignatureBlock>`
  following `ProcessSignature` and `BuildBodyMessageAndSignature`: `-- ` separator
  unless suppressed or placed above the quote; plain text through
  `html_to_text`. A TipTap `signature` node makes `getContext()` report
  `inSignature`. **Check:** table tests per compose kind.
- [ ] **14.6.3 Swap on identity change.** Resolve `TODO(phase-14.6.3)`: switching
  identity replaces the signature node and keeps the caret (`LoadIdentity`).
  **Design refs:** `composer-full`. **Check:** `composer-identity-switch.test.tsx`.
- [ ] **14.6.4 Commit.** `feat(compose): signatures per identity`.

### 14.7 Templates and snippets

**Outcome:** Reusable templates (whole messages) and snippets (text blocks) are a
keystroke away.

- [ ] **14.7.1 Templates.** "Save as template" stores the message in the
  identity's Templates folder (`copies.templates_folder` or the Templates
  special-use folder) like a draft. `ComposeService::new_from_template(id)` opens a
  copy; editing a template in place uses `ComposeKind::Template`. **Check:**
  `crates/mrv-compose/tests/templates.rs`.
- [ ] **14.7.2 Reply with a template.** `ComposeService::reply_with_template(message, template)`
  builds and queues a reply without UI, for Phase 16.3.3. Port `test_autoReply.js`
  (refuses a message not addressed to us, Latin-1 and UTF-8, no From). **Check:**
  `cargo nextest run -p mrv-compose test_reply_with_template`.
- [ ] **14.7.3 Snippets.** `src/snippets/` with CRUD on `compose.snippets`
  (`{ id, name, shortcut, body_html }`) and `snippet_vars.rs` filling
  `{{first_name}}`, `{{name}}` and `{{my_name}}` from the first recipient and the
  identity. **Check:** unit tests.
- [ ] **14.7.4 Add the picker.** `features/composer/snippets-picker/snippets-picker.tsx`
  with Snippets and Templates tabs and search; opens from the toolbar, with
  Ctrl+; , or by typing `;` and a name. Snippets insert at the caret through
  `ComposerApi`. **Design refs:** `snippets-picker`, `dropdown-menu`. **Check:**
  `snippets-picker.test.tsx`.
- [ ] **14.7.5 Commit.** `feat(compose): templates and snippets`.

### 14.8 Send checks (forgotten attachment, big files, public recipients)

**Outcome:** Common mistakes are caught before the message leaves.

- [ ] **14.8.1 Detect attachment keywords.** `crates/mrv-compose/src/send_checks/attachment_keywords.rs`:
  `attachment_keywords(text, keywords) -> Vec<String>` ports
  `getAttachmentKeywords` over the body without quote and signature; the default
  list comes from Thunderbird's `composeMsgs.properties`. Port
  `test_attachmentChecker.js`. **Check:**
  `cargo nextest run -p mrv-compose attachment_keywords`.
- [ ] **14.8.2 Warn about big files.** Adding a file over `compose.big_attachment_kb`
  (5120) marks its chip "Large file", and the total is compared with
  `smtp.max_size` (13.6.4). **Design refs:** `composer-attachments`. **Check:**
  component test.
- [ ] **14.8.3 Warn about public recipients.** At `compose.public_recipients_threshold`
  (15) To+Cc addresses, a notice offers "Move to Bcc", which moves every To and Cc
  pill to Bcc (`checkPublicRecipientsLimit`). **Design refs:** `composer-recipients`.
  **Check:** component test.
- [ ] **14.8.4 Ask before sending.** Extend `validate_for_send` with
  `SendProblem::ForgottenAttachment { keywords }` when `compose.attachment_reminder`
  is on and nothing is attached. The keyword notice also shows while typing
  (500 ms debounce). **Design refs:** `dialog`. **Check:**
  `apps/desktop/e2e/send-checks.spec.ts`.
- [ ] **14.8.5 Commit.** `feat(compose): send checks`.

### 14.8a Receipts (MDN and DSN)

**Outcome:** Users can request read and delivery receipts and answer read-receipt
requests by Thunderbird's policy.

- [ ] **14.8a.1 Request receipts.** The send button menu gets "Request read
  receipt" (`Disposition-Notification-To`, RFC 8098 §2.1;
  `getDispositionNotificationTo`) and "Request delivery notification" (DSN,
  13.2.4), defaulting from `receipts.request_mdn` and `receipts.dsn_request`.
  **Design refs:** `send-button-menu`. **Check:** snapshot test of the headers.
- [ ] **14.8a.2 Flag incoming requests.** `crates/mrv-mailbox/src/ingest/mdn_flags.rs`:
  a message with `Disposition-Notification-To` and no `$MDNSent` gets
  `MDNReportNeeded` (`0x00400000`); `$MDNSent` sets `MDNReportSent`
  (`0x00800000`). Extend 9.2.1 `fetch_headers` (`crates/mrv-imap/src/messages/fetch_headers.rs`):
  add `DISPOSITION-NOTIFICATION-TO` and `RETURN-PATH` to its fixed
  `HEADER.FIELDS` list, mapped in `header_mapping.rs` (9.2.3). **Check:** unit tests.
- [ ] **14.8a.3 Decide.** `crates/mrv-compose/src/mdn/policy.rs`:
  `decide_mdn(ctx) -> MdnDecision::{Never, Send, Ask, SendDenied}` ports
  `ProcessSendMode`, `MailAddrMatch`, `NotInToOrCc` and `ValidateReturnPath` with
  `receipts.mdn_enabled`, `mdn_not_in_to_cc`, `mdn_outside_domain` and
  `mdn_other` (all "ask"). Port `test_mdnFlags.js` and `test_askuser.js`.
  **Check:** `cargo nextest run -p mrv-compose test_mdn`.
- [ ] **14.8a.4 Build and send the MDN.** `src/mdn/build_mdn.rs`: `multipart/report;
  report-type=disposition-notification` (RFC 8098 §3) with the human-readable part,
  the `message/disposition-notification` part (Reporting-UA, Final-Recipient,
  Original-Message-ID, Disposition `manual-action/MDN-sent-manually; displayed` or
  the automatic form) and the original headers (`CreateFirstPart`…`CreateThirdPart`).
  It is queued with no undo delay and no Sent copy, then `MDNReportSent` and
  `$MDNSent` are stored (`StoreMDNSentFlag`). **Check:** snapshot test.
- [ ] **14.8a.5 Ask in the reader.** When the reader marks a message read and its
  decision is Ask, the message card shows "Alice asked for a read receipt · Send ·
  Ignore"; Ignore clears `MDNReportNeeded` so it never asks again.
  **Design refs:** `remote-content-banner`, `message-card`. **Check:**
  `receipt-banner.test.tsx`.
- [ ] **14.8a.6 Commit.** `feat(compose): read and delivery receipts`.

### 14.8b Inline reply composer

**Outcome:** Replies open inside the thread, and can pop out to a tab or window.

- [ ] **14.8b.1 Build the inline composer.** `features/composer/inline/composer-inline.tsx`
  reuses the editor, recipients and attachments with a compact "To Alice, Bob ·
  Edit" line, the collapsed quote, Send with the send button menu, and Pop out
  (the session lives in the core, so nothing is lost). Export it from
  `features/composer/index.ts`. **Design refs:** `composer-inline`. **Check:**
  `composer-inline.test.tsx`.
- [ ] **14.8b.2 Put it in the thread.** Add a reply slot under the focused message
  card in `features/reader/thread-view/` (5.7.2). Ctrl+R in the reader opens the
  inline composer; reopening the thread shows an unfinished inline reply again
  (session looked up by origin message). **Design refs:** `thread-view`,
  `message-card`. **Check:** component test.
- [ ] **14.8b.3 Show the sent reply.** After sending, the inline composer
  collapses and the Sent copy joins the thread through References (Phase 4.5).
  **Check:** `apps/desktop/e2e/inline-reply.spec.ts`.
- [ ] **14.8b.4 Commit.** `feat(composer): inline reply composer`.

## Learning site pages

Site: `learn/phase-14/`. Walkthrough topics (one page each):

1. `04-walkthrough/01-reply-recipients.md`: `reply_recipients` and its parts, case by case against `OnStopRequest`.
2. `04-walkthrough/02-forwarding.md`: inline and attached forwards, subject and threading headers.
3. `04-walkthrough/03-quoting.md`: `build_quote`, `strip_signature`, the quote node and `reply_layout`.
4. `04-walkthrough/04-drafts.md`: `build_draft`, `save_draft`, replacement on the server, autosave and reopening.
5. `04-walkthrough/05-the-outbox.md`: the table, `outbox_worker`, `strip_internal_headers` and transports.
6. `04-walkthrough/06-retries-and-offline-sending.md`: `outbox/retry.rs` and the online prompt.
7. `04-walkthrough/07-undo-and-scheduled-send.md`: the delay window, cancel-and-reopen, presets.
8. `04-walkthrough/08-signatures.md`: `signature_block` and the placement rules.
9. `04-walkthrough/09-templates-and-snippets.md`: templates as messages, `reply_with_template`, snippet variables.
10. `04-walkthrough/10-send-checks.md`: `attachment_keywords`, big files and public recipients.
11. `04-walkthrough/11-read-receipts.md`: MDN flags, `decide_mdn`, `build_mdn` and DSN requests.
12. `04-walkthrough/12-inline-reply.md`: the inline composer and the thread slot.

## How to test

**Automated**

| Test | Location | Covers |
|---|---|---|
| Reply recipients | `crates/mrv-compose/src/reply/reply_recipients_tests.rs` | Port of `browser_replyAddresses.js` |
| Forward | `crates/mrv-compose/tests/test_forward_inline.rs` | Ports; attached forward |
| Quoting | `crates/mrv-compose/src/quote/*` | Quote, signature strip (port), layout |
| Drafts | `crates/mrv-compose/tests/test_drafts.rs` | Ports: IMAP drafts, offline data loss, reopen |
| Outbox | `crates/mrv-sync/tests/test_outbox.rs` | Ports: send later, DSN ENVID; strip headers; transports |
| Undo send | `crates/mrv-sync/tests/undo_send.rs` | Cancel window, too late |
| Templates | `crates/mrv-compose/tests/templates.rs`, `test_reply_with_template.rs` | Port of `test_autoReply.js` |
| Send checks | `crates/mrv-compose/src/send_checks/attachment_keywords_tests.rs` | Port of `test_attachmentChecker.js` |
| MDN | `crates/mrv-compose/tests/test_mdn.rs` | Ports: flags, ask |
| UI | `features/composer/**/*.test.tsx`, `features/outbox/*.test.tsx`, `features/settings/signature-editor/*.test.tsx` | Menus, inline composer, outbox, signatures |
| E2E | `apps/desktop/e2e/reply.spec.ts`, `send-checks.spec.ts`, `inline-reply.spec.ts` | User flows |

Command: `just test` (plus `just e2e`)

**Manual checks**

1. Reply to a message that has Reply-To set → To is the Reply-To address; Reply all adds the other recipients without you.
2. Reply to a mailing-list post with Ctrl+Shift+L → To is the list address.
3. Forward a message with a PDF inline → the PDF is attached; forward as attachment → a `.eml` is attached.
4. Reply with "reply above quote" on for the identity → the caret is above the quote and the signature sits above the quote.
5. Type a reply, wait for "Saved", kill the app, restart → the draft is in Drafts, and another client sees one copy only.
6. Send and click Undo within 10 s → the composer reopens with text and attachments; nothing was sent.
7. Schedule a message for 2 minutes from now → it waits in the Outbox, then is sent and appears in Sent.
8. Turn the network off and send → the Outbox shows it; turn the network on → the "Send queued messages?" toast sends it.
9. Write "please see attached" and send without attachments → the forgotten-attachment dialog appears.
10. Paste 16 addresses into To → the public-recipients notice appears; "Move to Bcc" moves them.
11. Open a message that requests a read receipt → the banner asks; Send delivers a receipt; reopening the message doesn't ask again.

## Done criteria

- [ ] The visible result works as described, checked by hand.
- [ ] Every step above is ticked.
- [ ] `just ci` passes (lint, sizes, tests, bindings fresh).
- [ ] No draft is lost across a crash after the last autosave or on close (draft tests pass, including the offline case).
- [ ] An outbox send never reaches the server with `Bcc` or `X-Mrv-*` headers (`strip.rs` tests plus the fake server recorder).
- [ ] B16 still holds for reply and inline composers (≤ 150 ms, `e2e/perf/composer-open.spec.ts` extended).
- [ ] Decisions 0038 and 0039 are recorded.
- [ ] The learning site `learn/phase-14/` builds with `just learn-phase 14`, all 12 walkthrough pages exist, and all includes resolve.
- [ ] The hub lists this phase.

## Post-phase checklist

- [ ] Remove dead code, debug logging and stray `TODO`s (each remaining TODO names a future step).
- [ ] Record any decisions in `plan/decisions/` and any plan changes in `plan/PLAN-CHANGES.md` (sub-phases 14.8a and 14.8b).
- [ ] Update `design/references/catalog.md` (accepted differences, missing references such as the read-receipt banner).
- [ ] Design provenance audit: every UI `.tsx` added in this phase starts with a `// design-ref:` line naming real surfaces and library entries, `check_work.py` passes, and no screen was invented where the library had a reference.
- [ ] Take demo screenshots (inline reply, undo toast, schedule menu, outbox, forgotten-attachment dialog) into `learn/phase-14/src/images/` and fill `00-overview.md`.
- [ ] Build the learning site (`just learn`), add the phase row to `learn/hub/src/phases.md`, and merge the glossary.
- [ ] Mark the phase done in `plan/README.md`.
- [ ] Commit: `docs(plan): complete phase 14`.
- [ ] Demo the visible result to the user. List what was built, anything skipped and why, and any open questions.
