# Phase 33: Newsgroups (NNTP) and RSS/Atom feeds

> Part K: Parity extras · Previous: [Phase 32](phase-32-packaging-release.md) · Next: [Phase 34](phase-34-plugins.md)

## Goal and visible result

**Goal:** Add two new account kinds that read like mail: Usenet newsgroups over
NNTP (`mrv-nntp`) and RSS/Atom feeds (`mrv-feeds`). Both plug into the sync
engine through the `MailBackend` trait, so the list, reader, search, filters and
tags work on them unchanged.

**Visible result:**

1. Add Account → **Newsgroups** → enter `news.example.org` (or the local test
   server from `just fake-nntp`). Click **Subscribe…**, search "rust", tick
   two groups. They appear in the sidebar with unread counts; open one and read
   articles as threads. Reply to the group with **Followup** and see your post
   arrive.
2. Add Account → **Feeds** → paste a blog's feed URL. A preview shows the
   title and latest items; click **Subscribe**. A folder with the site's icon
   appears; each item is a message with an **Open website** button. New posts
   arrive on their own every 100 minutes, or on **Update now**.
3. Search for a word from a feed article or a news post → it shows up next to
   your mail.

## Pre-phase checklist

- [ ] Phase 32 is marked done in `plan/README.md`.
- [ ] The `MailBackend` trait, the account supervisors and the headers-only ingest path (`PreparedMessage::from_headers`, `IngestBatch::commit`; 4.4.4a, 9.2.5) exist; read their files before 33.2.
- [ ] The Phase 14.4.3 outbox worker picks an `OutgoingTransport` with `transport_for(account_kind)`.
- [ ] **User decision (made in 33.1.1):** NNTP client approach, decision 0075.
- [ ] **User decision (made in 33.3.1):** feed parser library and storage model, decision 0076.
- [ ] **User action (optional):** a real news server account for a final smoke test (for example a free text-only Usenet provider). Credentials go in `.env.local`; agents never enter them.
- [ ] Read every file in "Thunderbird reference files" below.
- [ ] Open every design surface listed in "Notion Mail design reference" in `design/references/catalog.md`.
- [ ] **Design-first:** run `python3 .claude/skills/mrvmail/scripts/design.py refs 33` and open every Figma frame (Figma tools; `design.py figma <label>` gives fileKey/nodeId) and screenshot it lists. Build from those references, never from memory (rules §6).

## Thunderbird reference files

