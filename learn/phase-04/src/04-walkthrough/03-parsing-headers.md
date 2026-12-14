# Parsing headers

**In one sentence:** `parse_headers` reads the fields the database stores from a
message's header block, applies Thunderbird's rules for which header wins, and
decodes every value to normalized UTF-8.

**Where it lives:** `crates/mrv-mime/src/headers/` · decision 0016

## The idea

A message list needs about fifteen fields per message: sender, recipients,
subject, date, IDs for threading, flags. Mail software has written these in
every possible way for thirty years, so the rules for "which one counts" matter
as much as the parsing. Thunderbird's `ParseRawMailHeaders`
(`mailnews/base/src/MailHeaderParsing.cpp`) is the rule book we follow.

The work happens in three layers:

1. **Split** the header block into fields and undo folding.
2. **Pick** the fields that matter, with Thunderbird's precedence rules.
3. **Decode** each value once the message's charset is known.

## Splitting

A header ends at the first empty line. A line that starts with a space or tab
continues the previous field. A line with no colon is damage, and is skipped
rather than failing the whole message:

```rust,ignore
{{#include ../../../../crates/mrv-mime/src/headers/raw.rs:split_fields}}
```

## Picking

`parse_headers` makes one pass over the fields, keeping raw bytes, because the
charset needed to decode them may come from a `Content-Type` further down:

```rust,ignore
{{#include ../../../../crates/mrv-mime/src/headers/parse.rs:parse_headers}}
```

The rules, all from `ParseRawMailHeaders`:

| Field | Rule |
|---|---|
| Sender | `From` always wins; `Sender` only fills in when there is no `From` |
| To, Cc, Bcc | Every occurrence counts; they are joined with commas |
| Recipients | `To`, else the Cc list, else the first newsgroup |
| Message-ID | The first ID of the last `Message-ID` header |
| References | `References`; only if it's missing, the first ID of `In-Reply-To` |
| Date | `Date`, else the first `Received` header's date, else the import time |
| Priority | `Priority` and `X-Priority` mean the same thing |
| Attachments | A top-level `multipart/mixed` is a hint that there are some |

The result:

```rust,ignore
{{#include ../../../../crates/mrv-mime/src/headers/parsed.rs:parsed_headers}}
```

Two deliberate differences from Thunderbird:

- Thunderbird sets its attachment flag for `multipart/mixed` and then wipes it
  with `flags = 0` a few lines later. We keep the hint; Phase 5 replaces it
  with the real answer from the MIME tree.
- Thunderbird reads "Non-urgent" priority as High, because it checks for
  "Urgent" first. We check the longer word first.

## Decoding

Each value goes through three steps:

```rust,ignore
{{#include ../../../../crates/mrv-mime/src/headers/decode.rs:decode_value}}
```

**Raw bytes.** RFC 5322 says headers are ASCII, but plenty of software writes
raw 8-bit text. If the bytes are valid UTF-8 they are taken as UTF-8. Otherwise
the message's declared charset is tried; if there is none (or it's nonsense,
like `charset=undefined`), `chardetng` guesses. That's the detector Firefox
and Thunderbird use, so `Cr\xE8me` reads as "Crème" in all three.

**Encoded words.** `=?UTF-8?Q?Caf=C3=A9?=` is RFC 2047's way of putting any
charset into an ASCII header. Space between two encoded words is dropped, so a
long name split across two words joins up again. A word with an unknown
charset is left as written rather than turned into replacement characters:

```rust,ignore
{{#include ../../../../crates/mrv-mime/src/headers/rfc2047.rs:decode_encoded_words}}
```

**NFC.** "å" can be one code point or "a" plus a combining ring. They look the
same but compare differently, so search and sorting would treat them as two
names. Every stored string is normalized to the composed form (NFC).

## Subjects and reply prefixes

Threading and subject sorting both need the subject without its `Re:`. Thunderbird
strips prefixes with `StripSubjectReplyPrefixes`; the result becomes the
`subject_key` column, and whether anything was stripped sets the `HasRe` flag:

```rust,ignore
{{#include ../../../../crates/mrv-mime/src/subject/strip_re.rs:strip_reply_prefixes}}
```

The rules are narrower than they look:

- `Re` matches in any case, but a localized prefix (`AW`, `SV`) must match
  exactly, so `aw:` stays.
- `Re[2]:`, `Re(3):`, even `Re[]:` and a mismatched `Re[2):` all count; `Re[2`
  without the colon doesn't.
- A no-break space after the colon is kept, because Thunderbird only skips
  ASCII whitespace and `\v`.
- `Fwd:` is never stripped (an early project decision: forwards start their own
  thread unless their references say otherwise).

The subject wins over the stored flag: a message whose `X-Mozilla-Status`
says `HasRe` but whose subject has no prefix ends up without it.

## How it's tested

- `crates/mrv-mime/src/headers/parse_tests.rs`: one test per rule in the table
  above.
- `crates/mrv-mime/tests/message_ingestion.rs` ports Thunderbird's
  `testSender`, `testRecipients` and `testSubject`. That covers encoded and raw
  UTF-8, decomposed characters, raw Latin-1, Latin-2 and Baltic (ISO-8859-13)
  bytes with a declared charset, a guessed charset, and an address hidden
  inside an encoded word.
- `rfc2047_tests.rs` covers Q and B words, the space rule, and broken words
  left alone.
- `crates/mrv-mime/src/headers/message_ids_tests.rs` runs every case from
  Thunderbird's `test_references_parsing.js`, bare and malicious IDs included.
- `crates/mrv-mime/src/subject/strip_re_tests.rs` runs the tables from
  `TestStripSubjectReplyPrefixes.cpp` and `test_subject.js`, including the
  rows where the subject overrides the stored `HasRe` bit.
