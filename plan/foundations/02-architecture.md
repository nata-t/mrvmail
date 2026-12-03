# Architecture

mrvmail has two halves:

- **`mrv-core`**: a set of Rust crates that does all the mail work. It has no UI, and
  it doesn't know about Tauri.
- **The desktop app**: React inside Tauri. It shows data and sends commands to the
  core.

## The big picture

```
┌──────────────────────────── apps/desktop ────────────────────────────┐
│  React UI (src/)                                                      │
│   features/*  ──►  shared/core-client  ──►  Transport                │
│                         ▲  events               │                     │
│                         │                       ▼                     │
│                 TauriTransport (desktop)   MockTransport (browser,    │
│                         │                   tests, design preview)    │
├─────────────────────────┼─────────────────────────────────────────────┤
│  src-tauri (thin glue)  ▼                                             │
│   features/*/commands.rs → calls mrv-core API                         │
│   events.rs → forwards CoreEvent to the webview                       │
│   protocol.rs → serves mrv://message/<id>/... (bodies, attachments)   │
└─────────────────────────┬─────────────────────────────────────────────┘
                          ▼
┌───────────────────────── crates/ (mrv-core) ─────────────────────────┐
│ mrv-core (facade: Core, config, event bus, wiring)                    │
│   ├─ mrv-mailbox  folders, messages, threads, live views              │
│   ├─ mrv-accounts accounts, identities, autoconfig, credentials, OAuth│
│   ├─ mrv-sync     sync engine, pending ops, per-account supervisors   │
│   │    ├─ mrv-imap · mrv-smtp · mrv-pop3 · mrv-exchange · mrv-nntp/feeds│
│   ├─ mrv-search   text extraction, FTS5, query language               │
│   ├─ mrv-compose · mrv-filters · mrv-junk · mrv-contacts · mrv-calendar│
│   ├─ mrv-crypto · mrv-plugins                                         │
│   ├─ mrv-ai       provider traits, chunking, embeddings (later phases)│
│   ├─ mrv-jobs     durable background job queue                        │
│   ├─ mrv-mime     parse, sanitize, build                              │
│   ├─ mrv-store    SQLite, migrations, repositories, blob store        │
│   └─ mrv-types    ids, flags, addresses, shared error kinds           │
│ mrv-net (TLS, DNS, HTTP client)  ·  mrv-testkit  ·  mrv-cli  ·  mrv-bench │
└───────────────────────────────────────────────────────────────────────┘
```

## Core principles

1. **Local-first.**
   - The UI only ever reads from the local database.
   - The network fills that database in the background.
   - Every user action changes the database first, then reaches the server later
     through the pending-ops queue.
   - This is Thunderbird's offline model (`TB/mailnews/imap/src/nsImapOfflineSync.cpp`)
     turned into the default path.
2. **One database for everything.** This follows Thunderbird's new Panorama
   design (`TB/mailnews/db/panorama/`), not the old one-`.msf`-per-folder design.
3. **The core is headless.**
   - Everything works from `mrv-cli` and from tests, without a window.
   - Tauri is a thin shell. There is no business logic in `src-tauri`.
4. **The UI never receives big lists.**
   - The UI asks for a *window* of rows (`offset`, `limit`) from a *live view*.
   - The core keeps the sort, threading and filter state, like Panorama's
     `LiveView` (`TB/mailnews/db/panorama/src/LiveView.cpp`).
5. **Message bodies never go through JSON IPC.** They are served by the
   `mrv://` URI scheme, already sanitized.
6. **Every long task is a job.**
   - Indexing, body prefetch, embeddings and imports are rows in the `jobs`
     table, so they survive restarts and report progress.
7. **Protocol adapters are swappable.** The sync engine talks to a `MailBackend`
   trait. IMAP, POP3, EWS, Graph and NNTP each implement it.

## Crates (mrv-core)

Each crate is created in the phase that first needs it. The table is the target
shape.

