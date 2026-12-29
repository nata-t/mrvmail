# Decision records

Short records of choices that are hard to change later. One file per decision:
`NNNN-<slug>.md`, numbered in order. Never delete a record. If a decision
changes, write a new record that supersedes the old one, and mark the old one
"Superseded by NNNN".

## Template

```md
# NNNN: <Decision title>

- Status: Proposed | Accepted | Superseded by NNNN
- Date: YYYY-MM-DD
- Phase: N.x

## Context
<What problem, what constraints. Link TB files or RFCs.>

## Options
1. <Option>: pros / cons
2. <Option>: pros / cons

## Decision
<What we chose.>

## Consequences
<What gets easier, what gets harder, what to revisit and when.>
```

## Log

Records 0001–0008 were decided while writing the plan, and Phase 1.1 writes them
out in full. Each later record is written in the phase step listed. "User" means
the user has to choose before that step can be done.

| # | Decision | Phase | Status |
|---|---|---|---|
| 0001 | Rust core + Tauri 2 + React/TS, built on open protocols (not on top of Thunderbird) | plan | Accepted |
| 0002 | Toolchain versions | 1.1 | Accepted |
| 0003 | One SQLite database (Panorama-style) + content-addressed blob store | plan | Accepted |
| 0004 | shadcn/ui as the required component base, customized to Notion Mail references | plan | Accepted |
| 0005 | mdBook for learning sites | plan | Accepted |
| 0006 | Local-first: UI reads only the local DB; writes go through `pending_ops` | plan | Accepted |
| 0007 | `tauri-specta` for generated IPC types | plan | Accepted |
| 0008 | Linux first; macOS and Windows later | plan | Accepted |
| 0009 | IMAP library (`imap-codec`/`imap-next` vs `async-imap`) | 8.1 | Accepted |
| 0010 | HTML sanitizer (ammonia) and opaque-origin sandboxed frame with a hashed height script | 5.2 | Accepted |
| 0011 | Project license: MPL-2.0 | 1 | Accepted |
| 0012 | UI font = Inter, mono = JetBrains Mono | 2.2 | Accepted |
| 0013 | Icon set = Notion Icons (U1); illustrations = Notion/Office/Ecommerce Club; license and shipping rights | 2.2 | Accepted |
| 0014 | Tab drag and drop (`@dnd-kit/sortable`) | 3.5 | Accepted |
| 0015 | Store writer actor and read pool | 4.1 | Accepted |
| 0016 | MIME and charset libraries | 4.3 | Accepted |
| 0017 | Threading: JWZ in Thunderbird's lookup order | 4.5 | Accepted |
| 0018 | Live-view windowing with an in-memory key list | 4.6 | Accepted |
| 0019 | Remote-content permissions table | 5.5 | Accepted |
| 0020 | Credential storage (keyring, no plaintext fallback) | 6.2 | Accepted |
| 0021 | Network stack (reqwest, rustls, hickory, psl) | 6.3 | Accepted |
| 0022 | Autoconfig privacy (Thunderbird ISPDB, provider autoconfig hosts) | 6.3 | Accepted |
| 0023 | OAuth app registration and verification level | 7.1 | Accepted |
| 0024 | OAuth implementation | 7.2 | Accepted |
| 0025 | Self-signed certificates: per-server pinning | 6.4 | Accepted |
| 0026 | Folder reconciliation: the server is the source of truth | 8.6 | Accepted |
| 0027 | Sync strategy order; CONDSTORE/QRESYNC on by default | 9.1 | Accepted |
| 0028 | Prefetch default limits | 9.8 | Accepted |
| 0029 | Light muted text darkened to `#706f6c` for WCAG AA contrast | 2.6 | Accepted |
| 0030 | Network status source | 10 | To write |
| 0031 | Notifications and tray | 10 | To write |
| 0032 | Pending-op model | 11 | To write |
| 0033 | Undo model | 11 | To write |
| 0034 | View query model | 12 | To write |
| 0035 | MIME building on `mail-builder` | 13 | To write |
| 0036 | SMTP client on `lettre` | 13 | To write |
| 0037 | Composer editor (TipTap) | 13 | To write |
| 0038 | Drafts, templates and snippets storage | 14 | To write |
| 0039 | Undo send and scheduled send | 14 | Accepted |
| 0040 | HTML-to-text extraction | 15 | To write |
| 0041 | FTS5 schema | 15 | To write |
| 0042 | CJK and substring search | 15 | To write |
| 0043 | Search query language | 15 | To write |
| 0044 | Chunking | 15 | To write |
| 0045 | Filter storage and pipeline order | 16 | To write |
| 0046 | Junk model and defaults (threshold, auto-move) | 17 | User |
| 0047 | Folder operations | 18 | To write |
| 0048 | Tag management (deleting a tag removes server keywords) | 18 | User |
| 0049 | Blob GC and compaction | 18 | To write |
| 0050 | Gmail label model | 19 | To write |
| 0051 | Our own POP3 client | 20 | To write |
| 0052 | Vendoring `ms_graph_tb` | 21 | User (MPL) |
| 0053 | Exchange protocols: Graph for Microsoft 365, EWS for on-premises | 21 | User |
| 0054 | vCard crate | 22 | Spike |
| 0055 | iCalendar crate | 23 | Spike |
| 0056 | Calendar storage | 23 | To write |
| 0057 | Recurrence engine | 24 | To write |
| 0058 | Shared WebDAV client | 22 | To write |
| 0059 | IMAP throttle policy for Microsoft hosts | 19 | To write |
| 0060 | OpenPGP library (Sequoia, LGPL, vs rPGP) | 25 | User |
| 0061 | OpenPGP secret-key protection | 25 | To write |
| 0062 | Decrypted content handling | 25 | User |
| 0063 | S/MIME library | 26 | To write |
| 0064 | S/MIME trust store | 26 | User |
| 0065 | Fuzzing setup (nightly toolchain in CI) | 27 | User |
| 0066 | Tracker list source and license | 27 | User |
| 0067 | Typed settings schema | 28 | To write |
| 0068 | Shortcut customization | 28 | To write |
| 0069 | Thunderbird import scope (no passwords or secret keys) | 29 | To write |
| 0070 | UI benchmark harness (WebdriverIO, rAF sampler) | 30 | To write |
| 0071 | i18n framework | 31 | To write |
| 0072 | Linux package formats | 32 | To write |
| 0073 | Update hosting and channels | 32 | User |
| 0074 | Crash and log reports (local only by default) | 32 | User |
| 0075 | NNTP client | 33 | To write |
| 0076 | Feeds (`feed-rs`, items as messages) | 33 | To write |
| 0077 | Plugin sandbox | 34 | To write |
| 0078 | Plugin API and permissions | 34 | To write |
| 0079 | Versioning and changelog | 32 | To write |
| 0080 | Vector store (sqlite-vec vs HNSW) | 35 | Spike |
| 0081 | AI provider APIs | 35 | User |
| 0082 | AI privacy defaults and redaction | 35 | User |
| 0083 | Embedding scope and default model | 35 | User |
| 0084 | Prompt versioning and summary cache | 36 | To write |
| 0085 | Daily digest schedule | 36 | User |
| 0086 | Compose AI behavior and defaults | 37 | User |
| 0087 | Hybrid ranking (weighted RRF) | 38 | To write |
| 0088 | AI evaluation harness | 38 | To write |
| 0089 | Chat guardrails | 39 | User |
| 0090 | Create a missing Trash folder on the server (Thunderbird's discovery rule) | 8.5 | Accepted |

Free numbers: none.
