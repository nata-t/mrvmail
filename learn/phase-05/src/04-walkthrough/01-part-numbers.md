# Part numbers

**In one sentence:** `build_part_tree` turns a parsed message into a tree of
MIME parts, each with a `PartId` that numbers it the way Thunderbird's jsmime
does, so `1$.2` always means "the second section of the message attached as
part 1".

**Where it lives:** `crates/mrv-mime/src/parts/` · tests in
`crates/mrv-mime/tests/mime_tree.rs`

## The idea

A message is a tree. A `multipart/mixed` holds a body and attachments, a
`multipart/alternative` holds the same text as plain text and as HTML, and a
forwarded message (`message/rfc822`) holds a whole second message with its
own tree. The reader has to point at one node of that tree: "show this body",
"save this attachment", "load this inline image". It needs a name for every
node that stays the same each time the message is parsed.

IMAP already has such names (RFC 3501 section numbers), and Thunderbird's
jsmime parser extends them. Its rules, from the comment above
`JsMIMEmimeparser` in `mailnews/mime/jsmime/jsmime.mjs`:

- the outermost message is the empty string `""`;
- the sections of a multipart are numbered from 1, joined with `.`;
- the body of a `message/rfc822` part is the part's number plus `$`. IMAP has
  no name for this node, and jsmime needs one.

So in a message whose second section is a forwarded message with two
sections of its own, the forwarded message is `2`, its body is `2$`, and the
body's sections are `2$.1` and `2$.2`.

## `PartId`

The number is a string with three operations: the root, a child, and the
body of a message part.

```rust,ignore
{{#include ../../../../crates/mrv-mime/src/parts/part_id.rs:part_id}}
```

`PartId::parse` accepts only strings these operations can build. The
`mrv://` routes in 5.3 read part numbers from URLs, so `../x` must never
reach the store as a part number.

## Building the tree

`mail-parser` has already split the message. `build_part_tree` walks its
parts and numbers them on the way down. A multipart's children get
`child(1)`, `child(2)` and so on, and a nested message gets one child, its
root part, numbered `rfc822_body()`:

```rust,ignore
{{#include ../../../../crates/mrv-mime/src/parts/tree.rs:build_part_tree}}
```

Two details come from Thunderbird rather than from `mail-parser`:

- **Depth.** Hostile mail can nest thousands of levels to exhaust the
  stack. Both of Thunderbird's parsers stop building containers at 64 levels
  (`kMaxAcceptedMimePartDepth` in `mimei.cpp`, `MAX_NESTING_DEPTH` in
  jsmime), and so does the tree (`MAX_PART_DEPTH`). The ported
  `test_mime_recursion.js` checks both sides: 50 levels still reach the inner
  text, and 1,000 levels stop at the cap.
- **`message/news`.** libmime reads it as a message, like `message/rfc822`.
  `mail-parser` leaves it a leaf, so the tree parses its decoded body itself
  and numbers it `$` too.

## How we know it matches

`mime_tree.rs` runs jsmime's own test messages, copied unchanged to
`mrv-testkit/fixtures/jsmime/`, and expects jsmime's numbers. The largest is
`mime-torture`, a 1.8 MB message of forwarded messages inside forwarded
messages, whose deepest part is `12$.3$.4$`. Every one of its 30 body parts
gets the number jsmime gives it.