| Crate | Owns | Created in |
|---|---|---|
| `mrv-types` | IDs (`AccountId`, `FolderId`, `MessageId`), flag bitsets, `EmailAddress`, view types (`ViewSpec`, `ViewOptions`), server types (`Protocol`, `Security`, `AuthMethod`, `RemoteFolder`, `UidSet`), typed settings structs (from 28.1) | 1.3 |
| `mrv-store` | SQLite connection (writer actor `WriterHandle` + read pool), migrations, repositories in `src/repos/<domain>/`, blob store | 1.3 (empty DB), 4.1 |
| `mrv-core` | `Core` facade, `CoreConfig`, `CoreEvent` bus, startup scheduling (`src/startup/`, 30), Rust-side strings (`src/l10n/`, 31), service wiring | 1.3 |
| `mrv-cli` | `mrv` binary: `info`, `import`, `sync`, `search`, `corpus generate`, `dev serve-*` fake servers, `calendar events` | 1.3 |
| `mrv-testkit` | Fake servers (IMAP, SMTP, POP3, NNTP, EWS, Graph, CardDAV, CalDAV, OAuth), fault injection, `transcript.rs`, fixtures, eval fixtures | 1.3 (fixtures), 6 (auth-only fake), 8.1a (fake IMAP core) |
| `mrv-mime` | `mail-parser` wrappers, part tree, attachment rules, HTML sanitizing (ammonia), `mail-builder` wrappers, `security/` hooks (`SecurityUnwrapper`, `SecurityWrapper`) | 4.3 |
| `mrv-mailbox` | Folder tree, ingest (`prepare_message`, `IngestBatch`), threading (JWZ), live views, tags | 4.4 |
| `mrv-import` | mbox, eml, maildir, Thunderbird Local Folders; Thunderbird profile import (Mork reader, `prefs.js`) | 4.4, 29 |
| `mrv-jobs` | Durable job queue, workers, progress events | 4.7 |
| `mrv-bench` | Criterion benchmarks and the benchmark report generator | 4.9 |
| `mrv-net` | TLS (rustls), DNS (hickory, `dns/srv.rs`, `dns/txt.rs`), HTTP (reqwest), SASL encoders (`sasl/`), WebDAV client (`dav/`, 22) | 6.3 |
| `mrv-accounts` | Accounts and identities, autoconfig, server guessing, credentials (keyring), OAuth2 (`TokenManager`), the `BrowserOpener` trait | 6.1 |
| `mrv-imap` | IMAP client, connection pool, capabilities, folder and message operations | 8 |
| `mrv-smtp` | SMTP client only (lettre). The send queue lives in `mrv-sync` | 13 |
| `mrv-search` | Text extraction, FTS5, query language, `Retriever` trait, `fuse_rrf` | 15 |
| `mrv-sync` | Sync engine, `MailBackend` trait, backends in `src/<kind>_backend/` (e.g. `imap_backend/`, `pop3_backend/`), account supervisors, `pending_ops` replay, post-ingest stage, outbox and send worker (`src/outbox/`, `src/send/`, `OutgoingTransport`), Gmail logic (`src/gmail/`) | 8.6 |
| `mrv-compose` | `ComposeService`: compose model, identities, reply rules, quoting, drafts, send checks, MDN | 13 |
| `mrv-filters` | Filter model, matching, actions, `IncomingFilterRunner` | 16 |
| `mrv-junk` | Bayesian classifier | 17 |
| `mrv-pop3` | POP3 client (the backend adapter lives in `mrv-sync`) | 20 |
| `mrv-exchange` | EWS and Graph clients (`ews` crate, vendored `ms_graph_tb`) | 21 |
| `mrv-contacts` | vCard contacts, CardDAV | 22 |
| `mrv-calendar` | iCalendar, iTIP, CalDAV | 23 |
| `mrv-crypto` | OpenPGP, S/MIME | 25 |
| `mrv-nntp`, `mrv-feeds` | NNTP and feed clients | 33 |
| `mrv-plugins` | Plugin manifests, permissions, the host side of the plugin API | 34 |
| `mrv-ai` | Provider traits and chunker (15.8); providers, `AiGateway`, policy engine, `VectorRetriever` (35) | 15.8, 35 |

**Dependency direction.** A crate may only depend on crates in earlier layers:

```
1  mrv-types
2  mrv-store
3  mrv-mime
4  mrv-mailbox → mrv-jobs → mrv-search
5  mrv-net → mrv-accounts
6  protocol clients: mrv-imap, mrv-smtp, mrv-pop3, mrv-exchange, mrv-nntp, mrv-feeds
7  mrv-sync (uses 1–6; implements mrv-search's RemoteSearcher)
8  mrv-compose, mrv-filters, mrv-junk, mrv-contacts, mrv-calendar, mrv-crypto, mrv-ai
9  mrv-plugins
10 mrv-core (facade) → mrv-cli, apps/desktop/src-tauri
```

Within a layer, the only dependencies allowed are the ones each phase names, for
example `mrv-ai → mrv-search`. Never add a cycle.

**Protocol clients don't depend on `mrv-store`.** They speak protocol and return
plain types, and `mrv-sync` writes the results to the store. That keeps protocol
code testable against fake servers alone.

## The `Core` facade

```rust
// crates/mrv-core/src/core.rs (shape, not final code)
pub struct Core { /* services, event bus, job runner */ }

impl Core {
    pub async fn open(config: CoreConfig) -> Result<Core, CoreError>;
    pub fn events(&self) -> broadcast::Receiver<CoreEvent>;
    pub fn info(&self) -> CoreInfo;                // phase 1
    pub fn mailbox(&self) -> &MailboxService;      // phase 4
    pub fn accounts(&self) -> &AccountService;     // phase 6
    pub fn sync(&self) -> &SyncService;            // phase 9
    pub fn compose(&self) -> &ComposeService;      // phase 13
    pub fn search(&self) -> &SearchService;        // phase 15
    pub fn ai(&self) -> &AiService;                // phase 35 (all provider calls go through AiGateway)
    pub async fn shutdown(self) -> Result<(), CoreError>;
}
```

