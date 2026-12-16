# Thunderbird inspiration

Paths are relative to the Thunderbird source tree. Each section says what we
copy, what we simplify and what we skip. Sections are completed as each
topic's code lands.

## Part numbers (`mailnews/mime/jsmime/jsmime.mjs`)

- The "Part numbering" comment above `JsMIMEmimeparser` defines the scheme:
  `""` for the outermost message, `1`, `1.2` for multipart sections
  (`_whenMultipart` appends `.` and a counter starting at 1), and `$` for the
  body of a `message/rfc822`, `message/global` or `message/news` part
  (`_startBody` sets `_subPartNum = partNum + "$"`).
- Prologue and epilogue text of a multipart has no number.
- A `multipart/digest` child without a Content-Type defaults to
  `message/rfc822`.
- Nesting stops at 64 levels: `MAX_NESTING_DEPTH` in jsmime and
  `kMaxAcceptedMimePartDepth` in libmime's `mimei.cpp`. Deeper parts drain
  the input without being decoded.

**Copy:** the numbering exactly, the 64-level cap, and `message/news` read as
a message (libmime's `mimei.cpp` maps both `rfc822` and `news` to
`mimeMessageClass`). **Simplify:** we number a finished parse from
`mail-parser` instead of streaming. **Skip:** `pruneat` and the other
streaming options; the reader asks for a part by number after parsing.

Ported tests: `test_mime_tree.js` (the "Simple", "Body", "Nested messages" and
"Torture" part numbers on jsmime's data files) and `test_mime_recursion.js`
(50 levels decode; 1,000 levels stop at the cap), in
`crates/mrv-mime/tests/mime_tree.rs`.
