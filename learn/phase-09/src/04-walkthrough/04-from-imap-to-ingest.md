# From IMAP to ingest

**In one sentence:** what the server said about a message becomes the same
`PreparedMessage` an import makes, so threading, flags and the list row
come out the same way.

**Where it lives:** `crates/mrv-imap/src/messages/flags.rs` ·
`crates/mrv-imap/src/messages/structure.rs` ·
`crates/mrv-sync/src/folder_sync/header_mapping.rs`

## The idea

Thunderbird maps IMAP flags to its message flags in
`nsImapMailFolder::NotifyMessageFlags`: `\Seen` is Read, `\Answered`
Replied, `\Flagged` Marked, `\Deleted` IMAPDeleted, and the two keywords
`$Forwarded` and `$MDNSent` have bits of their own. Every other keyword is
a tag. We copy that table, comparing keywords without case as RFC 9051
asks.

The header fields come back in two shapes: `ENVELOPE`, already split into
fields by the server, and the raw `HEADER.FIELDS` literal. Rather than
teach the ingest code a second input, the envelope is printed back into
header lines (encoded words untouched) and joined with the literal, and
the Phase 4 parser does what it does for any message: RFC 2047 decoding,
`References`, priority, the reply-prefix strip. `INTERNALDATE` stands in
for the `Received` header Thunderbird falls back to when `Date` is missing
(`test_missingDateUsesReceived.js`).

`has_attachments` is decided from `BODYSTRUCTURE` with the Phase 5 rules
(`attachment_list`), so the paperclip in the list is right before the body
is downloaded.

## The code

**File:** `crates/mrv-imap/src/messages/flags.rs`

```rust
{{#include ../../../../crates/mrv-imap/src/messages/flags.rs:flags_from_imap}}
```

**File:** `crates/mrv-imap/src/messages/structure.rs`

```rust
{{#include ../../../../crates/mrv-imap/src/messages/structure.rs:body_part}}
```

**What it does:** the MIME tree with IMAP part numbers, which `BODY[<n>]`
fetches use later.
**Why it's written this way:** an embedded `message/rfc822` numbers its
parts under its own number (RFC 9051 §6.4.5), and getting that right here
means 9.7's part fetch can trust the IDs.

**File:** `crates/mrv-sync/src/folder_sync/header_mapping.rs`

```rust
{{#include ../../../../crates/mrv-sync/src/folder_sync/header_mapping.rs:to_prepared}}
```

**What it does:** builds the `HeaderOnlyMessage` and hands it to
`PreparedMessage::from_headers`, then overrides `has_attachments` from the
structure.

## Try it

```bash
cargo nextest run -p mrv-imap flags
cargo nextest run -p mrv-sync header_mapping
```
