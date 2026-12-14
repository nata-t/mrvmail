# Reading mbox

**In one sentence:** `MboxReader` splits an mbox file back into the messages
that went into it, telling real separators from body lines that only look like
them.

**Where it lives:** `crates/mrv-import/src/mbox/`

## The idea

An mbox file is every message of a folder written one after another, each
introduced by a line starting `From ` (with a space, unlike the `From:` header).
It is the oldest mail storage format still in use, and Thunderbird's Local
Folders are mbox files.

The format has no length fields and no escaping rule everyone agrees on. A
message body can contain a line starting `From `, and depending on which
program wrote the file it may or may not have been escaped as `>From `. So the
reader needs judgment, not just a split.

Thunderbird's `MboxParser` (`mailnews/base/src/MboxMsgInputStream.cpp`) has
been tuned on real files for years, so we port its rules rather than invent
our own.

## Telling a separator from a body line

A `From ` line only starts a new message when the next two lines look like
header fields (`Name: value`). Folded continuation lines between them are
skipped. If the file ends before two headers have been seen, the line gets the
benefit of the doubt, so a truncated last message still comes out:

```rust,ignore
{{#include ../../../../crates/mrv-import/src/mbox/from_line.rs:is_really_from_line}}
```

So `From here\r\nBut: it's not really.\r\nThe last line\r\n` inside a body stays
in the body: only one line after it looks like a header.

## Unescaping

Writers that follow the "mboxrd" convention add one `>` to any body line that
matches `>*From `. Reading removes exactly one, at any depth, so `>>From `
becomes `>From ` and a quoted reply survives the round trip:

```rust,ignore
{{#include ../../../../crates/mrv-import/src/mbox/unescape.rs:unescape}}
```

## The body loop

Headers are copied as they are, up to the blank line. After that each body
line is either unescaped, copied, or recognized as the end of the message.
Two blank lines belong to the mbox rather than the message: the one before a
separator, and a single blank line at the very end of the file:

```rust,ignore
{{#include ../../../../crates/mrv-import/src/mbox/reader.rs:read_body}}
```

When the reader meets a separator without a blank line before it, it puts the
line back so the next message starts with it. A file that doesn't start with
`From ` at all is `ImportError::MboxMalformed`; an empty file is simply zero
messages, which Thunderbird's own test helper also special-cases.

## How it's tested

`crates/mrv-import/tests/mbox_read.rs` ports all six tests from Thunderbird's
`TestMsgMboxRead.cpp`. Its 24 cases come from `MboxTestData.cpp`, converted
mechanically into `tests/fixtures/mbox_cases.json`, and every case is read with
buffer sizes of 1, 3 and 4096 bytes to catch bugs at buffer edges:

- **Basics:** simple messages, trailing blank lines, `>From` quoting, a body
  that looks like a new message, many false alarms, folded headers.
- **Odd cases:** an empty file, a lone `From `, truncated headers, a body with
  no final line break, a file ending in the middle of `>>>>` quoting.
- **Ambiguities:** a separator with no blank line before it, and unquoted
  `From ` lines that must not split a message.
- **Long messages and 2,000-character lines**, and the missing-`From` error.

Run against a real 400 MB Thunderbird IMAP cache, the reader found exactly as
many messages as there are `From - ` separator lines, at about a gigabyte a
second.