| Path | What to study | Copy / Simplify / Skip |
|---|---|---|
| `TB/mailnews/news/src/NntpClient.sys.mjs` | Status codes (211, 215, 220, 221, 231, 411, 423); `_onData` routing (480 → `_actionAuthUser` then retry `_currentAction`); `_actionModeReader` sent once; `_actionNewgroups` date format and `news.newgroups_for_num_days`; `_actionXOver` (range from `getArticlesRangeToFetch`), `_actionXOverResponse` (non-224 → fall back to `HEAD` per article), `_actionHeadResponse` (423 → skip); `_actionXHdr` for extra filter headers; `_actionArticle`; `post` and `_actionHandlePost` (340 → send, 240 → done); `_actionAuthResult` (281, 381, 481); `_readResponse` ignoring stale callbacks after a new request | **Copy** the command flow, fallbacks and auth retry. **Skip** the callback state machine; use async functions |
| `TB/mailnews/news/src/NntpIncomingServer.sys.mjs` | Prefs `maxArticles`, `notifyOn`, `markOldRead`, `pushAuth`; `maximumConnectionsNumber` (default 2); idle/busy connection lists; `writeNewsrcFile` every 5 min; subscribe API | **Copy** the settings and connection limit. **Simplify**: no newsrc file, state lives in `folder_properties` |
| `TB/mailnews/news/src/NntpNewsGroup.sys.mjs` | `getArticlesRangeToFetch` (known set, `getLastMissingRange`, `maxArticles`, `markOldRead`), `processXOverLine` (8 tab fields, skip short lines), `setSubject` (decode, strip `Re:`), `addKnownArticles`, `finishProcessingXOver` | **Copy**. **Simplify** the "download N articles?" modal into "latest N, then a Load older button" |
| `TB/mailnews/news/src/NntpService.sys.mjs` | `postMessage` with dot-stuffing; `cancelMessage` (control cancel article) | **Copy** posting; **Skip** cancel for now (rare, easy to add) |
| `TB/mailnews/base/src/MsgKeySet.sys.mjs` | `MsgKeySet`: newsrc range strings like `1-29627,29635`, `addRange`, `has`, `getLastMissingRange`, `toString` | **Copy** as `ArticleSet` |
| `TB/mailnews/base/src/LineReader.sys.mjs` | `LineReader`: lines split across packets, the terminating `.` line | **Copy** the edge cases into the multi-line reader tests |
| `TB/mailnews/compose/src/MessageSend.sys.mjs` | `_deliverAsNews` when `newsgroups` is set | **Copy**: a message with `Newsgroups:` goes to NNTP, not SMTP |
| `TB/mailnews/test/fakeserver/Nntpd.sys.mjs` | `NntpDaemon` (groups, articles, `getGroupStats`), `NewsArticle`, handlers `NNTP_RFC977_handler`, `NNTP_RFC2980_handler` (XOVER, XHDR, LIST ACTIVE, MODE), `NNTP_Giganews_handler`, `NNTP_RFC4643_extension` (AUTHINFO, per-group credentials) | **Copy** into `mrv-testkit` |
| `TB/mailnews/news/test/unit/` | Scenarios: `test_xover.js`, `test_nntpPost.js`, `test_nntpPassword.js`, `test_nntpPasswordFailure.js`, `test_nntpPostAuthRequired.js`, `test_nntpGroupPassword.js`, `test_nntpResponseErrors.js`, `test_getNewsMessage.js`, `test_removeExpiredArticles.js`, `test_nntpProtocols.js` | **Copy** as Rust integration tests |
| `TB/mailnews/extensions/newsblog/FeedUtils.sys.mjs` | Constants (`REQUEST_ACCEPT`, `REQUEST_TIMEOUT` 30 s, `kMaxConcurrentFeeds` 25, `INVALID_ITEM_PURGE_DELAY` 1 day, `kBiffPollMinutes` 1); `_optionsDefault` (`updateMinutes: 100`); `downloadFeed` (skip paused, skip until interval passed, throttle background checks); `isValidScheme`; `getFavicon` once a day | **Copy** the defaults and scheduling rules. **Skip** `file:` feeds |
| `TB/mailnews/extensions/newsblog/Feed.sys.mjs` | `download`, `onDownloaded`, `onDownloadError` (304 → no new items, 401/403 → auth error), `invalidateItems` then `removeInvalidItems` with the purge delay, `createFolder` | **Copy** the item lifecycle |
| `TB/mailnews/extensions/newsblog/FeedItem.sys.mjs` | `normalizeMessageID` (`<escaped-id@localhost.localdomain>`), `store` (description or title as fallback content), `writeToFolder` (plain-text subject with whitespace collapsed, W3C date to RFC 5322, `References`/`In-Reply-To`, multiple authors, `Keywords` from categories, `Content-Base`), `FeedEnclosure` | **Copy** the message shape and the Message-ID format (so Thunderbird-imported feed folders dedupe) |
| `TB/mailnews/extensions/newsblog/FeedParser.sys.mjs` | `parseAsAtomIETF`, `isPermanentRedirect` and `isValidRedirectUrl`, `findSyUpdateTags`, `dateRescue` (integer timestamps), `stripTags` | **Simplify**: `feed-rs` parses; **Copy** `dateRescue` and the redirect rules |
| `TB/mailnews/extensions/newsblog/feed-subscriptions.js` | The subscription manager: per-feed status, pause, interval, OPML import and export | **Copy** the feature list for our UI |
| `TB/mailnews/extensions/newsblog/test/unit/` | `test_feedparser.js`, `test_feeditem.js`, `test_feedDownloadTimeout.js`, `test_isValidScheme.js`, and the XML files in `resources/` | **Copy** scenarios and fixtures (MPL-2.0 note in the fixtures README) |
| `TB/mailnews/base/content/subscribe.js` | The newsgroup subscribe dialog: search, tree of groups, refresh, new groups tab | **Copy** the features; rebuild the UI |

**Thunderbird tests to port:** `TB/mailnews/news/test/unit/test_xover.js`, `test_nntpPost.js`, `test_nntpPassword.js`, `test_nntpPasswordFailure.js`, `test_nntpPostAuthRequired.js`, `test_nntpGroupPassword.js`, `test_nntpResponseErrors.js`, `test_getNewsMessage.js`, `test_removeExpiredArticles.js`, `test_nntpProtocols.js`; `TB/mailnews/extensions/newsblog/test/unit/test_feedparser.js`, `test_feeditem.js`, `test_feedDownloadTimeout.js`, `test_isValidScheme.js`.

## Notion Mail design reference

| Surface | Used in steps | Notes |
|---|---|---|
| `account-connect` | 33.5.1 | Two new account kinds in Add Account |
| `dialog` | 33.5.2, 33.5.3 | Subscribe dialogs |
| `search-bar` | 33.5.2 | Group search inside the subscribe dialog |
| `inbox-list`, `inbox-row` | 33.5.2 | Virtualized group list rows (same row metrics) |
| `folder-tree`, `sidebar-item` | 33.5.4 | Newsgroup and feed folders with icons and counts |
| `message-header` | 33.5.5 | "Open website" and "Followup" actions |
| `remote-content-banner` | 33.5.5 | Per-subscription remote content allowance |
| `composer-recipients` | 33.5.6 | Newsgroups field with pills |
| `settings-row`, `settings-modal` | 33.5.3 | Per-feed interval, pause, OPML |
| `sync-status`, `error-state` | 33.5.4 | Feed and server errors |
| `empty-state`, `loading-state` | 33.5.2 | No groups match; group list refresh progress |

