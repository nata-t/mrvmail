# Bodies on demand

**In one sentence:** opening a message fetches its body in adaptive
chunks; a message too large to keep whole is stored in part, and its
attachments are fetched one by one when asked for.

**Where it lives:** `crates/mrv-imap/src/messages/fetch_body.rs` ·
`crates/mrv-imap/src/messages/fetch_part.rs` · `crates/mrv-sync/src/bodies/` ·
`crates/mrv-core/src/content/serve.rs` · `apps/desktop/src/features/reader/body-state/`

## The idea

Thunderbird downloads a body in chunks (`nsImapProtocol::FetchTryChunking`),
`BODY.PEEK[]<offset.size>` after `BODY.PEEK[]<offset.size>`, growing or
shrinking the size with `AdjustChunkSize`. Three of its tests shaped ours.
`test_imapChunks.js`: some servers report a wrong `RFC822.SIZE`, so the end
of a message is a chunk that comes back shorter than asked, never the
announced size. `test_chunkLastLF.js`: a chunk boundary between a CR and an
LF must not lose or add a byte. `test_imapTruncatedOfflineBody.js`: a
connection that dies in the middle of a literal must not leave a truncated
body marked as complete; here the fetch fails and nothing is written.

The body service decides what to store. A message up to
`sync.full_fetch_max_kb` (2 MiB by default) is fetched whole, its snippet
and attachment rows computed as at import. A larger one is stored as a
prefix of that size with `body_state = Partial`; its attachment list comes
from `BODYSTRUCTURE` through the same Phase 5 rules, so the list is complete
although the bytes aren't. Opening or saving an attachment that lies beyond
the prefix fetches that one part (`BINARY.PEEK[n]` when the server has
BINARY, else the part's MIME headers and body, decoded here) and caches it
next to opened attachments.

The reader asks for a body through `mrv://`, and the content service waits
up to 30 s for the fetch. The webview learns from the detail whether the
body is stored (`info.body`), shows "Downloading the message" meanwhile,
and offers Retry when the frame never renders because the server couldn't
be reached.

## The code

**File:** `crates/mrv-imap/src/messages/fetch_body.rs`

```rust
{{#include ../../../../crates/mrv-imap/src/messages/fetch_body.rs:fetch_message}}
```

**File:** `crates/mrv-imap/src/messages/fetch_part.rs`

```rust
{{#include ../../../../crates/mrv-imap/src/messages/fetch_part.rs:fetch_part}}
```

**File:** `crates/mrv-sync/src/bodies/body_service.rs`

```rust
{{#include ../../../../crates/mrv-sync/src/bodies/body_service.rs:ensure_body}}
```

```rust
{{#include ../../../../crates/mrv-sync/src/bodies/body_service.rs:fetch_part}}
```

**What it does:** the decision between whole and partial, the blob write
and the `message_body_ready` event; and the part fetch through the cache.
**Why it's written this way:** the interactive counter is what lets the
prefetch job (9.8) step aside while someone is reading, as
`nsAutoSyncManager::Pause` does.

**File:** `crates/mrv-core/src/attachments.rs`

```rust
{{#include ../../../../crates/mrv-core/src/attachments.rs:attachment_or_fetch}}
```

**File:** `apps/desktop/src/features/reader/body-state/body-unavailable.tsx`

```tsx
{{#include ../../../../apps/desktop/src/features/reader/body-state/body-unavailable.tsx:body_unavailable}}
```

**What it does:** the offline drawing from the library (U2) in the body
column, with Retry. The loading state next to it is the document-body
skeleton the reader used since Phase 5.

## Try it

```bash
cargo nextest run -p mrv-imap fetch_body
cargo nextest run -p mrv-sync body_service
pnpm -C apps/desktop exec vitest run src/features/reader/body-state
```
