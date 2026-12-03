# Phase 13: Composer and sending

> Part D: Composing · Previous: [Phase 12](phase-12-unified-views.md) · Next: [Phase 14](phase-14-reply-drafts-queue.md)

## Goal and visible result

**Goal:** Write and send a new email. Build MIME with Thunderbird's encoding
choices on top of `mail-builder`, send it over SMTP on top of `lettre` with
Thunderbird's extension handling, and save a copy to Sent through the pending-ops
queue. The composer is a rich-text editor with recipient pills, autocomplete from
collected addresses and drag-and-drop attachments, and opens as a tab or a window.

**Visible result:**

1. Run `just dev` and press Ctrl+N. A composer tab opens in under 150 ms (B16).
2. Type "ali" in To: a suggestion "Alice Doe <alice@example.com>" appears from
   addresses you sent to before. Press Enter: it becomes a pill.
3. Write a subject and a body with **bold** text and a list. Drag a PDF from the
   file manager onto the composer: an attachment chip appears.
4. Press Ctrl+Enter. A "Sending…" toast turns into "Sent". The message is in
   Sent at once (even offline, the copy is queued) and reaches the recipient.
5. Click "Pop out" on a composer tab: the same draft continues in its own window.

## Pre-phase checklist

- [ ] Phase 12 is marked done in `plan/README.md`.
- [ ] `crates/mrv-testkit/src/fake_smtp/` exists with EHLO, STARTTLS and AUTH (Phase 6.4/6.5). This phase adds the mail transaction.
- [ ] SASL encoders in `crates/mrv-net/src/sasl/` (6.5.1) and XOAUTH2/OAUTHBEARER (7.4) exist.
- [ ] The `compose` tab type placeholder exists in `features/composer/` (Phase 3.5.5) and `compose.new` is bound to Ctrl+N (3.6.2).
- [ ] Phase 11 `append` ops and the replayer work (Sent copies use them).
- [ ] **User action:** for the manual checks, an account whose SMTP server accepts mail, and a second address to receive it.
- [ ] Read every file in "Thunderbird reference files" below.
- [ ] Open every design surface listed in "Notion Mail design reference" in `design/references/catalog.md`.
- [ ] **Design-first:** run `python3 .claude/skills/mrvmail/scripts/design.py refs 13` and open every Figma frame (Figma tools; `design.py figma <label>` gives fileKey/nodeId) and screenshot it lists. Build from those references, never from memory (rules §6).

## Thunderbird reference files

