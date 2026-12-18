# Phase 5: Message reader

> Part B: Local mail engine · Previous: [Phase 4](phase-04-local-store-import.md) · Next: [Phase 6](phase-06-accounts-autoconfig.md)

## Goal and visible result

**Goal:** Read any imported message safely:

- the full MIME part tree with Thunderbird's attachment rules, charset fallbacks and format=flowed;
- HTML sanitized in Rust and shown in a sandboxed frame served by `mrv://`;
- remote content blocked by default;
- attachments that open and save;
- a conversation view;
- the reader in its own tab or window, with a side-panel slot for later AI features.

**Visible result:** Run `just dev` on the Phase 4 import.

1. Select a message. The reader shows the header pane, the body at its full height (no inner scrollbar) and its attachments.
2. HTML newsletters show a "Remote content blocked (12 items)" banner. "Show once" loads the images; "Always for news@example.com" remembers the choice.
3. Inline `cid:` images show without asking. Click an attachment chip to open it in the system app, or choose "Save as…".
4. A threaded message opens as a conversation of cards. Unread and latest cards are expanded.
5. Ctrl+O opens the message in its own window. The "Details" side panel opens on the right.
6. `bench/baseline.json` gains B6.

## Pre-phase checklist

- [x] Phase 4 is marked done in `plan/README.md`.
- [x] **User decision (decision 0010, made in 5.2.1):** the message frame is an opaque-origin sandbox (`allow-scripts` without `allow-same-origin`). Message scripts are stripped and blocked by CSP. Only one script, our CSP-hashed height reporter, may run, and it can only `postMessage` the height. This changes the line "with no scripts" in [02-architecture.md](../foundations/02-architecture.md#security-boundaries). The alternative (same-origin `srcdoc`, no scripts) is described in the decision. Get the user's OK before 5.3. **Approved 2026-12-14;** the record is written.
- [x] Copy `TB/mailnews/test/data/` files `01-plaintext.eml` … `30-plaintext+(HTML+embedded-image)+attachment.eml` into `crates/mrv-testkit/fixtures/tb-data/` with a `README.md` noting MPL-2.0 and the source path.
- [x] Read every file in "Thunderbird reference files" below.
- [x] Open every design surface listed in "Notion Mail design reference" in `design/references/catalog.md`.
- [x] **Design-first:** run `python3 .claude/skills/mrvmail/scripts/design.py refs 5` and open every Figma frame (Figma tools; `design.py figma <label>` gives fileKey/nodeId) and screenshot it lists. Build from those references, never from memory (rules §6).

## Thunderbird reference files

| Path | What to study | Copy / Simplify / Skip |
|---|---|---|
| `TB/mailnews/mime/jsmime/jsmime.mjs` | The "Part numbering" comment above `JsMIMEmimeparser`; `_whenMultipart` (`1`, `1.2`); `$` for the body of `message/rfc822` (`1$`, `1$.1`) | **Copy** the numbering exactly |
| `TB/mailnews/mime/src/mimemoz2.cpp` | `BuildAttachmentList`: no type, non-body type, or not the first child (outside `multipart/alternative`) means attachment; a filename always means attachment; leaf, inline message and AppleDouble cases | **Copy** |
| `TB/mailnews/mime/src/mimemalt.cpp` | The last displayable alternative wins; `prefer_plaintext` priorities | **Copy** |
| `TB/mailnews/mime/src/mimemrel.cpp` | Root part from the `start` parameter (angle brackets stripped, RFC 2387), `cid:` mapping | **Copy** the root rule and cid map; **Skip** `Content-Location` base URLs |
| `TB/mailnews/mime/src/mimetext.cpp` | `MimeInlineText_initializeCharset`: declared charset, `text/calendar` → UTF-8, otherwise detect; HTML `<meta>` charset overrides a detected one | **Copy** the order |
| `TB/mailnews/mime/src/comi18n.cpp` | `MIME_detect_charset` uses Gecko's `EncodingDetector` (chardetng) | **Copy** with the `chardetng` crate |
| `TB/mailnews/mime/src/mimetpfl.cpp` | `MimeInlineTextPlainFlowed_parse_line`: quote depth, space stuffing, `delsp=yes`, `-- ` signature, quote-depth-wins | **Copy** |
| `TB/mailnews/base/src/nsMsgContentPolicy.cpp` | `ShouldLoad`, `ShouldAcceptRemoteContentForMsgHdr` (per-message override, feed, trusted domain, sender), `GetRemoteContentPermissionForSender` (address, then `@domain` up to the public suffix), `IsExposedProtocol`, `ShouldBlockUnexposedProtocol` | **Copy** the policy |
| `TB/mail/modules/RemoteContentUtils.sys.mjs` | `normalizeSenderAddress`, `normalizeSenderDomain` (ACE, lowercase, label rules, no public suffix) | **Copy** |
| `TB/mail/base/content/msgHdrView.js` | `gExpandedHeaderList` (shown and hidden fields), hiding Sender when it is in From, hiding Reply-To equal to From or To | **Copy** the field set |
| `TB/mail/base/content/aboutMessage.js`, `TB/mailnews/base/src/nsMailChannel.cpp` | `displayMessage` flow | **Simplify**: one `mrv://` request per body |
| `TB/mail/modules/AttachmentInfo.sys.mjs` | `#uniqueFilenames`, `setupTempFile` (0700 dir, 0600 file), `open` (refuse empty), `save`, `saveAttachments` | **Copy** |
| `TB/mail/base/content/widgets/attachment-list.mjs` | Item layout, sizes | **Copy** the behavior; the look comes from `attachment-chip` |
| `TB/mail/modules/MailUtils.sys.mjs` | `openMessageInNewTab`, `openMessageInNewWindow` | **Copy** |
| `TB/mail/base/content/widgets/treeview/thread-card.mjs` | What a compact message card shows | **Simplify** |

**Thunderbird tests to port:**

- `TB/mailnews/mime/jsmime/test/unit/test_mime_tree.js` (part numbers).
- `TB/mailnews/mime/test/unit/` `test_hidden_attachments.js`, `test_text_attachment.js`, `test_message_attachment.js`, `test_multipart_related_start.js`, `test_rfc822_body.js`, `test_badContentType.js`, `test_attachment_size.js`, `test_jsmime_charset.js`, `test_trailingBlankLines.js`, `test_mime_recursion.js`.
- `TB/mail/test/browser/attachment/browser_unreferencedRelatedPart.js`, `browser_attachmentInAltPart.js`.
- `TB/mail/test/browser/message-reader/browser_detectCharset.js`, `browser_untypedTextCteCharset.js`.
- `TB/mail/test/browser/content-policy/browser_generalContentPolicy.js` (Image, Video, Iframe-Image, Image-Data, Iframe-srcdoc-Image) and `browser_senderDomain.js`.

## Notion Mail design reference

| Surface | Used in steps | Notes |
|---|---|---|
| `message-header` | 5.4.2, 5.4.3 | Collapsed recipients, details popover, light and dark |
| `remote-content-banner` | 5.5.5 | Default, menu open, after "Show once" |
| `attachment-chip` | 5.6.4 | File icon, image thumbnail, hover, menu |
| `thread-view` | 5.7.2 | Subject header, collapsed group of older messages |
| `message-card` | 5.7.3 | Collapsed, expanded, unread |
| `reader-split` | 5.8.3 | Reader with the side panel open |
| `dropdown-menu`, `tooltip`, `toast` | 5.5.5, 5.6.4 | Banner menu, attachment menu, "Saved to …" |
| `loading-state`, `error-state` | 5.3.6 | Body loading, body failed to parse |

**Library entries** (from `design/references/usage-map.md`; `design.py refs 5` lists the exact Figma entries):
every icon comes from **U1** icons (Notion Icons); this phase also builds from **U2** illustrations (Notion Club, Office Club); **U3** delivery and payment illustrations (Ecommerce Club); **U5** document layout (Page 1, Page 2, Wikis); **U6** right side panel (Page 2); **U9** option cards and security settings (Pricing, Enterprise); **U10** forms (Contact Sales).
Each UI file records the entries it used in its `// design-ref:` line.

## Data model changes

`crates/mrv-store/migrations/0502_remote_content.sql` (new table; report it for 06-data-model):

```sql
-- Senders and domains allowed (or denied) to load remote content.
-- Mirrors Thunderbird's "image" permissions on chrome://messenger/content/email=<pattern>.
CREATE TABLE remote_content_senders (
  pattern TEXT PRIMARY KEY,        -- 'user@example.com' or '@example.com' (domain lowercase ACE)
  action INTEGER NOT NULL,         -- 1 allow, 2 deny (nsIPermissionManager values)
  created_at INTEGER NOT NULL);
```

No other new tables:

- The per-message override uses `message_properties`, with name `remote_content_policy` and value 1 (block) or 2 (allow). These are Thunderbird's `kBlockRemoteContent` and `kAllowRemoteContent`.
- `attachments`, `messages.snippet` and `messages.has_attachments` are now filled.
- New settings (scope `app`): `reading.prefer_plaintext` (false), `reading.conversation_view` (true), `reading.show_all_headers` (false), `privacy.remote_content.trusted_domains` (empty list, `mail.trusteddomains`), `ui.reader.panel`.

## Sub-phases and steps

### 5.1 Body parsing and part tree

**Outcome:** `mrv-mime` builds the part tree, picks the body, classifies
attachments and decodes text the way Thunderbird does.

- [x] **5.1.1 Number the parts.**
  - `crates/mrv-mime/src/parts/part_id.rs`: `PartId(String)` with `child(n)`, `rfc822_body()` (appends `$`) and `parse`.
  - `parts/tree.rs`: `build_part_tree(&mail_parser::Message) -> PartNode { id, content_type, charset, disposition, filename, content_id, decoded_size, children }`. Depth is capped at 64 (`MAX_PART_DEPTH`, Thunderbird's limit). `message/news` bodies are numbered `$` like `message/rfc822`.

  **Check:** `crates/mrv-mime/tests/mime_tree.rs` ports the part-number expectations of `test_mime_tree.js`, and `test_mime_recursion.js`.
- [x] **5.1.2 Choose the body.** `parts/body_select.rs`:
  `select_body(&PartNode, prefer_plaintext) -> BodyChoice { Html(PartId) | Plain(PartId) | None }`.
  - `multipart/alternative`: the last displayable part with the highest priority (`mimemalt.cpp`).
  - `multipart/related`: the root from `start`, or the first child.
  - `multipart/mixed`: the first body-type child.

  **Check:** table test over the 30 `tb-data` fixtures, plus `test_multipart_related_start.js`.
- [x] **5.1.3 Classify attachments.** `parts/attachments.rs`:
  `attachment_list(&PartNode, &CidRefs) -> Vec<AttachmentInfo>` ports
  `BuildAttachmentList`. Parts of `multipart/related` that the HTML references by
  `cid:` are `is_inline` and hidden from the list. Unreferenced ones are listed
  (`browser_unreferencedRelatedPart.js`). A missing filename becomes
  `part-<id>.<ext>`, with the extension guessed by `mime_guess`. **Check:** ports
  of `test_hidden_attachments.js`, `test_text_attachment.js`,
  `test_message_attachment.js`, `test_attachment_size.js`,
  `test_badContentType.js` and `browser_attachmentInAltPart.js`.
- [x] **5.1.4 Decode text with charset fallbacks.** `src/text/charset.rs`:
  `decode_text_part(bytes, declared, content_type) -> String`:
  - the declared charset, looked up as a WHATWG label with `encoding_rs`;
  - `text/calendar` with no charset is UTF-8;
  - otherwise `chardetng`'s guess;
  - an HTML `<meta charset>` overrides a guessed charset, but never a declared one.

  **Check:** ports of `test_jsmime_charset.js`, `browser_detectCharset.js` and `browser_untypedTextCteCharset.js`.
- [x] **5.1.5 Handle format=flowed and plain text.**
  - `text/flowed.rs`: `unflow(text, delsp) -> Vec<FlowedParagraph { quote_depth, text, is_signature }>` ports `MimeInlineTextPlainFlowed_parse_line`. That covers space-stuffing, soft breaks, `delsp=yes`, `-- ` (never flowed) and quote-depth-wins.
  - `text/plain_to_html.rs`: escape, then linkify http, https and mailto with the `linkify` crate. Quotes become `<blockquote type="cite">` and the signature `<div class="mrv-sig">`. Trailing blank lines are trimmed.

  **Check:** unit tests and a port of `test_trailingBlankLines.js`.
- [x] **5.1.6 Fill snippets and attachments at ingest.**
  - `crates/mrv-mailbox/src/ingest/body_summary.rs`: `body_summary(raw) -> BodySummary { snippet, attachments, has_attachments }`. The snippet is the first 200 characters of the body text, with quotes and signature removed and whitespace collapsed.
  - Ingest writes `snippet`, `has_attachments` and `attachments` rows.
  - Job `body_summary_backfill` (mrv-jobs) fills messages imported before this step. It is enqueued once at startup while any `snippet IS NULL`.
  - Rerun B7 and update `bench/baseline.json`.

  **Check:** `crates/mrv-mailbox/tests/body_summary.rs`; B7 still ≤ 5 min.
- [x] **5.1.7 Expose message details.** `crates/mrv-mailbox/src/reader/message_detail.rs`:
  `MailboxService::message_detail(id) -> MessageDetail { header: HeaderView,
  attachments, body: BodyInfo, part_outline }`. Add the `get_message` command
  and `mrv show <id> [--tree]`. **Check:** `mrv show 1 --tree` prints numbered
  parts.
- [x] **5.1.8 Commit.** `feat(mime): part tree, body choice, attachments and charsets`. Closed by the step commits 5.1.1–5.1.7.

### 5.2 HTML sanitizer

**Outcome:** HTML bodies come out of Rust safe, with `cid:` references
rewritten and every remote resource counted.

- [x] **5.2.1 Write decision 0010.** `plan/decisions/0010-html-sanitizer-and-rendering.md`:
  - **Sanitizer:** `ammonia`, compared with a custom `html5ever` walker and with DOMPurify in the webview.
  - **Rendering:** an opaque-origin sandboxed iframe from `mrv://` with a per-response CSP and one hashed height reporter. The alternative is same-origin `srcdoc` with no scripts, which inherits the app CSP and puts message content in the app's origin.

  The user approved the rendering on 2026-12-14 and the record exists; this step adds the sanitizer comparison to it, then logs the 02-architecture change in `PLAN-CHANGES.md`. **Check:** the record exists with status Accepted.
- [x] **5.2.2 Set the tag and attribute policy.** `crates/mrv-mime/src/sanitize/policy.rs`:
  `email_policy() -> ammonia::Builder`.
  - Tags: email-safe tags including `table`, `font`, `center` and `style`. Keep the content of `<style>` (`rm_clean_content_tags(["style"])`).
  - Attributes: `style`, `class`, `dir`, `lang`, `align`, `valign`, `width`, `height`, `bgcolor`, `color`, `border`, `cellpadding`, `cellspacing`, `face`, `size`.
  - URL schemes: http, https, mailto and cid; `data:` only for images.
  - Links get `rel="noopener noreferrer"` and `target="_blank"`.
  - Never allowed: `script`, `iframe`, `object`, `embed`, `form`, `base`, `meta`.

  **Check:** snapshot tests.
- [x] **5.2.3 Filter CSS.** `sanitize/css_filter.rs`: `filter_css(&str, &mut RemoteResources) -> String`
  drops `@import`, `expression(`, `behavior`, `-moz-binding` and
  `position: fixed|sticky` (overlay spoofing). It records every `url(…)`.
  **Check:** unit tests.
- [x] **5.2.4 Rewrite URLs.** `sanitize/url_rewrite.rs`, an ammonia attribute filter:
  - `cid:x` becomes the `mrv` part URL from `CidMap`. An unknown cid becomes empty.
  - http(s) in `src`, `srcset`, `background`, `poster` and CSS is kept, counted in `RemoteResources { count, hosts }`, and blocked later by CSP.
  - `href` keeps http, https and mailto only. Other schemes are removed, the same set `ShouldBlockUnexposedProtocol` allows.

  **Check:** unit tests.
- [x] **5.2.5 Assemble and test hostile input.** `sanitize/mod.rs`:
  `sanitize_html(html, &SanitizeContext) -> SanitizedHtml { html, remote }`.
  `crates/mrv-mime/tests/sanitize_hostile.rs` covers:
  - `onerror`, `javascript:` and SVG `<script>`;
  - meta refresh, `<base>`, forms and `iframe srcdoc`;
  - the element types of `browser_generalContentPolicy.js`.

  Seed `crates/mrv-mime/fuzz/corpus/sanitize/` for Phase 27.3. **Check:** `cargo nextest run -p mrv-mime sanitize`.
- [x] **5.2.6 Commit.** `feat(mime): html sanitizer with cid rewriting and remote accounting`. Closed by the step commits 5.2.1–5.2.5.

### 5.3 Message protocol handler (`mrv://`) and sandboxed frame

**Outcome:** Bodies load through `mrv://` with a strict CSP, in a sandboxed
frame that sizes itself to its content.

- [x] **5.3.1 Route `mrv://` requests.**
  - `crates/mrv-core/src/content/route.rs`: `ContentRoute::parse(&Uri)` for `message/<id>/body`, `message/<id>/part/<partId>` and `attachment/<id>`. Anything else is `NotFound`.
  - Tauri on Linux serves a custom scheme as `mrv://localhost/<path>`. `shared/core-client/content-url.ts` builds that form; the plan writes `mrv://message/…` for short.
  - `src-tauri/src/protocol.rs` registers the scheme with `register_asynchronous_uri_scheme_protocol`. It calls `core.content().serve(route)` and only maps the result to an HTTP response.

  **Check:** route unit tests.
- [x] **5.3.2 Build the body document.** `content/body_document.rs`:
  `body_document(&SanitizedHtml, &ReaderStyle) -> String`. It writes the
  doctype, `<meta charset>`, the reader stylesheet for the theme (colors and
  fonts copied from the design tokens into `reader_style.rs`, keyed by
  `?theme=`), the height reporter, and the body. Plain text uses the 5.1.5
  output. **Check:** insta snapshot.
- [x] **5.3.3 Build the CSP and headers.** `content/csp.rs`: `csp_for(&RemoteDecision, reporter_hash)`:
  - Always: `default-src 'none'; script-src 'sha256-…'; style-src 'unsafe-inline'; img-src mrv: data:`, plus `font-src`, `media-src`, `frame-src 'none'`, `form-action 'none'`, `base-uri 'none'`, `connect-src 'none'`.
  - When remote content is allowed, add `https: http:` to `img-src`, `font-src`, `media-src` and `style-src`. Trusted domains add only those hosts.
  - Response headers: `nosniff`, `Referrer-Policy: no-referrer`, `Cache-Control: no-store`.

  **Check:** unit tests per decision.
- [x] **5.3.4 Add the height reporter.** `crates/mrv-core/src/content/frame_height_reporter.js`
  (under 20 lines, embedded with `include_str!`; its SHA-256 is computed once at
  startup). It posts `{ type: "mrv:frame-height", height }` on load, from a
  `ResizeObserver` on `<html>`, and on image `load`. **Check:** a test checks
  the CSP hash matches the file.
- [x] **5.3.5 Build the frame.** `features/reader/message-frame/message-frame.tsx`
  renders `<iframe sandbox="allow-scripts allow-popups allow-popups-to-escape-sandbox"
  referrerPolicy="no-referrer">`, with no `allow-same-origin`. `use-frame-height.ts`
  accepts a message only when `event.source === iframe.contentWindow` and the
  height is a number between 0 and 200,000. `performance.mark("mrv:message-rendered")`
  fires on the first height after load. The transport gets
  `messageBodyUrl(id, opts)`: `mrv` in Tauri, Vite-served fixture HTML in
  MockTransport. Add `frame-src mrv:` to the app CSP. **Check:** component test
  posting fake heights from another source is ignored.
- [x] **5.3.6 Show the body in the reader.** Replace the skeleton, which
  resolves `TODO(phase-5.3.6)`. Show `loading-state` until the first height and
  `error-state` if the route fails. **Check:** `just dev` shows real bodies.
  **Design refs:** `loading-state`, `error-state`.
- [x] **5.3.7 Handle links and navigation.** `src-tauri/src/navigation.rs`: the
  main webview may navigate only within the app origin. Popups and navigations
  from frames to http, https or mailto open in the system handler through
  `tauri-plugin-opener`. Everything else is refused. Phishing checks come in
  27.4. **Check:** e2e-desktop test clicks a link and asserts no in-app
  navigation.
- [x] **5.3.8 Prove the isolation.** `apps/desktop/e2e-desktop/reader-security.spec.ts`:
  - an `onerror` payload doesn't run;
  - the frame has no `__TAURI_INTERNALS__`;
  - `javascript:` links are inert;
  - the parent DOM can't be reached from the frame.

  **Check:** `just e2e-desktop`.
- [x] **5.3.9 Commit.** `feat(reader): mrv protocol and sandboxed message frame`. Closed by the step commits 5.3.1–5.3.8.

### 5.4 Header pane

**Outcome:** The header pane shows Thunderbird's field set in the Notion layout.

- [x] **5.4.1 Build the header view in the core.** `crates/mrv-mailbox/src/reader/header_view.rs`:
  `HeaderView` holds the fields of `gExpandedHeaderList`:
  - subject, from, reply-to, to, cc, bcc, newsgroups, references, followup-to, content-base, tags and list-id;
  - hidden unless `reading.show_all_headers`: in-reply-to, message-id, user-agent, organization.

  Sender is dropped when its mailbox is in From. Reply-To is dropped when it equals From or To. Addresses become `EmailAddress { name, address }`. **Check:** unit tests.
- [x] **5.4.2 Build `features/reader/message-header/`.** It shows `sender-avatar`,
  the name and address, the date (absolute in a tooltip), and recipients
  summarized as "to me, Ana +3". Promote `relative-time.logic.ts` from
  `message-list/row/` to `src/shared/format/` in the same commit (promotion
  rule). **Check:** component tests. **Design refs:** `message-header`, `tooltip`.
- [x] **5.4.3 Add the details popover.** It lists every field, and has a
  "Show all headers" switch bound to `reading.show_all_headers` and a "Copy
  address" action. **Check:** component test. **Design refs:** `message-header`.
- [x] **5.4.4 Commit.** `feat(reader): header pane`. Closed by the step commits 5.4.1–5.4.3 and the visual baselines.

### 5.5 Remote content policy

**Outcome:** Remote content is blocked by default, with a banner to allow it
once, or always for a sender or domain.

- [x] **5.5.1 Add the table and repository.** Migration `0502_remote_content.sql`.
  `crates/mrv-store/src/repos/remote_content/`: `set_permission(pattern, action)`,
  `permission(pattern)`, `remove_permission`, `list_permissions`. Write
  `plan/decisions/0019-remote-content-permissions.md` (a table versus a JSON list
  in `settings`). **Check:** repository tests.
- [x] **5.5.2 Normalize senders.** `crates/mrv-mailbox/src/remote_content/normalize.rs`
  ports `normalizeSenderAddress` and `normalizeSenderDomain`:
  - the domain becomes lowercase ACE (`idna`);
  - labels must match the regex, and the whole domain is at most 253 bytes;
  - a public suffix (`psl` crate) is refused.

  **Check:** the domain cases of `browser_senderDomain.js`.
- [x] **5.5.3 Decide per message.** `remote_content/policy.rs`:
  `decide(&MessageMeta) -> RemoteDecision` in `ShouldAcceptRemoteContentForMsgHdr`'s order:
  1. `remote_content_policy` = 2 on the message.
  2. The session's allow-once set.
  3. Feed folders (Phase 33; noted, not built).
  4. Trusted domains, which go into the CSP host list.
  5. The sender: the exact address, then `@domain` and each parent domain down to the public suffix (`GetRemoteContentPermissionForSender`).

  A first "blocked" decision writes `remote_content_policy` = 1, as Thunderbird does. **Check:** table tests per branch.
- [x] **5.5.4 Add the commands.** `allow_remote_content(message_id, scope: Once
  | Sender | Domain)` and `list_remote_permissions` / `remove_remote_permission`.
  They emit `CoreEvent::RemoteContentChanged { message_ids }`. The frame reloads
  with a new `?v=` value. **Check:** `crates/mrv-core/tests/remote_content.rs`.
- [x] **5.5.5 Build the banner.** `features/reader/remote-content-banner/`:
  "Remote content blocked (N items)", with "Show once" and a menu: "Always for
  `sender`", "Always for `@domain`", and the list of hosts. The Privacy settings
  page lists the allowed senders, each with Remove. **Check:** component tests.
  **Design refs:** `remote-content-banner`, `dropdown-menu`, `settings-row`.
- [x] **5.5.6 Prove nothing leaks.** `crates/mrv-testkit/src/http_probe.rs` is a
  local HTTP server that records requests. `e2e-desktop/remote-content.spec.ts`
  opens a message pointing at it and asserts zero requests, then one request
  after "Show once". **Check:** `just e2e-desktop`.
- [x] **5.5.7 Commit.** `feat(reader): remote content policy and banner`.

### 5.6 Attachments

**Outcome:** Attachments open in the system app or save to disk, using
Thunderbird's naming and temp-file rules.

- [x] **5.6.1 Decode and cache.** `crates/mrv-mailbox/src/attachments/`:
  - `decode.rs`: `decode_attachment(blob, part_id) -> Vec<u8>`;
  - `file_name.rs`: removes path separators and control characters, and limits names to 255 bytes;
  - `unique_names.rs`: ports `#uniqueFilenames` (`name(1).ext`, case-insensitive);
  - `cache.rs`: `attachments-cache/<message_id>/<name>` with a 0700 directory and 0600 files (`setupTempFile`). At startup it prunes entries older than 7 days.

  **Check:** unit tests.
- [x] **5.6.2 Open and save.** Commands:
  - `open_attachment(id)`: refuses empty attachments (`open` in `AttachmentInfo`), writes the cache file, and opens it with `tauri-plugin-opener`. Files ending in `.desktop`, `.sh`, `.AppImage` or `.exe` ask first; this check is ours, not Thunderbird's.
  - `save_attachment(id, path)` and `save_all_attachments(message_id, dir)`. The UI picks the target with `dialog:allow-save` / `dialog:allow-open`.

  **Check:** `crates/mrv-core/tests/attachments.rs`.
- [x] **5.6.3 Serve attachment bytes.** `mrv://attachment/<id>` sends the stored
  MIME type and `Content-Disposition: attachment`. Chips use it for image
  thumbnails. **Check:** route test.
- [x] **5.6.4 Build `features/reader/attachment-list/`.** The header shows the
  count and total size. Each `attachment-chip` has an icon by MIME type (or a
  thumbnail), the name and size. Click opens; the menu has Open, Save as… and
  Save all. A toast confirms "Saved to …". **Check:** component tests. **Design
  refs:** `attachment-chip`, `dropdown-menu`, `toast`.
- [x] **5.6.5 Commit.** `feat(reader): open and save attachments`.

### 5.7 Conversation view

**Outcome:** A thread reads as a stack of message cards.

- [x] **5.7.1 Add the thread query.** `crates/mrv-mailbox/src/reader/thread_detail.rs`:
  `thread_detail(thread_id) -> ThreadDetail { subject, messages }`. It uses
  `ViewSpec::Thread` from 4.6 (`ConversationFilter`), across all folders, oldest
  first. Command `get_thread`. **Check:** integration test on the threads fixture.
- [x] **5.7.2 Build `features/reader/thread-view/`.** It shows the subject header
  and the cards. `thread-view.logic.ts`: `initialExpanded(messages, focusId)`
  expands unread messages, the last one and the focused one. More than three
  collapsed read cards in a row fold into "N older messages". **Check:** logic
  tests. **Design refs:** `thread-view`.
- [x] **5.7.3 Build `features/reader/message-card/`.** Collapsed: avatar, sender,
  snippet, date. Expanded: header pane, remote banner, frame, attachments. The
  frame mounts only when the card is expanded. Enter toggles the focused card.
  **Check:** component tests. **Design refs:** `message-card`.
- [x] **5.7.4 Pick single message or conversation.** With
  `reading.conversation_view` on (default), the reader shows the selected
  message's thread, focused on that message. With it off, it shows one card.
  **Check:** component test for both.
- [x] **5.7.5 Commit.** `feat(reader): conversation view`.

### 5.8 Reader in its own tab and window

**Outcome:** The reader runs in a message tab or its own window, has a named
side-panel slot, and B6 is measured.

- [x] **5.8.1 Finish the message tab.** The `message` tab renders the reader
  with the tab title set to the subject. Ctrl+Shift+O (`key_openConversation`)
  opens the conversation in a tab. **Check:** `apps/desktop/e2e/reader.spec.ts`.
- [x] **5.8.2 Open the reader in a window.**
  `src-tauri/src/features/windows/commands.rs`: `open_reader_window(message_id)`
  creates a `WebviewWindowBuilder` labelled `reader-<id>` with
  `index.html?window=reader&message=<id>`. `app/window-route.ts` renders
  `ReaderWindow` (no tab bar). `capabilities/reader-window.json` grants only
  the reader's commands. Ctrl+O (`key_openMessage`) opens it, following
  `openMessageInNewWindow`. **Check:** e2e-desktop test opens and closes a window.
- [x] **5.8.3 Add the side-panel slot.** `features/reader/side-panel/`:
  `registerReaderPanel({ id, title, icon, render })` is exported from the reader's
  `index.ts`. The open panel and its width persist in `ui.reader.panel`. Phase 5
  registers "Details": folder, size, Message-ID and the part outline. The
  summary (36) and chat (39) panels plug in here (09-ai-readiness). **Check:**
  component test registers a fake panel. **Design refs:** `reader-split`.
- [x] **5.8.4 Measure B6.** `e2e-desktop/perf/open-message.perf.ts` selects 50
  cached messages (HTML and plain) and measures selection to
  `mrv:message-rendered`. Record the median and p95 in `bench/baseline.json`.
  If the median is over 80 ms, add an LRU of 32 sanitized bodies keyed by
  `(message_id, decision, theme)` in `content/body_cache.rs`, and measure again.
  **Check:** median ≤ 80 ms.
- [x] **5.8.5 Commit.** `feat(reader): message tab, reader window and side panel slot`.

### 5.9 Quoted history folding

**Outcome:** Each message shows what its sender wrote; the quoted history
under it folds into one stub per earlier message, which opens one layer at
a time, so a 31-reply chain reads as 31 short messages instead of 31 copies
of the whole conversation.

- [x] **5.9.1 Find the quoted history.** `crates/mrv-core/src/content/frame_quotes.js`, run in the frame (it joins the hashed frame script). Quotes are `blockquote` with `type="cite"` or `gmail_quote` (Thunderbird, Apple Mail, Gmail, our plain-text `>`), with the "On … wrote:" line before them (`moz-cite-prefix`, `gmail_attr`, or text); and Outlook's reply header ("From:" … "Sent:"/"Date:" … "Subject:", after an `hr`, a top border or "-----Original Message-----"), which is wrapped with everything after it into a quote, nested headers into nested quotes. Two rules: a forward ("Forwarded message", `FW:`/`Fwd:`) stays open, and a quote with new text after it at its level (an inline reply) is not folded. **Check:** `apps/desktop/src/test/frame-quotes.test.ts` with Gmail, Thunderbird, Apple, Outlook (nested), plain-text, inline-reply and forward samples.
- [x] **5.9.2 Quote stubs.** A folded quote shows as a stub: the sender's initials, name and date (from the "wrote:" line or the From/Sent block), the first words of what they wrote, and a pill counting the earlier messages stacked inside ("+5 earlier"). Clicking opens that layer only; the quote inside it is its own stub. Colors come from the reader palette (`reader_style.rs`). **Check:** the same tests, plus a look at a long Outlook chain in light and dark. **Design refs:** `thread-view`.
- [x] **5.9.3 Commit.** `feat(reader): fold quoted history into stubs`.

## Learning site pages

Site: `learn/phase-05/`. Walkthrough topics:

1. `04-walkthrough/01-part-numbers.md`: `PartId` and `build_part_tree`, next to jsmime's numbering comment.
2. `04-walkthrough/02-choosing-the-body.md`: `select_body` and the alternative and related rules.
3. `04-walkthrough/03-attachment-or-inline.md`: `attachment_list` next to `BuildAttachmentList`.
4. `04-walkthrough/04-charsets.md`: `decode_text_part` and the detection order.
5. `04-walkthrough/05-format-flowed.md`: `unflow` and `plain_to_html`.
6. `04-walkthrough/06-sanitizing-html.md`: `email_policy`, `filter_css`, `url_rewrite`, with a before/after example.
7. `04-walkthrough/07-the-mrv-protocol.md`: `ContentRoute`, `protocol.rs`, `body_document`, `csp_for`.
8. `04-walkthrough/08-sandboxed-frame.md`: the sandbox flags, the hashed reporter and `use-frame-height`.
9. `04-walkthrough/09-remote-content.md`: `decide` next to `ShouldAcceptRemoteContentForMsgHdr`, and the leak test.
10. `04-walkthrough/10-attachments.md`: cache, unique names, open and save.
11. `04-walkthrough/11-conversation-view.md`: `thread_detail`, `initialExpanded` and the cards.
12. `04-walkthrough/12-reader-windows-and-panels.md`: the reader window, capabilities and `registerReaderPanel`.

## How to test

**Automated**

| Test | Location | Covers |
|---|---|---|
| Part tree | `crates/mrv-mime/tests/mime_tree.rs` | Ported jsmime numbering, recursion cap |
| Body and attachments | `crates/mrv-mime/tests/attachments.rs` | Ported libmime attachment tests on `tb-data` |
| Charsets and flowed | `crates/mrv-mime/src/text/**` tests | Ported charset tests, format=flowed |
| Sanitizer | `crates/mrv-mime/tests/sanitize_hostile.rs` | Hostile HTML, cid rewrite, remote counting |
| Content routes and CSP | `crates/mrv-core/src/content/**` tests | Routes, CSP per decision, reporter hash |
| Remote policy | `crates/mrv-mailbox/src/remote_content/**`, `crates/mrv-core/tests/remote_content.rs` | Decision order, sender domains |
| Attachments | `crates/mrv-core/tests/attachments.rs` | Cache permissions, unique names, empty refusal |
| Reader UI | `src/features/reader/**/*.test.tsx` | Header, banner, chips, cards, frame height |
| Isolation | `apps/desktop/e2e-desktop/reader-security.spec.ts`, `remote-content.spec.ts` | No scripts, no IPC, no remote requests |
| Reader flows | `apps/desktop/e2e/reader.spec.ts` | Tab, conversation, panels (browser mode) |
| B6 | `apps/desktop/e2e-desktop/perf/open-message.perf.ts` | Open-to-rendered time |

Command: `just test && just e2e && just e2e-desktop`

**Manual checks**

1. Select a plain-text message with quotes → quoted levels show as nested bars; the signature is muted.
2. Select an HTML newsletter → the banner says remote content is blocked and no image loads; the frame has no inner scrollbar.
3. Click "Show once" → images load; open another message from that sender → blocked again.
4. Choose "Always for news@example.com" → reopen → images load with no banner. Remove it in Settings → Privacy → blocked again.
5. Open `05-HTML+embedded-image.eml` (imported from `tb-data`) → the embedded image shows with no banner and isn't listed as an attachment.
6. Click a PDF chip → it opens in the system viewer; "Save as…" writes the file where you chose.
7. Open a 6-message thread → older read messages fold into "3 older messages"; the unread one is expanded.
8. Press Ctrl+O → the message opens in its own window without a tab bar. Open "Details" in the side panel → the part outline is listed.
9. Click a link in a message → it opens in the system browser, and the app doesn't navigate.

## Done criteria

- [x] The visible result works as described, checked by hand.
- [x] Every step above is ticked.
- [x] `just ci` passes (lint, sizes, tests, bindings fresh).
- [x] B6 median ≤ 80 ms on the 500k corpus, recorded in `bench/baseline.json`; B7 is still ≤ 5 min after 5.1.6.
- [x] The isolation and no-leak tests (5.3.8, 5.5.6) pass.
- [x] Every listed Thunderbird test has a ported test.
- [x] Decisions 0010 and 0019 are recorded, and the 02-architecture change is logged.
- [x] The learning site `learn/phase-05/` builds with `just learn-phase 05`, all 12 walkthrough pages exist, and all includes resolve.
- [x] The hub lists Phase 5.

## Post-phase checklist

- [x] Remove dead code, debug logging and stray `TODO`s (each remaining TODO names a future step).
- [x] Record decisions in `plan/decisions/` and plan changes in `plan/PLAN-CHANGES.md` (0502 table, sandbox wording, `mrv://localhost` form).
- [x] Update `design/references/catalog.md` for `message-header`, `remote-content-banner`, `attachment-chip`, `thread-view`, `message-card`.
- [x] Design provenance audit: every UI `.tsx` added in this phase starts with a `// design-ref:` line naming real surfaces and library entries, `check_work.py` passes, and no screen was invented where the library had a reference.
- [x] Take screenshots (HTML message with banner, after allowing, conversation, attachments, reader window with panel) into `learn/phase-05/src/images/` and fill `00-overview.md`.
- [x] Build the learning site (`just learn`), add the Phase 5 row to `learn/hub/src/phases.md`, and merge the glossary.
- [x] Mark Phase 5 done in `plan/README.md`.
- [x] Commit: `docs(plan): complete phase 5`.
- [x] Demo to the user: plain, flowed and HTML messages, the banner and its choices, cid images, attachments, conversation view, the reader window and B6.