**Library entries** (from `design/references/usage-map.md`; `design.py refs 33` lists the exact Figma entries):
every icon comes from **U1** icons (Notion Icons); this phase also builds from **U2** illustrations (Notion Club, Office Club); **U3** delivery and payment illustrations (Ecommerce Club); **U4** sidebar chrome (Page 1, Page 2, Notion, Homepage); **U5** document layout (Page 1, Page 2, Wikis); **U6** right side panel (Page 2); **U7** welcome and sign-in (Sign Up, Homepage, Personal Use); **U9** option cards and security settings (Pricing, Enterprise); **U10** forms (Contact Sales); **U11** security visuals (Enterprise); **U12** integrations (Connection, Make Integration); **U17** wallpapers (Notion Wallpapers).
Each UI file records the entries it used in its `// design-ref:` line.

## Data model changes

The `accounts.kind` values `'nntp'` and `'feeds'` already exist (Phase 4).
Newsgroups are `folders` rows with the `Newsgroup` flag (`0x00000001`,
`nsMsgFolderFlags.idl`) and `remote_path` = group name; the article number is
`message_locations.remote_uid`. Per-group state uses `folder_properties`:
`nntp.known_articles` and `nntp.read_articles` (`ArticleSet` strings). Feed
messages carry the `FeedMsg` message flag (`0x00000040`). Per-account settings
(`account:<id>`): `news.max_articles` (500), `news.mark_old_read` (false),
`news.always_authenticate` (false), `news.max_connections` (2).

`crates/mrv-store/migrations/3301_news_groups.sql`:

```sql
CREATE TABLE news_groups_available (       -- cache of LIST ACTIVE for the subscribe dialog
  account_id INTEGER NOT NULL REFERENCES accounts(id) ON DELETE CASCADE,
  name TEXT NOT NULL,
  description TEXT,                         -- from LIST NEWSGROUPS
  low INTEGER, high INTEGER,
  posting TEXT NOT NULL DEFAULT 'y',        -- 'y' | 'n' | 'm' (moderated)
  first_seen_at INTEGER NOT NULL,           -- drives the "New groups" tab
  PRIMARY KEY(account_id, name));
```

`crates/mrv-store/migrations/3302_feeds.sql`:

```sql
CREATE TABLE feed_subscriptions (
  id INTEGER PRIMARY KEY,
  account_id INTEGER NOT NULL REFERENCES accounts(id) ON DELETE CASCADE,
  folder_id INTEGER NOT NULL REFERENCES folders(id) ON DELETE CASCADE,
  url TEXT NOT NULL, title TEXT, site_url TEXT,
  etag TEXT, last_modified TEXT,             -- conditional GET
  update_minutes INTEGER NOT NULL DEFAULT 100,
  enabled INTEGER NOT NULL DEFAULT 1,        -- user pause
  paused_by_error INTEGER NOT NULL DEFAULT 0,
  last_update_at INTEGER, last_new_item_at INTEGER,
  last_status INTEGER, last_error TEXT,
  icon_blob_hash TEXT,
  created_at INTEGER NOT NULL,
  UNIQUE(account_id, url));
CREATE INDEX feed_subscriptions_folder ON feed_subscriptions(folder_id);
CREATE TABLE feed_items (                    -- like TB's feeditems.json
  subscription_id INTEGER NOT NULL REFERENCES feed_subscriptions(id) ON DELETE CASCADE,
  item_key TEXT NOT NULL,                    -- guid/id, else link, else hash(title, date)
  message_id INTEGER REFERENCES messages(id) ON DELETE SET NULL,
  valid INTEGER NOT NULL DEFAULT 1,
  first_seen_at INTEGER NOT NULL, last_seen_at INTEGER NOT NULL,
  PRIMARY KEY(subscription_id, item_key));
```

Both tables are new to [06-data-model.md](../foundations/06-data-model.md) ("Phase 16 onward") and are reported for that file.

## Sub-phases and steps

### 33.1 NNTP client

**Outcome:** `mrv-nntp` speaks RFC 3977 with RFC 2980 and RFC 4643 extensions,
tested against a fake server ported from Thunderbird.

- [ ] **33.1.1 Record decision 0075 (NNTP client).** Options: the old `nntp` crate (blocking, unmaintained), a codec crate, or our own small async client on `tokio` + `rustls` through `mrv-net`. NNTP is line-based and small; Thunderbird wrote its own in 1.3k lines of JS. Recommended: our own. Write `plan/decisions/0075-nntp-client.md`.
  **Check:** decision recorded.
- [ ] **33.1.2 Create the crate and connect.** `crates/mrv-nntp/`: `lib.rs` (re-exports), `error.rs` (`NntpError`: `Io`, `Tls`, `Protocol { code, text }`, `AuthFailed`, `NoSuchGroup`, `NoSuchArticle`, `PostingNotAllowed`). `connection/connect.rs`: plain on 119, implicit TLS on 563, STARTTLS (RFC 4642) when offered. `connection/greeting.rs`: 200 posting allowed, 201 no posting, else error.
  **Check:** `cargo nextest run -p mrv-nntp connect`.
