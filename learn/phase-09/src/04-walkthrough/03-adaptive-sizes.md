# Adaptive sizes

**In one sentence:** how much to ask for at once is learned from how long
the last request took, exactly as Thunderbird's `AdjustChunkSize` does.

**Where it lives:** `crates/mrv-sync/src/folder_sync/adaptive_size.rs`

## The idea

`nsImapProtocol::AdjustChunkSize` (`TB/mailnews/imap/src/nsImapProtocol.cpp`)
times each body chunk. A chunk that came back within `mail.imap.chunk_fast`
(2 s) and was full grows the next one by `chunk_add` (8 KiB). One within
`chunk_ideal` (4 s) leaves it alone. A slower one snaps back to the start
size, or, already there, shrinks by `chunk_add` while that leaves more than
two steps. Thunderbird's start is `chunk_size`, 64 KiB.

We keep the rule and apply it twice: to body bytes in 9.7, and to the
number of UIDs in a header batch, starting at 500 and stepping by 250. A
fast connection to a local Dovecot climbs quickly; a slow link over
mobile data settles low rather than timing out.

## The code

**File:** `crates/mrv-sync/src/folder_sync/adaptive_size.rs`

```rust
{{#include ../../../../crates/mrv-sync/src/folder_sync/adaptive_size.rs:adaptive_size}}
```

**What it does:** `record` is the four-way decision from `AdjustChunkSize`;
`threshold` is Thunderbird's `min_chunk_size_threshold`, 1.5 × the chunk,
below which a body is fetched in one piece.
**Why it's written this way:** the "fast but short" case is deliberately a
no-op. Thunderbird learnt that `RFC822.SIZE` lies on some servers
(`test_imapChunks.js`), so a short reply must not be taken as a sign of
speed.

## Try it

```bash
cargo nextest run -p mrv-sync adaptive_size
```
