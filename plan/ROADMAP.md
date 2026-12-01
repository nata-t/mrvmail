# mrvmail roadmap

This is the full list of phases and sub-phases. Each phase has its own file in
[`phases/`](phases/), and that file holds the detailed steps.

**Rules for the roadmap**

- Phases run in order. A phase starts only when every item in its pre-phase
  checklist is true.
- Every phase ends with a feature you can run and see, plus that phase's
  learning site.
- Agents may add phases, sub-phases or steps. Follow
  [Changing the plan](foundations/01-rules-for-agents.md#9-changing-the-plan).
- "Visible result" is the demo you give at the end of the phase.

## Part A: Foundations

| # | Phase | Visible result |
|---|---|---|
| 1 | [Project bootstrap and core handshake](phases/phase-01-bootstrap.md) | The desktop app opens and shows a status card filled by the Rust core: version, data folder, schema version. The learning hub opens from a folder. |
| 2 | [Design language and component preview](phases/phase-02-design-language.md) | A Design Preview screen (it becomes a tab in Phase 3) with every token, type style and customized shadcn component, in light and dark mode, plus an overlay tool that compares them pixel for pixel against the Notion Mail references. |
| 3 | [App shell, tabs and navigation](phases/phase-03-app-shell.md) | The full three-pane app with demo data. Tabs open, close, reorder and come back after a restart. The command palette, keyboard shortcuts and resizable panes all work. |

**Sub-phases**

- 1.1 Repository and toolchain · 1.2 Tauri + React app · 1.3 `mrv-core` workspace and the first command · 1.4 Quality gates (lint, size limits, boundaries) · 1.5 CI · 1.6 Learning-site tooling and hub
- 2.1 Reference catalogue · 2.2 Design tokens (color, type, spacing, radius, shadow, motion) · 2.3 shadcn setup and theming · 2.4 Customizing the primitives · 2.5 Mail-specific components · 2.6 Design Preview screen and reference overlay · 2.7 Visual regression baseline
- 3.1 The core-client and mock transport · 3.2 Layout and resizable panes · 3.3 Sidebar with demo data · 3.4 Message list and reader placeholders · 3.5 Tab system · 3.6 Command palette and shortcuts · 3.7 Settings shell

## Part B: Local mail engine

| # | Phase | Visible result |
|---|---|---|
| 4 | [Local store and mailbox import](phases/phase-04-local-store-import.md) | Import an `.mbox`, `.eml` folder, maildir or Thunderbird "Local Folders". Browse a 100k-message folder with smooth scrolling, sorting and threads. |
| 5 | [Message reader](phases/phase-05-message-reader.md) | Open any message: headers, safe HTML in a sandbox, plain text, a remote-content banner, attachments (open and save), inline images and a conversation view. |

**Sub-phases**

- 4.1 SQLite store and migrations · 4.2 Blob store · 4.3 MIME header parsing · 4.4 Importers (mbox, eml, maildir) · 4.5 Threading (JWZ) · 4.6 Live view queries · 4.7 Background job queue · 4.8 Virtualized message list on real data · 4.9 Benchmark corpus and first measurements
- 5.1 Body parsing and part tree · 5.2 HTML sanitizer · 5.3 Message protocol handler (`mrv://`) and sandboxed frame · 5.4 Header pane · 5.5 Remote content policy · 5.6 Attachments · 5.7 Conversation view · 5.8 Reader in its own tab and window

## Part C: Accounts and sync

| # | Phase | Visible result |
|---|---|---|
| 6 | [Accounts, autoconfig and password sign-in](phases/phase-06-accounts-autoconfig.md) | An Add Account flow: type your email, the app finds the server settings, tests the IMAP and SMTP login, and the account appears in the sidebar. Passwords live in the system keychain. |
| 7 | [OAuth2 for Google and Microsoft](phases/phase-07-oauth2.md) | "Sign in with Google" and "Sign in with Microsoft" open the browser and come back signed in. Tokens refresh on their own. |
| 8 | [IMAP connection and folder sync](phases/phase-08-imap-folders.md) | The real folder tree from your server, with special folders, subscriptions and counts. |
| 9 | [IMAP message sync](phases/phase-09-imap-message-sync.md) | Your real inbox loads, keeps itself up to date, downloads bodies on demand, and reads offline. |
| 10 | [Live updates and notifications](phases/phase-10-live-updates.md) | Send yourself an email. It appears within seconds, with a desktop notification and the tray unread count. |
| 11 | [Message actions and offline queue](phases/phase-11-actions-offline.md) | Read, star, move, delete, archive and tag happen instantly. Turn the network off, keep working, turn it on: everything syncs. Undo works. |
| 12 | [Multiple accounts, unified inbox and Views](phases/phase-12-unified-views.md) | Several accounts at once, a unified inbox, and Notion-Mail-style saved Views. |

**Sub-phases**

- 6.1 Account and identity model · 6.2 Credential storage · 6.3 Autoconfig sources (ISPDB, well-known, MX) · 6.4 Guessing server settings · 6.5 Verifying the login · 6.6 Add Account UI · 6.7 Account settings and removal
- 7.1 Registering apps with providers (manual) · 7.2 PKCE loopback flow · 7.3 Token storage and refresh · 7.4 XOAUTH2 and OAUTHBEARER · 7.5 Sign-in UI and re-auth prompts
- 8.1 IMAP library spike and decision · 8.1a Fake IMAP server core · 8.2 Connection, TLS and capabilities · 8.3 Connection pool · 8.4 Namespaces and LIST · 8.5 Special-use folders · 8.6 Folder reconciliation · 8.7 Fake IMAP server in `mrv-testkit` · 8.8 Folder tree UI on real data
- 9.1 Folder sync state · 9.2 First header sync in batches · 9.3 Incremental sync with QRESYNC · 9.4 CONDSTORE fallback · 9.5 Plain-IMAP fallback · 9.6 UIDVALIDITY reset · 9.7 Bodies on demand and partial fetch · 9.8 Background body prefetch (auto-sync) · 9.9 Sync status UI · 9.10 Convergence, real servers and budgets
- 10.1 IDLE loop · 10.2 Polling the other folders · 10.3 Reconnect and backoff · 10.4 Desktop notifications · 10.5 Tray icon and unread badge · 10.6 Live list updates in the UI
- 11.1 `pending_ops` queue · 11.2 Optimistic local apply · 11.3 Replaying to the server · 11.4 Move/copy with UIDPLUS and MOVE · 11.5 Merging related ops · 11.6 Undo · 11.7 Offline mode and conflict rules · 11.8 Action UI (hover actions, context menu, shortcuts)
- 12.1 Account switcher and sidebar sections · 12.2 Unified inbox and smart folders · 12.3 Views model (saved queries) · 12.4 Views editor UI · 12.5 Group-by and sort options

## Part D: Composing

| # | Phase | Visible result |
|---|---|---|
| 13 | [Composer and sending](phases/phase-13-composer-send.md) | Write a new email with rich text, recipient pills and attachments, and send it over SMTP. It shows up in Sent. |
| 14 | [Reply, forward, drafts and the send queue](phases/phase-14-reply-drafts-queue.md) | Reply, reply all and forward with quoting. Drafts save on their own and sync. Offline outbox, undo send, scheduled send, templates and signatures. |

**Sub-phases**

- 13.1 MIME builder · 13.2 SMTP client and auth · 13.3 Compose model and identities · 13.4 Rich-text editor · 13.5 Recipient pills and autocomplete · 13.6 Attachments · 13.7 Save to Sent · 13.8 Composer UI (tab and window)
- 14.1 Reply and forward rules · 14.2 Quoting · 14.3 Draft autosave and IMAP APPEND · 14.4 Outbox and send queue · 14.5 Undo send and scheduled send · 14.6 Signatures · 14.7 Templates and snippets · 14.8 Send checks (forgotten attachment, big files, public recipients) · 14.8a Receipts (MDN and DSN) · 14.8b Inline reply composer

## Part E: Find and organize

| # | Phase | Visible result |
|---|---|---|
| 15 | [Search and the indexing pipeline](phases/phase-15-search-indexing.md) | Instant full-text search with operators (`from:`, `has:attachment` and more), quick filters and a search results tab. Indexing progress shows in the UI. |
| 16 | [Filters and rules](phases/phase-16-filters.md) | Create a rule like "from X: move and tag". It runs on new mail, and you can also run it by hand. Thunderbird filters import. |
| 17 | [Junk and spam](phases/phase-17-junk.md) | Marking mail as junk trains the classifier, and spam moves itself to Junk. |
| 18 | [Folders, tags and archiving](phases/phase-18-folders-tags-archive.md) | Create, rename, move and delete folders. Manage tags. Archive by year or month. Compaction runs. |

**Sub-phases**

- 15.1 Text extraction stage · 15.2 FTS5 index · 15.3 Query language parser · 15.4 Search service and ranking · 15.5 Server-side IMAP SEARCH fallback · 15.6 Search UI and results tab · 15.7 Quick filter bar · 15.8 AI hooks: chunking table and provider trait
- 16.1 Filter model and storage · 16.2 Condition matching · 16.3 Actions · 16.4 Running on incoming mail · 16.5 Running by hand and on a schedule · 16.6 Filter editor UI · 16.7 Importing `msgFilterRules.dat`
- 17.1 Tokenizer · 17.2 Bayesian classifier · 17.3 Training data storage · 17.4 Using server spam headers · 17.5 Junk UI and settings · 17.6 Accuracy measurement
- 18.1 Folder operations on the server · 18.2 Folder UI (drag and drop, context menu) · 18.3 Tag management · 18.4 Archiving rules · 18.5 Retention and compaction

## Part F: Providers

| # | Phase | Visible result |
|---|---|---|
| 19 | [Gmail and Microsoft 365 specifics](phases/phase-19-gmail-m365.md) | Gmail labels show as pills, with no duplicate messages across labels. Gmail threads match the web. Microsoft throttling is handled. |
| 20 | [POP3 accounts](phases/phase-20-pop3.md) | A POP3 account downloads mail, with "leave on server" and "delete after N days". |
| 21 | [Exchange (EWS and Microsoft Graph)](phases/phase-21-exchange.md) | An Exchange or Microsoft 365 account syncs folders and messages and sends mail without IMAP. |

**Sub-phases**

- 19.1 Gmail extensions (X-GM-MSGID, THRID, LABELS) · 19.2 Labels model and All Mail dedupe · 19.3 Gmail delete and archive behavior · 19.4 Label UI · 19.5 Microsoft quirks and throttling
- 20.1 POP3 client · 20.2 UIDL state · 20.3 Leave-on-server rules · 20.4 Delivery to local folders and filters · 20.5 POP3 account UI
- 21.1 Studying Thunderbird's Rust EWS and Graph clients · 21.2 EWS adapter (`ews` crate) · 21.3 Graph adapter (`ms_graph_tb` ideas) · 21.4 Exchange autodiscover · 21.5 Folder and message sync through the sync engine · 21.6 Sending through Exchange

## Part G: People and time

| # | Phase | Visible result |
|---|---|---|
| 22 | [Address book and contacts](phases/phase-22-contacts.md) | A Contacts tab, vCard import, collected addresses, better autocomplete ranking, and CardDAV sync. |
| 23 | [Calendar invitations (iMIP)](phases/phase-23-invitations.md) | An invitation card in the reader. Accept or decline sends the reply. |
| 24 | [Calendar and CalDAV](phases/phase-24-calendar.md) | A Calendar tab with week and month views, synced over CalDAV, with event editing and reminders. |

**Sub-phases**

- 22.1 Contact model on vCard · 22.2 Local address books · 22.2a Import vCard, CSV and LDIF · 22.3 Collected addresses · 22.4 Autocomplete ranking · 22.5 CardDAV sync · 22.6 Contacts UI
- 23.1 Finding `text/calendar` parts · 23.2 iCalendar parsing · 23.3 Invitation card UI · 23.4 iTIP replies · 23.5 Updates and cancellations
- 24.1 Calendar model and storage · 24.2 CalDAV discovery and sync · 24.3 Recurrence and time zones · 24.4 Calendar views · 24.5 Event editor · 24.6 Reminders

## Part H: Security and privacy

| # | Phase | Visible result |
|---|---|---|
| 25 | [OpenPGP and Autocrypt](phases/phase-25-openpgp.md) | Encrypt, sign, decrypt and verify, with a key manager and Autocrypt. |
| 26 | [S/MIME](phases/phase-26-smime.md) | S/MIME signed and encrypted mail, both reading and sending. |
| 27 | [Security hardening](phases/phase-27-security-hardening.md) | A phishing banner, link warnings, a count of blocked trackers, fuzzing reports and a written threat model. |

**Sub-phases**

- 25.1 Sequoia setup and the keyring · 25.2 Decrypt and verify on read · 25.3 Encrypt and sign on send · 25.4 Key manager UI · 25.5 Autocrypt and WKD · 25.6 Per-identity security settings
- 26.1 Certificate store · 26.2 Reading signed and encrypted mail · 26.3 Sending signed and encrypted mail · 26.4 Certificate UI
- 27.1 Threat model · 27.2 CSP and IPC permission audit · 27.3 Parser fuzzing · 27.4 Phishing and link checks · 27.5 Tracker blocking · 27.6 Dependency audit in CI · 27.7 Attachment risk warnings · 27.8 Secret handling review

## Part I: Settings and migration

| # | Phase | Visible result |
|---|---|---|
| 28 | [Settings and preferences](phases/phase-28-settings.md) | Complete settings: General, Appearance, Reading, Composing, Notifications, Privacy, Accounts, Shortcuts. |
| 29 | [Thunderbird profile import and export](phases/phase-29-tb-import-export.md) | Point the app at a Thunderbird profile and get its accounts, identities, filters, address books, tags and local folders. Export everything to a zip. |

**Sub-phases**

- 28.1 Typed settings schema · 28.2 Settings storage and scopes · 28.3 Settings UI pages · 28.4 Density and font size · 28.5 Customizable shortcuts · 28.6 Settings search
- 29.1 Reading `prefs.js` · 29.2 Accounts and identities · 29.3 Filters and tags · 29.4 Address books · 29.5 Local folders and `.msf` flags · 29.5a OpenPGP keys · 29.6 Import UI · 29.7 Export

## Part J: Quality, performance and release

| # | Phase | Visible result |
|---|---|---|
| 30 | [Performance against Thunderbird](phases/phase-30-performance.md) | A benchmark report that compares every budget with Thunderbird's numbers, with all of them met. |
| 31 | [Accessibility and languages](phases/phase-31-a11y-i18n.md) | The whole app works by keyboard and screen reader. It runs in a second language and in a right-to-left layout. |
| 32 | [Packaging, auto-update and release](phases/phase-32-packaging-release.md) | Install from an AppImage, `.deb` or Flatpak, and watch the app update itself from one version to the next. |

**Sub-phases**

- 30.1 Thunderbird baseline runs · 30.2 Core benchmarks · 30.3 UI benchmarks · 30.4 Fixing the hot spots · 30.5 Benchmarks in CI
- 31.1 Keyboard audit · 31.2 Screen reader audit · 31.3 Color contrast and reduced motion · 31.4 i18n framework and string extraction · 31.5 Second language and RTL
- 32.1 Linux packages · 32.2 Signing · 32.3 Update server and updater · 32.4 Crash and log reports (opt-in) · 32.5 Release checklist and the first release

## Part K: Parity extras

| # | Phase | Visible result |
|---|---|---|
| 33 | [Newsgroups (NNTP) and RSS/Atom feeds](phases/phase-33-news-feeds.md) | Subscribe to a newsgroup and an RSS feed, and read both like mail. |
| 34 | [Plugin API](phases/phase-34-plugins.md) | A sample plugin adds a message action and a composer button. |

**Sub-phases**

- 33.1 NNTP client · 33.2 News accounts and groups · 33.3 Feed fetching and parsing · 33.4 Feed accounts and folders · 33.5 UI
- 34.1 API design from Thunderbird's WebExtension schemas · 34.2 Sandbox and permissions · 34.3 Extension points (menus, actions, compose) · 34.4 Sample plugins

## Part L: AI and RAG

| # | Phase | Visible result |
|---|---|---|
| 35 | [AI foundations: providers, privacy and embeddings](phases/phase-35-ai-foundations.md) | AI settings (a local model or a cloud provider you choose), embedding backfill progress, and privacy controls for each account. |
| 36 | [Summaries and thread digests](phases/phase-36-ai-summaries.md) | A one-click summary for any thread, plus a daily digest. |
| 37 | [Smart compose and reply drafting](phases/phase-37-ai-compose.md) | Draft a reply from a short instruction, rewrite selected text, and accept inline suggestions. |
| 38 | [Semantic and hybrid search](phases/phase-38-semantic-search.md) | Search by meaning ("the invoice from the plumber last spring") and get mixed keyword and vector results. |
| 39 | [Chat with your mailbox](phases/phase-39-mailbox-chat.md) | A chat panel that answers questions about your mail, with links to the messages it used. |

**Sub-phases**

- 35.1 Provider implementations (local and cloud) · 35.2 Privacy policy engine · 35.3 Embedding jobs and the vector store · 35.4 Backfill and incremental updates · 35.5 AI settings UI
- 36.1 Prompt and context building · 36.2 Summary cache · 36.3 Thread summary UI · 36.4 Daily digest · 36.5 Evaluation set
- 37.1 Reply drafting · 37.2 Rewrite actions · 37.3 Inline suggestions · 37.4 Composer AI UI
- 38.1 Query embedding · 38.2 Hybrid ranking (BM25 + vectors) · 38.3 Search UI changes · 38.4 Evaluation set · 38.5 Performance budget B17
- 39.1 Retrieval pipeline · 39.2 Answering with citations · 39.3 Chat UI · 39.4 Guardrails and evaluation

## Out of scope for now (parking lot)

- Chat protocols (XMPP, Matrix, IRC). Thunderbird's `chat/` is about 250k lines, and few people use it.
- macOS and Windows builds. The architecture keeps them possible, and Phase 32 lists the steps for later.
- Mobile apps.
- LDAP directories, POP3 deferred accounts, EWS NTLM auth.
- Calendar tasks (VTODO), free/busy, the CalDAV scheduling inbox, and iTIP COUNTER/REFRESH.
- Flathub submission (the Phase 32 Flatpak manifest is ready for it), NNTP cancel.
- Plugin APIs left out of v1: `onBeforeSend`, `compose.send`, `messages.delete`.
- macOS and Windows notes: `docs/release/other-platforms.md` (written in Phase 32).

Agents can move an item out of the parking lot by following
[Changing the plan](foundations/01-rules-for-agents.md#9-changing-the-plan).
