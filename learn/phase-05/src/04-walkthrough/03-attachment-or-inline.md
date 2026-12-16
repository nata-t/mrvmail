# Attachment or inline

**In one sentence:** `attachment_list` decides which parts of a message are
attachments, using Thunderbird's two-step rule, and marks the images the HTML
body shows through `cid:` as inline so the list can hide them.

**Where it lives:** `crates/mrv-mime/src/parts/attachments.rs`,
`parts/cid_refs.rs` · tests in `crates/mrv-mime/tests/attachments.rs`

## The idea

MIME has no field that says "this is an attachment". `Content-Disposition:
attachment` exists, but many mailers leave it out, mark real attachments
`inline`, or mark inline images `attachment`. So every client guesses.
Thunderbird's guess is old, well tested and what users of this app expect, so
we copy it.

It works in two steps, both in `mailnews/mime/src/mimemoz2.cpp`:

1. **`BuildAttachmentList` picks candidates.** A part is a candidate when:
   - it isn't a body type (`text/plain`, `text/html`); or
   - it isn't the first part of its multipart, except among alternatives,
     which are all versions of the body; or
   - it has a filename, whatever its disposition.

   Multiparts are never listed themselves; their parts are checked instead.
2. **`NotifyEmittersOfAttachmentList` drops some candidates.** A candidate
   that isn't marked `attachment`, that the reader could show in place (text
   or an image) and that has no name of its own is shown, not listed.

```rust,ignore
{{#include ../../../../crates/mrv-mime/src/parts/attachments.rs:attachment_list}}
```

## Inline images

An HTML newsletter puts its images next to the HTML in a `multipart/related`
and points at them with `cid:` URLs. The images have filenames, so step 1
makes them candidates. They show up inside the body, though, so listing them
too would be noise.

`CidRefs::from_html` collects every `cid:` reference in the HTML body. A part
whose Content-ID is referenced is marked `is_inline`, and the attachment list
in the UI hides it. A part marked `Content-Disposition: attachment` stays
listed even when it's referenced: Apple Mail references real attachments
that way.

## Names

A part with no filename still needs a name for its chip and for "Save as…":

- an attached message gets its subject plus `.eml`, or `ForwardedMessage.eml`
  when it has none, as in Thunderbird;
- anything else gets `part-<number>.<extension>`, with the extension guessed
  from the type by `mime_guess`.

## How we know it matches

Seven Thunderbird tests are ported, including the eight disposition × type ×
name cases of `test_hidden_attachments.js`, the sizes of
`test_attachment_size.js`, and the Apple Mail and unreferenced-part messages
of `browser_unreferencedRelatedPart.js`.

## Computed once, at ingest

The message list needs a snippet and a paperclip for every row, and it can't
parse 100,000 bodies to draw a screen. So `body_summary` runs while a
message is imported, in the same parallel step that writes its blob. It
stores three things:

- the snippet: the first 200 characters of the body text, without quoted
  lines or the signature, with whitespace collapsed (from the plain-text
  alternative when there is one);
- one `attachments` row per part `attachment_list` returns, inline images
  included and flagged;
- `has_attachments`, true only when a part is listed, not just shown inline.

```rust,ignore
{{#include ../../../../crates/mrv-mailbox/src/ingest/body_summary.rs:body_summary}}
```

Messages imported before Phase 5 have no snippet. At start-up the core
queues one `body_summary_backfill` job if any stored message lacks one. The
job fills them 200 at a time, in the background, behind any import.

```rust,ignore
{{#include ../../../../crates/mrv-mailbox/src/ingest/backfill.rs:summarize_missing}}
```
