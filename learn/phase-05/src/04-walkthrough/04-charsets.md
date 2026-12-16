# Charsets

**In one sentence:** `decode_text_part` turns the bytes of a text part into
a Rust `String`, picking the charset in Thunderbird's order: declared, then
the calendar default, then an HTML `<meta>`, then a guess.

**Where it lives:** `crates/mrv-mime/src/text/charset.rs`,
`text/html_meta.rs`; `parts/lookup.rs` finds a part's bytes · tests in
`crates/mrv-mime/tests/charset.rs`

## The idea

A text part is bytes plus, usually, a `charset` parameter saying how to read
them. "Usually" is the problem. Old mailers leave it out, some declare a
charset that isn't real, and some write labels only Windows knows (`cp932`).
Reading with the wrong charset turns "Grüße" into "GrÃ¼ÃŸe" or into boxes.

```rust,ignore
{{#include ../../../../crates/mrv-mime/src/text/charset.rs:decode_text_part}}
```

## The order

1. **Declared.** A `charset` that names a known encoding always wins. Labels
   follow the WHATWG list that browsers use (`encoding_rs`), so `us-ascii`
   reads as windows-1252, as in a browser. Thunderbird also accepts a few
   Windows code-page names; `cp932` and its siblings are mapped by hand.
2. **Calendar.** `text/calendar` without a charset is UTF-8 (RFC 5545).
   Outlook writes UTF-8 and leaves the parameter out.
3. **HTML `<meta>`.** An HTML part may say its charset inside itself. Like a
   browser, we look in the first 1,024 bytes, and treat a UTF-16 label as
   UTF-8, since the bytes we have can't be UTF-16 text in an email body.
4. **Guess.** `chardetng` is the detector Firefox and Thunderbird use
   (`MIME_detect_charset` in `comi18n.cpp`), so its guess is the one
   Thunderbird would make.

## Finding the bytes

`decoded_part(message, id)` walks a parsed message with a part number from
the tree. `12$.3` becomes "section 12, its message body, section 3". It
returns the bytes with the transfer encoding (base64, quoted-printable) undone.
The charset is applied after that, as the last step.

## How we know it matches

`browser_detectCharset.js` gives a KOI8-U and a windows-1252 message with no
charset at all; both decode to the text Thunderbird shows.
`browser_untypedTextCteCharset.js` uses `Content-Type: text` (no subtype)
with quoted-printable. `test_jsmime_charset.js`'s 8-bit and Shift_JIS cases
run as unit tests.