| Path | What to study | Copy / Simplify / Skip |
|---|---|---|
| `TB/mailnews/compose/src/MimeMessage.sys.mjs` | `_whatAreTheMainParts`, `_gatherMainParts` (plain, HTML or multipart/alternative; `format=flowed` on plain), `_gatherMimeHeaders`, `_gatherAttachmentParts`, `_gatherEmbeddedParts` | **Copy** the part structure. **Skip** crypto encapsulation (Phases 25–26) |
| `TB/mailnews/compose/src/MimePart.sys.mjs` | `setHeader`, `getEncodedBodyString`, `_isText`, `MimeMultiPart` boundaries | **Simplify**: `mail-builder` writes the parts |
| `TB/mailnews/compose/src/MimeEncoder.sys.mjs` | `pickEncoding` (base64 for binary and mixed newlines; QP for lines over `LINELENGTH_ENCODING_THRESHOLD` = 990; base64 instead of QP for flowed plain text, RFC 3676 §4.2; base64 when over 10% unprintable; 8bit/7bit otherwise; never re-encode `message/rfc822`) | **Copy** as `pick_encoding` |
| `TB/mailnews/compose/src/MimeMessageUtils.sys.mjs` | `convertToPlainText`, `getReferences` (trim under 998 chars, keep the first), `getInReplyTo`, `makeContentId`, `makeFilenameQtext` | **Copy** the rules |
| `TB/mailnews/compose/src/SmtpClient.sys.mjs` | `useEnvelope` (no CR/LF in addresses; IDN to ACE without SMTPUTF8; bad local part is an error; `BODY=8BITMIME`, `SMTPUTF8` only for non-ASCII, `SIZE=`, `RET=`/`ENVID=`), `_getRCPTParameters` (`NOTIFY=`), `_actionDATA` (accept 250 as well as 354), `_actionEHLO` → `_actionCLIENTID`, `_getHelloArgument` (`[address]` literal), `_actionRCPT` | **Copy** the behavior on top of `lettre` |
| `TB/mailnews/test/fakeserver/Smtpd.sys.mjs` | `SMTP_RFC2821_handler` (`EHLO`, `MAIL`, `RCPT`, `DATA`, `RSET`, `CLIENTID`) | **Copy** into `fake_smtp` |
| `TB/mailnews/compose/src/nsMsgCompFields.cpp` | The `MsgHeaderID` field list, `SetDeliveryFormat`, `GetBodyIsAsciiOnly`, `SplitRecipientsEx` | **Simplify** into `ComposeFields` |
| `TB/mail/components/compose/content/MsgComposeCommands.js` | `LoadIdentity` (swap Reply-To, auto Cc/Bcc, receipt and DSN only if the user didn't touch them), `determineSendFormat` (Auto: plain if convertible, else both), `GenericSendMessage` (subject whitespace fix, empty-subject prompt), `CheckValidEmailAddress` | **Copy** the rules; rebuild the UI |
| `TB/mail/modules/MailUtils.sys.mjs` | `getBestIdentity` (hint match, catch-all hints, default identity), `getIdentityForHeader` | **Copy** |
| `TB/mail/components/compose/content/addressingWidgetOverlay.js` | `recipientAddPills`, `addressInputOnBeforeHandleKeyDown`, `editAddressPill`, `DropRecipient`, `showAndFocusAddressRow` | **Copy** the pill behavior |
| `TB/mailnews/compose/src/AddressCollector.sys.mjs` | `collectSingleAddress`: update only a missing display name; never touch a secondary address | **Copy** into a small table until Phase 22 |
| `TB/mailnews/compose/src/MessageSend.sys.mjs` | `_doFcc`, `_mimeDoFcc` (retry, don't save, save locally), `_promptForFccRecovery` | **Simplify**: the local Sent copy always exists; the server copy is a pending `append` |
| `TB/mailnews/mailnews.js` | `mail.strictly_mime`, `mail.strictly_mime.parm_folding`, `mailnews.send_plaintext_flowed`, `mailnews.wraplength` (72), `mail.default_send_format`, `mail.identity.default.compose_html`, `mail.identity.default.fcc`, `fcc_reply_follows_parent`, `mail.collect_email_address_outgoing`, `mail.dsn.*`, `mail.smtpserver.default.max_messages_per_connection` | **Copy** the defaults |

**Thunderbird tests to port:**

- `TB/mailnews/compose/test/unit/test_smtpClient.js` (`testClientIdentityExtension`, `testNonAsciiAuth`, `testDeduplicateRecipients`, `testQueuedSendErrors`) → `crates/mrv-smtp/tests/test_smtp_client.rs`
- `TB/mailnews/compose/test/unit/test_smtp8bitMime.js` → `crates/mrv-smtp/tests/test_smtp_8bit_mime.rs`
- `TB/mailnews/compose/test/unit/test_sendMailAddressIDN.js` (`plainASCIIRecipient`, `domainContainsNonAscii`, `localContainsNonAscii`, `invalidCharNoAt`) → `crates/mrv-smtp/tests/test_send_mail_address_idn.rs`
- `TB/mailnews/compose/test/unit/test_smtpAuthMethods.js` → `crates/mrv-smtp/tests/test_smtp_auth_methods.rs`
- `TB/mailnews/compose/test/unit/test_attachment.js` and `test_attachment_intl.js` → `crates/mrv-mime/tests/test_attachment.rs`
- `TB/mailnews/compose/test/unit/test_fccReply.js` and `test_fccFailure.js` (retry and local-copy cases) → `crates/mrv-sync/tests/test_fcc.rs`
- `TB/mail/test/browser/message-header/browser_replyIdentity.js` (identity matching cases) → `crates/mrv-compose/src/identity/pick_identity_tests.rs`

## Notion Mail design reference

| Surface | Used in steps | Notes |
|---|---|---|
| `composer-full` | 13.4.2, 13.8.1–13.8.5 | Tab and window layout, From selector, footer |
| `composer-recipients` | 13.5.4 | To/Cc/Bcc rows, pills, invalid pill, autocomplete list |
| `composer-toolbar` | 13.4.5 | Formatting buttons and slash menu |
| `composer-attachments` | 13.6.3 | Chips, drop zone highlight, total size |
| `attachment-chip` | 13.6.3 | Reuse the reader's chip styling |
| `dropdown-menu`, `tooltip` | 13.4.5, 13.5.4, 13.8.2 | Slash menu, suggestions, identity menu |
| `dialog`, `toast` | 13.8.5 | Empty-subject prompt, Sending/Sent toasts |

**Library entries** (from `design/references/usage-map.md`; `design.py refs 13` lists the exact Figma entries):
every icon comes from **U1** icons (Notion Icons); this phase also builds from **U3** delivery and payment illustrations (Ecommerce Club); **U5** document layout (Page 1, Page 2, Wikis).
Each UI file records the entries it used in its `// design-ref:` line.

## Data model changes

`crates/mrv-store/migrations/1301_collected_addresses.sql` (**new table**, not in
06-data-model; Phase 22.3 moves its rows into contacts):

```sql
CREATE TABLE collected_addresses (id INTEGER PRIMARY KEY,
  email TEXT NOT NULL COLLATE NOCASE UNIQUE, display_name TEXT,
  use_count INTEGER NOT NULL DEFAULT 0, last_used_at INTEGER NOT NULL);
CREATE INDEX collected_addresses_name ON collected_addresses(display_name COLLATE NOCASE);
```

Settings keys (no DDL): app `compose.send_format` (`auto`), `compose.collect_outgoing`
(true); identity `compose.compose_html` (true, the Phase 28 name); account `smtp.clientid` (a UUID, created
on first use) and `smtp.max_size` (learned from EHLO `SIZE`). Sent copies use
`messages`, `message_locations` and `pending_ops` as they are.

## Sub-phases and steps

### 13.1 MIME builder

**Outcome:** `mrv-mime` builds correct RFC 5322/MIME messages with Thunderbird's
encoding choices.

- [ ] **13.1.1 Wrap `mail-builder`.** Add `mail-builder` to `mrv-mime`.
  `crates/mrv-mime/src/build/outgoing.rs`: `OutgoingMessage { from, to, cc, bcc, reply_to, subject, date, message_id, in_reply_to, references, body: OutgoingBody, attachments, extra_headers }`
  and `build_message(msg: &OutgoingMessage, opts: &BuildOptions) -> Result<Vec<u8>, BuildError>`.
  Spike whether `mail-builder` lets us force a transfer encoding per part; if not,
  pass pre-encoded bodies. Record it in `plan/decisions/0035-mime-building.md`.
  **Check:** `cargo nextest run -p mrv-mime build_minimal` parses back with the
  Phase 4.3 parser.
- [ ] **13.1.2 Choose transfer encodings.** `build/encoding.rs`:
  `fn pick_encoding(facts: &BodyFacts, ctx: EncodingContext) -> TransferEncoding`
  ports `MimeEncoder.pickEncoding`, with `analyze_body(bytes) -> BodyFacts`
  (max line length, high-bit, unprintable and NUL counts, newline kinds).
  8bit is chosen only when `ctx.eight_bit_ok` (server has 8BITMIME and
  `mail.strictly_mime` is off). **Check:** table tests for each branch.
- [ ] **13.1.3 Encode headers.** `build/headers.rs`: RFC 2047 encoded-words for
  non-ASCII text, RFC 2231 `filename*=` plus the legacy `name=` parameter
  (`mail.strictly_mime.parm_folding` = 1), `Message-ID` as
  `<uuid@domain-of-from>`, `Date`, `MIME-Version`. No `User-Agent` header (privacy).
  `references_header(refs)` trims under 998 characters keeping the first
  reference (`getReferences`). **Check:** `insta` snapshots.
- [ ] **13.1.4 Write format=flowed.** `build/flowed.rs`: `to_flowed(text, width: 72) -> String`
  (RFC 3676 §4.2 soft breaks with a trailing space, §4.4 space-stuffing of lines
  starting with space, `>` or `From `, the `-- ` separator never flowed), and
  `Content-Type: text/plain; charset=UTF-8; format=flowed`. **Check:** unit tests,
  including quoted lines.
- [ ] **13.1.5 Build the part tree.** `build/structure.rs`:
  `fn part_tree(body: &OutgoingBody, format: SendFormat, attachments: &[AttachmentSpec]) -> PartTree`:
  plain only, HTML only, or `multipart/alternative` (plain first, RFC 2046 §5.1.4);
  `multipart/related` around HTML with inline images; `multipart/mixed` with
  attachments (`_gatherMainParts`). `build/html_to_text.rs`:
  `html_to_text(html) -> String` keeps link targets ("text <url>"), list markers
  and `>` quotes (`convertToPlainText`). **Check:** snapshot `.eml` files with a
  fixed seed for boundaries, IDs and dates.
- [ ] **13.1.6 Port the attachment tests.** `test_attachment.js` (binary after a
  text attachment, sniffed content type) and `test_attachment_intl.js`
  (non-ASCII file names) in `crates/mrv-mime/tests/test_attachment.rs`. **Check:**
  `cargo nextest run -p mrv-mime test_attachment`.
- [ ] **13.1.7 Commit.** `feat(mime): build outgoing messages`.

### 13.2 SMTP client and auth

**Outcome:** `mrv-smtp` sends a message with the right extensions and clear,
classified errors, tested against an extended fake SMTP server.

- [ ] **13.2.1 Spike `lettre`.** In `crates/mrv-smtp/examples/lettre_spike.rs` try
  lettre's low-level `SmtpConnection`: read EHLO capabilities, STARTTLS, AUTH with
  our SASL encoders, send `CLIENTID` as a raw command, and send `MAIL FROM` with
  custom parameters. Record the result, and the fallback (a small client on
  `mrv-net` streams reusing the Phase 6.5.3 code), in
  `plan/decisions/0036-smtp-client.md`. **Check:** the spike sends to the fake server.
- [ ] **13.2.2 Connect and authenticate.** `crates/mrv-smtp/src/session/connect.rs`:
  `SmtpSession::connect(cfg: &SmtpConfig, auth: SmtpAuth) -> Result<SmtpSession, SmtpError>`.
  EHLO uses the `[address]` literal (`_getHelloArgument`). When the server lists
  `CLIENTID`, send `CLIENTID UUID <smtp.clientid>` after EHLO and before AUTH, as
  `_actionEHLO` does. AUTH uses the Phase 6.5 mechanism order and 7.4 OAuth.
  **Check:** port `testClientIdentityExtension`, `testNonAsciiAuth` and
  `test_smtpAuthMethods.js`.
- [ ] **13.2.3 Build the envelope.** `crates/mrv-smtp/src/envelope/envelope.rs`:
  `Envelope::new(from, recipients, size) -> Result<Envelope, SmtpError>`. Reject
  CR or LF in any address, drop duplicate recipients, and without `SMTPUTF8`
  convert non-ASCII domains to ACE (`idna`) and fail on a non-ASCII local part
  (`useEnvelope`). **Check:** port `test_sendMailAddressIDN.js` and
  `testDeduplicateRecipients`.
- [ ] **13.2.4 Add MAIL and RCPT parameters.** `envelope/params.rs`:
  `mail_params(caps, env, opts) -> Vec<String>`: `BODY=8BITMIME` (unless strictly
  MIME), `SMTPUTF8` only when an address is non-ASCII (RFC 6531 §3.4),
  `SIZE=<n>` (RFC 1870; fail early when over the advertised limit and store it as
  `smtp.max_size`), and with DSN requested `RET=FULL ENVID=<message-id>` (RFC 3461
  §4.3–4.4). `rcpt_params` adds `NOTIFY=SUCCESS,FAILURE,DELAY` or `NEVER` from
  the `mail.dsn.request_*` defaults. **Check:** table tests.
- [ ] **13.2.5 Send the data.** `session/transaction.rs`:
  `SmtpSession::send(&mut self, env: &Envelope, bytes: &[u8]) -> Result<SendReceipt, SmtpError>`.
  Accept `250` as well as `354` after `DATA` (`_actionDATA`), normalize to CRLF,
  dot-stuff, and fail with the address and code when a `RCPT` is refused. Reuse a
  session for up to 10 messages (`max_messages_per_connection`). **Check:** port
  `test_smtp8bitMime.js` and `testQueuedSendErrors`.
- [ ] **13.2.6 Classify errors.** `crates/mrv-smtp/src/error.rs`: `SmtpError` with
  `AuthFailed`, `RecipientRejected { address, code }`, `TooLarge { limit }`,
  `Tls`, `Io`, `Protocol { code, text }`, and `is_transient()` (4xx and I/O) for
  Phase 14 retries. **Check:** unit tests.
- [ ] **13.2.7 Extend the fake SMTP server.** `crates/mrv-testkit/src/fake_smtp/`:
  add `MAIL`, `RCPT`, `DATA`, `RSET`, `NOOP`, `CLIENTID` and a received-message
  recorder, ported from `SMTP_RFC2821_handler` in `Smtpd.sys.mjs`; extension
  switches (8BITMIME, SMTPUTF8, SIZE n, DSN, CLIENTID); faults (DATA answered with
  250, refuse a recipient, 552 too large). **Check:**
  `cargo nextest run -p mrv-testkit fake_smtp`.
- [ ] **13.2.8 Commit.** `feat(smtp): send mail with lettre and thunderbird's extension rules`.

### 13.3 Compose model and identities

**Outcome:** A `ComposeService` holds compose sessions, picks identities and
decides the send format.

- [ ] **13.3.1 Create `crates/mrv-compose`.** It depends on `mrv-mime`,
  `mrv-mailbox`, `mrv-accounts`, `mrv-store` and `mrv-sync`. `src/model/fields.rs`:
  `ComposeFields` (from, to, cc, bcc, reply_to, subject, priority, references,
  in_reply_to, body, attachments, send_format, return_receipt, request_dsn).
  `src/model/session.rs`: `ComposeSession { id, kind: ComposeKind, identity_id, fields, origin, draft, dirty }`
  with `ComposeKind::{New, Reply, ReplyAll, ReplyToList, ForwardInline, ForwardAsAttachment, Draft, Template, EditAsNew, MailTo}`
  (the reply and draft kinds are filled in Phase 14). **Check:** `cargo check -p mrv-compose`.
- [ ] **13.3.2 Pick identities.** `src/identity/pick_identity.rs`:
  `best_identity(identities, hints: &[EmailAddress], use_default) -> (IdentityId, Option<EmailAddress>)`
  ports `getBestIdentity` (exact match, then catch-all hints, then default or
  first), and `identity_for_new(ctx)` uses the account selected in the sidebar.
  Port the `browser_replyIdentity.js` cases. **Check:**
  `cargo nextest run -p mrv-compose pick_identity`.
- [ ] **13.3.3 Switch identity.** `src/identity/switch_identity.rs`:
  `switch_identity(session, from, to) -> FieldsPatch` swaps Reply-To and the
  auto Cc/Bcc lists (`copies.cc_list`, `copies.bcc_list`), and swaps return
  receipt and DSN only when the user hasn't changed them (`LoadIdentity`).
  Leave `TODO(phase-14.6.3): swap the signature`. **Check:** unit tests.
- [ ] **13.3.4 Decide the send format.** `crates/mrv-mime/src/build/convertible.rs`:
  `body_convertible(html) -> Convertible::{Plain, Altering}` (plain when only
  paragraphs, line breaks and bare links). `src/model/send_format.rs`:
  `determine_send_format(fields, setting) -> SendFormat` ports
  `determineSendFormat`. **Check:** table tests.
- [ ] **13.3.5 Validate before sending.** `src/send_checks/validate.rs`:
  `validate_for_send(fields) -> Vec<SendProblem>`: no recipients, invalid
  addresses, empty subject; whitespace runs of 74+ in the subject collapse
  (`GenericSendMessage`). **Check:** unit tests.
- [ ] **13.3.6 Expose the service.** `src/service.rs`: `ComposeService::{open, update, switch_identity, close, send}`
  and `from_mailto(MailtoFields)` (a `MailTo` session; Phase 32.1.4 parses the URL),
  with sessions in memory, `Core::compose()`, and Tauri commands
  `compose_open`, `compose_update`, `compose_switch_identity`, `compose_close`,
  `compose_send` in `src-tauri/src/features/compose/commands.rs`. **Check:**
  `just bindings`.
- [ ] **13.3.7 Commit.** `feat(compose): compose model, identities and send format`.

### 13.4 Rich-text editor

**Outcome:** A TipTap editor in `features/composer/editor/` with a toolbar and the
public hooks Phase 37 relies on.

- [ ] **13.4.1 Choose and install the editor.** Compare TipTap, Lexical and raw
  ProseMirror for paste handling, plain-text mode, decorations (Phase 37 ghost
  text) and bundle size; record `plan/decisions/0037-composer-editor.md`. Install
  pinned `@tiptap/react`, `@tiptap/pm`, `@tiptap/starter-kit`,
  `@tiptap/extension-link`, `@tiptap/extension-image`, `@tiptap/extension-underline`
  and `@tiptap/extension-placeholder`. **Check:** `pnpm -C apps/desktop build`.
- [ ] **13.4.2 Build the editor.** `features/composer/editor/composer-editor.tsx`,
  `use-composer-editor.ts` and `extensions.ts`. Keys: Ctrl+B/I/U, Ctrl+K link,
  Ctrl+Enter send. With identity `compose.compose_html` off, only paragraphs and hard
  breaks are allowed. Pasted HTML is cut down to the schema; pasted images go to
  13.6. **Design refs:** `composer-full`. **Check:** `composer-editor.test.tsx`.
- [ ] **13.4.3 Serialize the body.** `editor/serialize.logic.ts`:
  `toOutgoingBody(doc) -> { html, text? }`; plain mode sends text only. The core
  derives the plain part (13.1.5). **Check:** `serialize.logic.test.ts`.
- [ ] **13.4.4 Add the AI hooks.** `editor/composer-api.ts`:
  `createComposerApi(editor, session) -> ComposerApi { insertText, replaceSelection, getContext }`.
  `editor/composer-context.logic.ts` builds `ComposerContext` with `mode`,
  `draftId`, `identityId`, `accountId`, `threadId`, `replyToMessageId`,
  `bodyText` (without quote and signature), `selection` and `caret` (with
  `inQuote` and `inSignature`, which become real when 14.2 and 14.6 add quote and
  signature nodes). Export `useComposerApi` and the types from
  `features/composer/index.ts` (09-ai-readiness). **Check:**
  `composer-context.logic.test.ts` and `composer-api.test.ts`.
- [ ] **13.4.5 Add the toolbar.** `features/composer/composer-toolbar/composer-toolbar.tsx`:
  bold, italic, underline, link, bulleted and numbered lists, quote, clear
  formatting, and a `/` slash menu (heading, list, quote, divider).
  **Design refs:** `composer-toolbar`, `dropdown-menu`, `tooltip`. **Check:**
  `composer-toolbar.test.tsx`.
- [ ] **13.4.6 Commit.** `feat(composer): rich-text editor with public hooks`.

### 13.5 Recipient pills and autocomplete

**Outcome:** Recipients are pills, invalid ones are visible, and suggestions come
from collected addresses.

- [ ] **13.5.1 Collect outgoing addresses.** Add `1301_collected_addresses.sql`
  (DDL above), `crates/mrv-store/src/repos/collected_addresses/collected_addresses_repo.rs`, and
  `crates/mrv-compose/src/addresses/collect.rs`:
  `collect_outgoing(tx, recipients)` after each successful send when
  `compose.collect_outgoing` is on. Existing rows only get a missing display name
  and a higher `use_count` (`collectSingleAddress`). **Check:** unit tests.
- [ ] **13.5.2 Suggest addresses.** `src/addresses/autocomplete.rs`:
  `suggest(conn, query, exclude, limit) -> Vec<AddressSuggestion>` matches the
  start of the email, the display name or any name word, ignores case, skips
  addresses already used, orders by `use_count` then `last_used_at`, and adds own
  identities last. Leave `TODO(phase-22.4.1): ranking`. **Check:** unit tests.
- [ ] **13.5.3 Parse typed input.** `crates/mrv-mime/src/address/parse_input.rs`:
  `parse_recipient_input(text) -> Vec<ParsedRecipient>` splits on commas,
  semicolons and newlines outside quotes (RFC 5322 §3.4), and marks invalid
  entries instead of dropping them (`recipientAddPills`). **Check:** unit tests.
- [ ] **13.5.4 Build the recipient fields.** `features/composer/composer-recipients/`:
  `recipient-field.tsx` (To always; Cc and Bcc revealed on click,
  `showAndFocusAddressRow`), `recipient-pill.tsx` (invalid style, double-click to
  edit, Backspace removes the last pill, drag between fields), and
  `use-autocomplete.ts` (80 ms debounce; arrows move; Enter, Tab or comma commits,
  `addressInputOnBeforeHandleKeyDown`). Pasting many addresses makes many pills.
  **Design refs:** `composer-recipients`, `dropdown-menu`. **Check:**
  `recipient-field.test.tsx` and `recipient-input.logic.test.ts`.
- [ ] **13.5.5 Commit.** `feat(composer): recipient pills and autocomplete`.

### 13.6 Attachments

**Outcome:** Files can be attached by button or drag and drop, and images can be
inlined.

- [ ] **13.6.1 Stage attachments in the core.** `crates/mrv-compose/src/attachments/staging.rs`:
  `stage_file(session, path) -> StagedAttachment` copies the file into
  `<data_dir>/compose/<session_id>/` (so later deletion of the source doesn't
  break a draft or a queued send), detects the type (`infer`, then `mime_guess`),
  and records name and size. Staging is removed when the session ends. **Check:**
  unit tests with a temp dir.
- [ ] **13.6.2 Attach in MIME.** `crates/mrv-mime/src/build/attachments.rs`:
  `Content-Disposition: attachment` with RFC 2231 file names (13.1.3), encoding
  from `pick_encoding`; inline images get a `Content-ID` (`makeContentId`) inside
  `multipart/related`. **Check:** `test_attachment.rs` gains the inline case.
- [ ] **13.6.3 Drag, drop and pick.** `features/composer/composer-attachments/`:
  `attachment-list.tsx` (chips with name, size, remove, total size),
  `use-attachment-drop.ts` (Tauri `onDragDropEvent` for files from the desktop;
  images dropped on the editor body become inline), and an Attach button using
  `tauri-plugin-dialog`. **Design refs:** `composer-attachments`,
  `attachment-chip`. **Check:** `attachment-list.test.tsx`.
- [ ] **13.6.4 Warn about the server limit.** If the built size exceeds the
  learned `smtp.max_size`, show it before sending instead of failing at `MAIL`.
  **Check:** unit test with a fake limit.
- [ ] **13.6.5 Commit.** `feat(composer): attachments with drag and drop`.

### 13.7 Save to Sent

**Outcome:** Every sent message is in Sent at once and is appended to the server
by a pending op, online or not.

- [ ] **13.7.1 Find the Sent folder.** `crates/mrv-compose/src/fcc/fcc_folder.rs`:
  `fcc_folder(identity, origin) -> Option<FolderId>`: nothing when
  `copies.fcc_enabled` is off; `copies.fcc_folder` or the account's Sent folder;
  for replies with `copies.fcc_reply_follows_parent`, the original's folder. Port
  `test_fccReply.js`. **Check:** `cargo nextest run -p mrv-compose fcc_folder`.
- [ ] **13.7.2 Send now.** `crates/mrv-sync/src/send/send_now.rs`:
  `send_now(ctx, prepared: PreparedSend) -> Result<SendReceipt, SendError>`
  connects to the identity's outgoing server, sends, then in one transaction
  ingests the bytes into the Sent folder with `\Seen` (local row, `remote_uid`
  NULL) and enqueues `AppendOp` (Phase 11). `ComposeService::send` builds the
  MIME (13.1), calls `send_now` and then `collect_outgoing`. Leave
  `TODO(phase-14.4.3): route through the outbox`. **Check:**
  `crates/mrv-sync/tests/send_and_fcc.rs` (fake SMTP receives it; the fake IMAP
  Sent folder gets it after replay).
- [ ] **13.7.3 Handle FCC failures.** A failed append stays in the failed-ops
  dialog (11.3.6) with Retry and "Keep local copy only"; the local Sent row always
  exists, which covers Thunderbird's "save to Local Folders" choice. Port the
  retry and local-copy cases of `test_fccFailure.js`. **Check:**
  `cargo nextest run -p mrv-sync test_fcc`.
- [ ] **13.7.4 Commit.** `feat(sync): send now and save a copy to sent`.

### 13.8 Composer UI (inline, tab, window)

**Outcome:** The composer opens as a tab or a window, sends with feedback, and
opens within B16. The inline form comes in Phase 14.

- [ ] **13.8.1 Build the composer.** Replace the Phase 3.5.5 placeholder in
  `features/composer/` (standard feature layout): `composer.tsx` (From, recipients,
  subject, editor, attachments, footer), `use-compose-session.ts` (opens a
  session with `compose_open`, sends changes with `compose_update` debounced
  300 ms) and `composer.store.ts` (UI-only state). **Design refs:**
  `composer-full`. **Check:** `composer.test.tsx`.
- [ ] **13.8.2 Add the From selector.** `composer/from-select/from-select.tsx`:
  identities grouped by account as "Name <email>"; changing it calls
  `compose_switch_identity`. **Design refs:** `composer-full`, `dropdown-menu`.
  **Check:** component test.
- [ ] **13.8.3 Open as a tab.** Replace the 3.5.5 placeholder `compose` `TabTypeDefinition` in `app/tab-types.ts` with persisted
  state `{ sessionId }`; Ctrl+N and the sidebar's New button open it. Closing a
  changed composer asks "Discard this message?" until drafts exist
  (`TODO(phase-14.3.5)`). **Design refs:** `composer-full`, `dialog`. **Check:**
  `apps/desktop/e2e/composer.spec.ts`.
- [ ] **13.8.4 Open as a window.** `src-tauri/src/features/compose/window.rs`:
  `open_composer_window(app, session_id)` builds a `WebviewWindow` at
  `index.html?window=composer&session=<id>`, and `app/app.tsx` renders only the
  composer for that URL. "Pop out" moves a tab into a window without losing
  anything, because the session lives in the core. **Design refs:** `composer-full`.
  **Check:** by hand.
- [ ] **13.8.5 Send with feedback.** Ctrl+Enter or Send runs `validate_for_send`;
  an empty subject asks "Send without a subject?"; a "Sending…" toast becomes
  "Sent · View message". On failure the composer stays open with the classified
  error. **Design refs:** `composer-full`, `toast`, `dialog`. **Check:**
  `composer-send.test.tsx`.
- [ ] **13.8.6 Meet B16.** Emit `performance.mark("mrv:composer-ready")` when the
  editor can take input; prefetch the editor chunk when the app is idle.
  `apps/desktop/e2e/perf/composer-open.spec.ts` measures Ctrl+N → ready.
  **Check:** p95 ≤ 150 ms, recorded in `bench/baseline.json`.
- [ ] **13.8.7 Add a desktop smoke test.** `apps/desktop/e2e-desktop/send-message.spec.ts`
  (WebdriverIO + `tauri-driver`, fake IMAP and SMTP): compose, attach, send, and
  find the message in Sent and in the fake server's recorder. **Check:**
  `just e2e-desktop`.
- [ ] **13.8.8 Commit.** `feat(composer): composer tab and window`.

## Learning site pages

Site: `learn/phase-13/`. Walkthrough topics (one page each):

1. `04-walkthrough/01-building-mime.md`: `build_message`, `part_tree` and the snapshot tests, compared with `MimeMessage.sys.mjs`.
2. `04-walkthrough/02-picking-encodings.md`: `analyze_body` and `pick_encoding`, ported from `MimeEncoder.pickEncoding`.
3. `04-walkthrough/03-format-flowed.md`: `to_flowed` and RFC 3676 rules.
4. `04-walkthrough/04-smtp-session.md`: `SmtpSession::connect`, CLIENTID, AUTH and the lettre decision.
5. `04-walkthrough/05-envelope-and-extensions.md`: `Envelope::new`, `mail_params`, `rcpt_params`, the 250-instead-of-354 quirk.
6. `04-walkthrough/06-compose-model-and-identities.md`: `ComposeSession`, `best_identity`, `switch_identity`, `determine_send_format`.
7. `04-walkthrough/07-the-editor-and-its-hooks.md`: `composer-editor.tsx`, `createComposerApi`, `ComposerContext`.
8. `04-walkthrough/08-recipients-and-autocomplete.md`: `parse_recipient_input`, `suggest`, pills and keys.
9. `04-walkthrough/09-attachments.md`: staging, MIME parts and drag and drop.
10. `04-walkthrough/10-send-now-and-sent-copies.md`: `send_now`, the local Sent row, the `append` op and FCC failures.

## How to test

**Automated**

| Test | Location | Covers |
|---|---|---|
| Encodings, headers, flowed, structure | `crates/mrv-mime/src/build/*` | Each MIME rule, snapshots |
| Attachments | `crates/mrv-mime/tests/test_attachment.rs` | Ports, inline images |
| SMTP client | `crates/mrv-smtp/tests/test_smtp_client.rs`, `test_smtp_auth_methods.rs` | Ports: CLIENTID, non-ASCII auth, dedupe, queued errors |
| 8BITMIME and IDN | `crates/mrv-smtp/tests/test_smtp_8bit_mime.rs`, `test_send_mail_address_idn.rs` | Ports |
| Parameters and errors | `crates/mrv-smtp/src/envelope/params.rs`, `error.rs` | MAIL/RCPT params, classification |
| Fake SMTP | `crates/mrv-testkit/src/fake_smtp/` | Mail transaction, switches, faults |
| Identities | `crates/mrv-compose/src/identity/*` | Port of reply identity cases, switching |
| Send format and checks | `crates/mrv-compose/src/model/send_format.rs`, `send_checks/validate.rs` | Auto format, validation |
| Address collection and suggest | `crates/mrv-compose/src/addresses/*` | Collect rules, ordering |
| FCC | `crates/mrv-sync/tests/send_and_fcc.rs`, `test_fcc.rs` | Sent copy, ports |
| Editor and hooks | `features/composer/editor/*.test.ts(x)` | Serialize, `ComposerContext`, API |
| Recipients, attachments, composer | `features/composer/**/*.test.tsx` | Pills, keys, chips, send flow |
| E2E | `apps/desktop/e2e/composer.spec.ts`, `e2e/perf/composer-open.spec.ts`, `e2e-desktop/send-message.spec.ts` | Flow, B16, real send |

Command: `just test` (plus `just e2e` and `just e2e-desktop`)

**Manual checks**

1. Press Ctrl+N → a composer tab opens with the cursor in To.
2. Type part of an address you sent to before → it is suggested; Enter makes a pill; type `not-an-address,` → a red pill appears.
3. Switch From to another identity with a Reply-To → the Reply-To changes; if you edited Cc first, your Cc stays.
4. Write a body with bold text, drag a PDF and an image onto it → one attachment chip and one inline image.
5. Send to your second address → "Sent"; the recipient gets HTML and a plain-text alternative, the PDF and the inline image.
6. Send a message with only plain paragraphs → the recipient gets `text/plain; format=flowed` only.
7. Turn the network off after sending → the message is already in Sent; when the network returns, another client sees it in Sent too.
8. Click Pop out → a window opens with the same content; send from there.
9. Send with an empty subject → you are asked first.

## Done criteria

- [ ] The visible result works as described, checked by hand.
- [ ] Every step above is ticked.
- [ ] `just ci` passes (lint, sizes, tests, bindings fresh).
- [ ] B16: composer open ≤ 150 ms (p95), recorded in `bench/baseline.json`.
- [ ] Messages built by `mrv-mime` parse back to the same fields with the Phase 4.3 parser for every snapshot case.
- [ ] Decisions 0035, 0036 and 0037 are recorded.
- [ ] The learning site `learn/phase-13/` builds with `just learn-phase 13`, all 10 walkthrough pages exist, and all includes resolve.
- [ ] The hub lists this phase.

## Post-phase checklist

- [ ] Remove dead code, debug logging and stray `TODO`s (each remaining TODO names a future step, such as `TODO(phase-14.4.3)`).
- [ ] Record any decisions in `plan/decisions/` and any plan changes in `plan/PLAN-CHANGES.md` (the new `mrv-compose` crate and `collected_addresses` table).
- [ ] Update `design/references/catalog.md` (accepted differences, missing references).
- [ ] Design provenance audit: every UI `.tsx` added in this phase starts with a `// design-ref:` line naming real surfaces and library entries, `check_work.py` passes, and no screen was invented where the library had a reference.
- [ ] Take demo screenshots (composer tab, pills, attachments, composer window) into `learn/phase-13/src/images/` and fill `00-overview.md`.
- [ ] Build the learning site (`just learn`), add the phase row to `learn/hub/src/phases.md`, and merge the glossary.
- [ ] Mark the phase done in `plan/README.md`.
- [ ] Commit: `docs(plan): complete phase 13`.
- [ ] Demo the visible result to the user. List what was built, anything skipped and why, and any open questions.