- [ ] **33.1.3 Read responses.** `response/status.rs`: `parse_status(line) -> Status { code: u16, text }`. `response/multiline.rs`: reads until `.\r\n`, undoes dot-stuffing, handles lines split across reads and a line cap of 64 MiB (`mailnews.max_response_line_length`). Tests ported from the `LineReader` edge cases.
  **Check:** `cargo nextest run -p mrv-nntp response`.
- [ ] **33.1.4 Capabilities and reader mode.** `session/capabilities.rs`: send `CAPABILITIES` (RFC 3977 §5.2); on 500 assume RFC 977/2980 behavior. `session/mode_reader.rs`: send `MODE READER` once per connection when the server lists `MODE-READER`, then re-read capabilities (as `_actionModeReader`).
  **Check:** unit tests for both paths.
- [ ] **33.1.5 Authenticate.** `auth/authinfo.rs`: `AUTHINFO USER` → 281 done or 381 → `AUTHINFO PASS` → 281; 481 → `AuthFailed`; 482 out of sequence → `Protocol`. `session/command.rs` wraps every command: on 480, authenticate once and resend the same command (the `_onData` → `_actionAuthUser` → `_currentAction` path). With `always_authenticate`, authenticate right after the greeting (`pushAuth`). Credentials come in as a `Credentials` value; the crate never reads the keychain.
  **Check:** unit tests for each status path.
- [ ] **33.1.6 Group lists.** `groups/list_active.rs` (`LIST ACTIVE` → name, high, low, posting flag), `groups/descriptions.rs` (`LIST NEWSGROUPS`), `groups/newgroups.rs` (`NEWGROUPS yyyymmdd hhmmss GMT` for the last 180 days by default, as `_actionNewgroups`). Stream results; a large server lists 100k+ groups.
  **Check:** unit tests on fixture responses.
- [ ] **33.1.7 Select a group.** `groups/select.rs`: `GROUP name` → `GroupInfo { count, low, high }` from `211 count low high name`; 411 → `NoSuchGroup`.
  **Check:** unit test.
- [ ] **33.1.8 Fetch overviews.** `articles/overview.rs`: `OVER low-high` when capabilities list `OVER`, else `XOVER`; 224 then tab-separated lines with 8 fields (number, subject, from, date, message-id, references, bytes, lines); skip short lines (as `processXOverLine`). On a non-224 reply, fall back to `HEAD n` per article and skip 423 (as `_actionXOverResponse`, `_actionHeadResponse`). Return `Vec<Overview>`.
  **Check:** unit tests for OVER, XOVER and the HEAD fallback.
- [ ] **33.1.9 Fetch articles.** `articles/fetch.rs`: `ARTICLE n` or `ARTICLE <message-id>` → raw bytes; 423 and 430 → `NoSuchArticle`.
  **Check:** unit test.
- [ ] **33.1.10 Post.** `post/post.rs`: `POST` → 340 → send the message with dot-stuffing (RFC 3977 §3.1.1, as `NntpService.postMessage`) and `.` → 240 ok; 440 → `PostingNotAllowed`; 441 → `Protocol`.
  **Check:** unit test with a body line starting with `.`.
- [ ] **33.1.11 Add `ArticleSet`.** `articles/article_set.rs`, a port of `MsgKeySet`: `parse("1-29627,29635")`, `add`, `add_range`, `contains`, `last_missing_range(low, high)`, `Display`. Put it in its own file with the MPL-2.0 header (close port).
  **Check:** unit and `proptest` tests (round trip, ranges merge).
- [ ] **33.1.12 Add the connection pool.** `connection/pool.rs`: at most `max_connections` (default 2, as `maximumConnectionsNumber`), idle reuse, drop on error.
  **Check:** test that a third request waits.
- [ ] **33.1.13 Port the fake server.** `crates/mrv-testkit/src/fake_nntp/`: `daemon.rs` (`NntpDaemon`: groups, articles, per-group credentials), `article.rs`, `handler_rfc977.rs`, `handler_rfc2980.rs`, `handler_giganews.rs`, `auth_rfc4643.rs`, sharing the transcript recorder and fault injection of the other fake servers. `just fake-nntp` runs it with sample groups for manual testing.
  **Check:** `cargo nextest run -p mrv-testkit fake_nntp`.
- [ ] **33.1.14 Port the protocol tests.** `crates/mrv-nntp/tests/`: `test_xover.rs` (RFC 2980 uses XOVER; RFC 977 handler forces HEAD 1…8 with articles 5 and 6 missing), `test_nntp_post.rs`, `test_nntp_password.rs`, `test_nntp_password_failure.rs`, `test_nntp_post_auth_required.rs`, `test_nntp_group_password.rs`, `test_nntp_response_errors.rs`, `test_get_news_message.rs`, `test_nntp_protocols.rs`. Each names its TB source at the top.
  **Check:** `cargo nextest run -p mrv-nntp`.