- **Services group commands by domain.** Each service method is one command, for
  example `mailbox.open_view(ViewSpec) -> ViewHandle` or
  `mailbox.view_window(ViewHandle, Range) -> Vec<MessageRow>`.
- **`CoreEvent`** is one enum with variants by domain. Each phase file names
  the variants it adds:

| Domain | Variants |
|---|---|
| App | `Started`, `SettingChanged` |
| Mailbox | `MessagesIngested { ids }`, `MessagesChanged { view_ids }`, `MessagesRemoved`, `MessageBodyReady`, `FolderCountsChanged`, `FolderTreeChanged`, `RemoteContentChanged`, `JunkStatusChanged { message_ids }` |
| Jobs | `JobProgress { job_id, kind, done, total }`, `JobFinished` |
| Accounts and sync | `AccountsChanged`, `AccountSetupProgress`, `AccountStatusChanged`, `AccountNeedsAuth { account }`, `SyncProgress { account, stage, done, total }`, `MessageSent` |
| People and calendar | `ContactsChanged`, `CalendarChanged`, `CalendarConflict`, `ReminderDue` |

## Concurrency model

- **One tokio runtime**, owned by `Core`.
- **Database:**
  - One **writer actor** owns the only write connection. Writes are sent as
    messages, and batches run in one transaction.
  - A **read pool** (WAL mode) of 4 connections serves queries.
  - This avoids `SQLITE_BUSY` and keeps writes ordered, the same reasoning as
    Panorama's single connection.
- **One `AccountSupervisor` per account** (in `mrv-sync`). It owns that
  account's connection pool, its IDLE loop and its op-replay loop. Supervisors
  restart with backoff when they fail.
- **Job runner** (`mrv-jobs`): N workers, with N = CPU count − 1 and a minimum
  of 1. It claims jobs by priority, and a job left running when the app quit
  goes back to "queued" on startup.

## Frontend and IPC

- **Generated types.** `tauri-specta` generates TypeScript types and command
  functions from Rust into
  `apps/desktop/src/shared/core-client/bindings.ts`, which is generated and never
  edited by hand.
- **`core-client`** wraps those bindings behind a `Transport` interface:
  - `TauriTransport` is used in the desktop app.
  - `MockTransport` uses fixtures and is used in browser mode (`pnpm dev:web`),
    Vitest, Playwright and the Design Preview.
- **Server data** goes through TanStack Query.
  - Query keys are built per feature (`messageListKeys.window(viewId, range)`).
  - `CoreEvent`s invalidate or patch the matching queries.
- **UI state** (tabs, panes, selection) lives in feature-local Zustand stores.
  Tabs are saved to the core through `settings.set("ui.tabs", …)`.
- **Bodies and attachments** load through `mrv://message/<id>/body`,
  `mrv://message/<id>/part/<partId>` and `mrv://attachment/<id>`. On Linux,
  Tauri serves custom schemes as `mrv://localhost/<path>`, so the frontend always
  builds these URLs with the `content-url.ts` helper (Phase 5).
- **Files the user picks** reach commands as a `PathGrantId` from the file
  dialog, never as a raw path (Phase 27.2.4).

## Where data lives on disk

```
~/.local/share/app.mrvmail.desktop/  (Tauri app_data_dir = $XDG_DATA_HOME/<identifier>; overridable with MRV_DATA_DIR)
  mrvmail.sqlite (+ -wal, -shm)     the single database
  blobs/ab/cd/<blake3>.eml.zst      raw messages, compressed, named by content hash
  attachments-cache/                decoded attachments opened by the user (pruned)
  logs/mrvmail.log                  rotating tracing logs
```

Secrets never go into the database. Passwords and OAuth refresh tokens go
in the system keychain through the `keyring` crate. The database stores only a
`credential_ref` string.

## Security boundaries

- **The webview has no direct file system or network access.** Tauri
  capabilities allow only our commands and the `mrv://` scheme.
- **HTML email is sanitized in Rust** (`ammonia`, Phase 5.2) and shown in a
  sandboxed iframe with an opaque origin (decision 0010):
  - `sandbox="allow-scripts allow-popups allow-popups-to-escape-sandbox"`, and
    never `allow-same-origin`, so the frame can't reach the app.
  - Ammonia strips every script from the message, and a strict CSP blocks the
    rest. The only script that runs is one CSP-hashed height reporter that
    `postMessage`s the content height to the app.
  - Remote content is blocked until the user allows it. This follows
    `TB/mailnews/base/src/nsMsgContentPolicy.cpp`.
- **Links open in the system browser** after phishing checks (Phase 27).

## AI-ready from the start

The hooks that later AI phases depend on are described in
[09-ai-readiness.md](09-ai-readiness.md), along with the phase that adds each one.
