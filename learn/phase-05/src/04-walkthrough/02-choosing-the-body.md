# Choosing the body

**In one sentence:** `select_body` walks the part tree and picks the one part
the reader shows, HTML or plain text, with the same rules Thunderbird's
libmime uses.

**Where it lives:** `crates/mrv-mime/src/parts/body_select.rs` · tests in
`crates/mrv-mime/tests/body_select.rs`

## The idea

Most mail carries its text more than once. A newsletter sends a plain-text
version and an HTML version side by side in a `multipart/alternative`; the
HTML version sits in a `multipart/related` next to the images it shows; and
the whole thing may sit in a `multipart/mixed` next to the attachments. The
reader needs exactly one of these parts.

Three container rules cover nearly all mail:

| Container | Rule | Thunderbird |
|---|---|---|
| `multipart/alternative` | the **last** part with the **highest** priority | `MimeMultipartAlternative_flush_children` |
| `multipart/related` | the part whose Content-ID is the `start` parameter, else the first | `MimeMultipartRelated_output_child_p` |
| any other multipart | the first part that holds a body | `BuildAttachmentList` treats later parts as attachments |

```rust,ignore
{{#include ../../../../crates/mrv-mime/src/parts/body_select.rs:select_body}}
```

## Priorities

RFC 2046 says to show the last alternative you can display. Thunderbird
bends that rule, and so do we. Plain text ranks *below* HTML, because some
senders put the parts in the wrong order and some virus scanners append a
plain-text copy. With the "prefer plain text" setting, plain text ranks above
everything and images can't be chosen at all.

The ranks, lowest first: undisplayable, image, unknown text, `text/plain`,
other multiparts and messages, HTML. With "prefer plain text", `text/plain`
moves to the top.

We make two changes. `text/calendar` and `text/rtf` count as undisplayable,
because the reader can't show them yet, so they never hide the plain-text
version. And when `start` names no part, we fall back to the first part.
Thunderbird shows nothing in that case.

## How we know it matches

The table test runs all 31 of Thunderbird's `mailnews/test/data/` messages
with and without "prefer plain text". `test_multipart_related_start.js` is
ported as two tests, including the case where the HTML root comes after the
image.