- [ ] **33.1.15 Commit.** `feat(nntp): async nntp client with fake server and ported tests`.

### 33.2 News accounts and groups

**Outcome:** A news account syncs subscribed groups through the sync engine,
and posting works.

- [ ] **33.2.1 Add migration 3301.** `crates/mrv-store/migrations/3301_news_groups.sql` (DDL above) and `crates/mrv-store/src/repos/news_groups.rs` (`replace_for_account`, `upsert_new`, `search(account, query, limit)`, `new_since(ts)`).
  **Check:** repository tests.
- [ ] **33.2.2 Add the account kind.** In `mrv-accounts`: support `AccountKind::Nntp` (enum from 6.1.2), server role `incoming` with protocol `nntp`, default ports 119/563, and the per-account settings listed above. No autoconfig: news servers are not in ISPDB.
  **Check:** `mrv-accounts` tests create and load a news account.
- [ ] **33.2.3 Write the NNTP backend.** `crates/mrv-sync/src/nntp_backend/` next to `imap_backend/` (8.6.1), with `NntpBackend` in `nntp_backend.rs` implementing `MailBackend`:
  - `folders.rs`: subscribed groups → folders with the `Newsgroup` flag.
  - `sync_group.rs`: `GROUP`, then the range from `range.rs`, then overviews → headers-only ingest (`body_state = 1`, `remote_uid` = article number, subject decoded and `Re:` stripped, references kept), then update `nntp.known_articles`.
  - `range.rs`: `fetch_range(known, low, high, max_articles, mark_old_read)`, a port of `getArticlesRangeToFetch`; with more than `max_articles` new, take the newest `max_articles` and, if `mark_old_read`, mark the rest read.
  - `body.rs`: `ARTICLE n` into the blob store.
  - `ops.rs`: flags and tags are local only; delete hides locally; copy to a local folder is allowed; move and server delete return `Unsupported`.
  - `capabilities.rs`: reports all of the above to the sync engine.

  **Check:** `crates/mrv-sync/tests/nntp_backend.rs` against the fake server: first sync, incremental sync, `max_articles` cap.
- [ ] **33.2.4 Load older articles.** `NewsService::load_older(folder, count)` fetches the next older range (the `_getOldMessages` path). This replaces Thunderbird's modal "download N headers?" dialog, which does not fit background sync.
  **Check:** integration test.
- [ ] **33.2.5 Remove expired articles.** When `GROUP` reports `low` above our lowest article number, delete local rows below `low` that are not starred, in one transaction. Port `test_removeExpiredArticles.js`.
  **Check:** `crates/mrv-sync/tests/test_remove_expired_articles.rs`.
- [ ] **33.2.6 Subscribe and refresh the group list.** `crates/mrv-core/src/news/service.rs`: `refresh_group_list(account)` (LIST ACTIVE + LIST NEWSGROUPS into the cache, as a job with progress), `check_new_groups(account)` (NEWGROUPS), `subscribe(account, name)` (creates the folder and queues a sync), `unsubscribe`. Commands in `src-tauri/src/features/news/commands.rs`. CLI: `mrv news groups --account <id> [--search q]`, `mrv news subscribe`.
  **Check:** `crates/mrv-core/tests/news_subscribe.rs`.
- [ ] **33.2.7 Post through the outbox.** A message whose compose fields contain newsgroups is built with a `Newsgroups:` header (and no `To:` required) and handed to the outbox; add an `NntpTransport` arm to `transport_for` (14.4.3) for account kind `nntp` (as `MessageSend._deliverAsNews`). After a 240, the copy is saved to the account's local Sent folder.
  **Check:** `crates/mrv-sync/tests/nntp_post_via_outbox.rs` (fake server receives the article, dot-stuffed).
- [ ] **33.2.8 Commit.** `feat(sync): nntp backend, subscriptions and posting`.

### 33.3 Feed fetching and parsing

**Outcome:** `mrv-feeds` downloads a feed politely, parses RSS 0.9x/1.0/2.0,
Atom and JSON Feed, and turns each item into an RFC 5322 message.

- [ ] **33.3.1 Record decision 0076 (feeds).** Options: `feed-rs`, `rss` + `atom_syndication`, a custom parser. Also decide the storage model: items as messages in the blob store (Thunderbird's model) vs a separate article table. Recommended: `feed-rs` (one model for every format), items as messages so search, tags and filters work. Write `plan/decisions/0076-feeds.md`.
  **Check:** decision recorded.
- [ ] **33.3.2 Create the crate and fetch.** `crates/mrv-feeds/`: `lib.rs`, `error.rs` (`FeedError`: `Http(status)`, `Timeout`, `Parse`, `InvalidScheme`, `AuthRequired`). `fetch/http.rs`: `fetch(url, validators) -> FetchOutcome { NotModified | Body { bytes, etag, last_modified, final_url } }` using the `mrv-net` client, `Accept` set to `FeedUtils.REQUEST_ACCEPT`, 30 s timeout, `If-None-Match`/`If-Modified-Since`. `fetch/scheme.rs`: only `http` and `https` (Thunderbird also allows `file:`; we skip it, no use case). 401/403 → `AuthRequired`.
  **Check:** tests against the fake feed server (33.3.6): 200, 304, 401, stalled response times out (port of `test_feedDownloadTimeout.js`), `test_isValidScheme.js` cases.
- [ ] **33.3.3 Handle redirects.** `fetch/redirect.rs`: follow redirects; a 301/308 chain updates the stored URL (as `isPermanentRedirect`); never follow to a non-http(s) URL (`isValidRedirectUrl`).
  **Check:** unit tests.
- [ ] **33.3.4 Parse.** `parse/parse.rs`: `parse_feed(bytes, base_url) -> ParsedFeed { title, site_url, ttl, items }` over `feed-rs`; `parse/item_key.rs`: guid/id, else link, else blake3 of title + date; `parse/date_rescue.rs`: integer timestamps within 3 years are accepted (port of `dateRescue`), otherwise now; resolve relative links and enclosure URLs against the base.
  **Check:** `crates/mrv-feeds/tests/test_feedparser.rs` using the XML files copied from `TB/mailnews/extensions/newsblog/test/unit/resources/` into `crates/mrv-feeds/tests/fixtures/` (with a README noting MPL-2.0 origin): RSS 1.0, RSS 2.0 guids, duplicate media content, Atom dates, Atom 0.3 dates, Atom entry as root, relative enclosures, many categories.
- [ ] **33.3.5 Convert items to messages.** `convert/to_message.rs` builds bytes with the Phase 13 MIME builder, following `FeedItem.writeToFolder`: `From` = item authors or the feed title; `Date` in RFC 5322; `Subject` = title as plain text with whitespace collapsed; `Message-ID` from `convert/message_id.rs` (port of `normalizeMessageID`: escape `% < > @` and whitespace, `<id@localhost.localdomain>`); `Content-Base` = item link; `Keywords` from categories; `References`/`In-Reply-To` from `thr:in-reply-to`; HTML body from a template with title, link and content (or description, or title). `convert/enclosures.rs` lists enclosures as links; they are not downloaded.
  **Check:** `crates/mrv-feeds/tests/test_feeditem.rs` ported from `test_feeditem.js`: Message-ID escaping, `$&` kept in content, content cannot inject MIME parts.
- [ ] **33.3.6 Add the fake feed server.** `crates/mrv-testkit/src/fake_http/feed_server.rs`: serves fixture files with ETag and Last-Modified, supports 304, 401, redirects, and a stalled response.
  **Check:** `cargo nextest run -p mrv-testkit feed_server`.
- [ ] **33.3.7 Commit.** `feat(feeds): fetch, parse and convert feeds to messages`.

### 33.4 Feed accounts and folders

**Outcome:** A feeds account holds subscriptions in folders, refreshes them on a
schedule, and keeps each item exactly once.

- [ ] **33.4.1 Add migration 3302.** `crates/mrv-store/migrations/3302_feeds.sql` (DDL above), repositories `repos/feed_subscriptions.rs` and `repos/feed_items.rs`.
  **Check:** repository tests.
- [ ] **33.4.2 Add the account kind.** `AccountKind::Feeds` (6.1.2) with no server row; creating it makes a root folder. Each new subscription gets its own folder named from the feed title (sanitized, unique), and a folder may hold several feeds.
  **Check:** `mrv-accounts` tests.
- [ ] **33.4.3 Write the feeds backend.** `crates/mrv-sync/src/feeds_backend/`, with `FeedsBackend` in `feeds_backend.rs` implementing `MailBackend`:
  - `refresh.rs`: `refresh_subscription(sub)`: fetch; on 304 record "no new items"; parse; mark all items of the subscription invalid, mark seen items valid with `last_seen_at`, convert and ingest new items (`prepare_message`, `IngestBatch::commit`, 4.4.4) with the `FeedMsg` flag and `body_state = 3` (as `Feed.invalidateItems` and `FeedItem.store`); dedupe by Message-ID across feeds in the same folder.
  - `purge.rs`: delete `feed_items` rows that are invalid and unseen for more than 1 day (`INVALID_ITEM_PURGE_DELAY`). Messages stay.
  - `ops.rs`: flags, tags, delete and move are local operations.

  **Check:** `crates/mrv-sync/tests/feeds_backend.rs` (new, unchanged, dropped-then-purged items; same item in two feeds stored once).
- [ ] **33.4.4 Schedule refreshes.** `feeds_backend/scheduler.rs`: a tick every minute (`kBiffPollMinutes`) queues a `feeds.refresh` job for each subscription whose `last_update_at + update_minutes` has passed, skipping paused ones; at most 25 run at once (`kMaxConcurrentFeeds`). On an error, set `paused_by_error` until the user clicks Update now or the app restarts (`rss.disable_feeds_on_update_failure`). "Update now" ignores the interval, as `downloadFeed` does for a manual check. If the feed has a `ttl` larger than `update_minutes`, use the `ttl`.
  **Check:** `scheduler.rs` tests with a paused tokio clock.
- [ ] **33.4.5 Fetch favicons.** `crates/mrv-feeds/src/icon/favicon.rs`: once a day per site, fetch the `<link rel="icon">` from the site page, else `/favicon.ico`, cap 64 KB, store in the blob store, set `icon_blob_hash`; serve through `mrv://feed-icon/<subscription>`.
  **Check:** test against the fake server.
- [ ] **33.4.6 Import and export OPML.** `crates/mrv-feeds/src/opml/import.rs` and `export.rs` with the `opml` crate: outlines become folders and subscriptions; export writes one outline per folder. CLI `mrv feeds import-opml <file>`.
  **Check:** round-trip test.
- [ ] **33.4.7 Add the service and commands.** `crates/mrv-core/src/feeds/service.rs`: `preview(url)` (fetch and parse without saving), `subscribe(account, url, folder?)`, `unsubscribe`, `update_now(sub)`, `set_interval`, `set_enabled`, `list(account)`. Commands in `src-tauri/src/features/feeds/commands.rs`. CLI `mrv feeds add <url>` and `mrv feeds refresh`.
  **Check:** `crates/mrv-core/tests/feeds_subscribe.rs`.
- [ ] **33.4.8 Commit.** `feat(sync): feeds backend, scheduling, favicons and opml`.

### 33.5 UI

**Outcome:** Users add news and feed accounts, subscribe, read, post and manage
feeds from the app.

- [ ] **33.5.1 Add the account kinds to Add Account.** In `features/account-setup/`: a kind picker (Email, Newsgroups, Feeds). Newsgroups: name, email (for posting), server, port, TLS, optional username. Feeds: account name only, then the feed subscribe dialog.
  **Design refs:** `account-connect`, `settings-row`.
  **Check:** `account-kind-picker.test.tsx`.
- [ ] **33.5.2 Build the newsgroup subscribe dialog.** `features/news-subscribe/` in the standard feature layout: search field, virtualized group list with a checkbox, description and article count, tabs "All" and "New", "Refresh list" with job progress, and an empty state.
  **Design refs:** `dialog`, `search-bar`, `inbox-list`, `inbox-row`, `empty-state`, `loading-state`.
  **Check:** `news-subscribe.test.tsx`; `apps/desktop/e2e/news-subscribe.spec.ts` with fixtures.
- [ ] **33.5.3 Build the feed subscribe and manage UI.** `features/feed-subscriptions/`: `subscribe-dialog/` (URL field, preview of title and 3 latest items, folder choice), `manage/` (per folder: each feed with status, last update, last error, pause, interval, Update now, Unsubscribe; OPML import and export buttons), as in `feed-subscriptions.js`.
  **Design refs:** `dialog`, `settings-modal`, `settings-row`, `error-state`.
  **Check:** component tests and `apps/desktop/e2e/feed-subscribe.spec.ts`.
- [ ] **33.5.4 Show the folders.** The folder tree shows a newsgroup icon and the feed's favicon (fallback icon when missing), unread counts, and the account's sync status; feed errors show on the folder with a tooltip.
  **Design refs:** `folder-tree`, `sidebar-item`, `sync-status`.
  **Check:** `folder-tree` tests for both kinds.
- [ ] **33.5.5 Add reader actions.** For feed messages, the header shows **Open website** (the `Content-Base` URL, opened in the system browser after the Phase 27 link checks). For news articles, **Followup** (reply to the group) and **Reply to sender**. Remote content stays blocked by default; allowing it for a feed allows it for that subscription.
  **Design refs:** `message-header`, `remote-content-banner`.
  **Check:** `reader-actions.test.tsx`.
- [ ] **33.5.6 Add the Newsgroups field.** In `features/composer/composer-recipients/` (13.5.4): when the identity belongs to a news account, show a Newsgroups pill field (autocomplete from subscribed groups and the group cache); Followup fills it plus `References`.
  **Design refs:** `composer-recipients`.
  **Check:** `newsgroups-field.test.tsx`.
- [ ] **33.5.7 Commit.** `feat(desktop): news and feed accounts ui`.

## Learning site pages

Site: `learn/phase-33/`. Walkthrough topics:

1. `04-walkthrough/01-nntp-in-one-page.md`: greeting, CAPABILITIES, GROUP, OVER, ARTICLE, POST; the fake server transcript.
2. `04-walkthrough/02-multiline-responses.md`: `multiline.rs` and dot-stuffing; anchor `read_multiline`.
3. `04-walkthrough/03-authinfo-and-retry.md`: the 480 retry wrapper vs `NntpClient._onData`; anchor `with_auth_retry`.
4. `04-walkthrough/04-article-sets.md`: `ArticleSet` and `fetch_range`, ported from `MsgKeySet` and `getArticlesRangeToFetch`; anchors `last_missing_range`, `fetch_range`.
5. `04-walkthrough/05-a-backend-without-imap.md`: how `MailBackend` hides news and feeds from the rest of the app.
6. `04-walkthrough/06-fetching-feeds-politely.md`: conditional GET, timeouts, redirects; anchor `fetch_feed`.
7. `04-walkthrough/07-feed-items-as-messages.md`: `to_message.rs` and `message_id.rs` vs `FeedItem.writeToFolder`; anchor `item_to_message`.
8. `04-walkthrough/08-item-lifecycle-and-scheduling.md`: invalidate, mark valid, purge; the refresh scheduler.

## How to test

**Automated**

| Test | Location | Covers |
|---|---|---|
| Responses and dot-stuffing | `crates/mrv-nntp/src/response/*.rs` | Status lines, multi-line, split reads |
| Article sets | `crates/mrv-nntp/src/articles/article_set.rs` | Parse, merge, missing range (proptest) |
| Ported NNTP tests | `crates/mrv-nntp/tests/test_*.rs` | XOVER/HEAD fallback, post, auth, errors, article fetch |
| Fake NNTP | `crates/mrv-testkit/src/fake_nntp/` | Handler levels and auth |
| NNTP backend | `crates/mrv-sync/tests/nntp_backend.rs`, `test_remove_expired_articles.rs`, `nntp_post_via_outbox.rs` | Sync, cap, expiry, posting |
| Feed fetch | `crates/mrv-feeds/src/fetch/*.rs` + fake feed server | 200/304/401, timeout, schemes, redirects |
| Feed parsing | `crates/mrv-feeds/tests/test_feedparser.rs` | Ported TB fixtures |
| Item conversion | `crates/mrv-feeds/tests/test_feeditem.rs` | Message-ID, MIME safety |
| Feeds backend | `crates/mrv-sync/tests/feeds_backend.rs` | Item lifecycle, dedupe |
| Scheduler | `crates/mrv-sync/src/feeds_backend/scheduler.rs` | Interval, pause, concurrency cap |
| OPML | `crates/mrv-feeds/src/opml/` | Round trip |
| UI | `features/news-subscribe/`, `features/feed-subscriptions/`, `apps/desktop/e2e/*-subscribe.spec.ts` | Dialogs and flows |

Command: `just test` (plus `just e2e`)

**Manual checks**

1. `just fake-nntp`, then Add Account → Newsgroups → `127.0.0.1` → Subscribe… → search "test" → tick `test.filter` → the group shows 8 articles in threads.
2. Open an article → headers and body render; mark it read, restart → still read.
3. Followup → the composer shows the Newsgroups pill → Send → the fake server log shows a POST and the article appears after the next sync.
4. Add Account → Feeds → paste a real feed URL → the preview shows the title and three items → Subscribe → a folder with the site icon fills with items.
5. Click **Open website** on an item → the system browser opens the item link.
6. Feed manager → set the interval to 5 minutes → wait → `last update` changes; pause it → it stops updating.
7. Point a subscription at a URL that returns 404 → the folder shows an error and the feed pauses; fix the URL, click Update now → it resumes.
8. Search for a word from a feed item → it appears in results with mail.
9. Export OPML, delete the account, import the OPML → the same folders and feeds come back.

## Done criteria

- [ ] The visible result works as described, checked by hand.
- [ ] Every step above is ticked.
- [ ] `just ci` passes (lint, sizes, tests, bindings fresh).
- [ ] Every listed Thunderbird test has a ported Rust test that passes.
- [ ] First sync of a 10k-article group on the fake server finishes in under 5 s; a refresh of 100 feeds against the fake feed server finishes in under 10 s.
- [ ] Phase 30 budgets still pass (`just bench-report`).
- [ ] Decisions 0075 and 0076 are recorded.
- [ ] The learning site `learn/phase-33/` builds with `just learn-phase 33`, every walkthrough page above exists, and all includes resolve.
- [ ] The hub lists this phase.

## Post-phase checklist

- [ ] Remove dead code, debug logging and stray `TODO`s (each remaining TODO names a future step).
- [ ] Record any decisions in `plan/decisions/` and any plan changes in `plan/PLAN-CHANGES.md` (new tables for 06-data-model).
- [ ] Update `design/references/catalog.md` (accepted differences, missing references for the subscribe dialogs).
- [ ] Design provenance audit: every UI `.tsx` added in this phase starts with a `// design-ref:` line naming real surfaces and library entries, `check_work.py` passes, and no screen was invented where the library had a reference.
- [ ] Take demo screenshots into `learn/phase-33/src/images/` and fill `00-overview.md`.
- [ ] Build the learning site (`just learn`), add the phase row to `learn/hub/src/phases.md`, and merge the glossary.
- [ ] Mark the phase done in `plan/README.md`.
- [ ] Commit: `docs(plan): complete phase 33`.
- [ ] Demo the visible result to the user. List what was built, anything skipped and why, and any open questions.
