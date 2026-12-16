# format=flowed

**In one sentence:** `unflow` rejoins the lines of `format=flowed` text into
paragraphs, `fixed_lines` splits ordinary plain text the same way, and
`plain_to_html` turns either into safe HTML with links, quote bars and a
muted signature.

**Where it lives:** `crates/mrv-mime/src/text/flowed.rs`,
`text/plain_to_html.rs` · tests in the same files and
`crates/mrv-mime/tests/trailing_blank_lines.rs`

## The idea

Plain-text mail is hard-wrapped at about 72 characters, so it reads badly in
a wide window or on a phone. RFC 3676 `format=flowed` fixes this: a line
that ends in a space is a *soft* break and joins the next line, while a line
without one is a real break. A reader that knows the rule can rewrap
paragraphs to any width.

The rules, as Thunderbird's `MimeInlineTextPlainFlowed_parse_line` applies them:

- **Quotes.** Leading `>` marks give the quote depth.
- **Space stuffing.** A line that starts with a space has had one added by
  the sender (so a real `From ` or `>` isn't misread); one space is removed.
- **`delsp=yes`.** The trailing space of a soft break is deleted, not kept.
  This matters for languages written without spaces.
- **Signature.** `-- ` alone on a line is never a soft break, and starts the
  signature.
- **Quote depth wins.** If the quote depth changes, the paragraph ends, even
  after a soft break (RFC 2646 §4.5).

```rust,ignore
{{#include ../../../../crates/mrv-mime/src/text/flowed.rs:unflow}}
```

## Plain text to HTML

The reader shows every body in the same sandboxed HTML frame, so plain text
becomes HTML too:

```rust,ignore
{{#include ../../../../crates/mrv-mime/src/text/plain_to_html.rs:plain_to_html}}
```

- **Escape first.** Every `<`, `>`, `&` and quote is escaped, so text can
  never become markup.
- **Links.** The `linkify` crate finds URLs and addresses. Only `http`,
  `https` and `mailto` become links, and a bare address gets `mailto:`.
- **Quotes** become nested `<blockquote type="cite">`, which the reader
  stylesheet draws as bars.
- **Signature** goes in `<div class="mrv-sig">`, drawn muted.
- **Trailing blank lines** are dropped, as Thunderbird does with
  `mail.body_sanitize_trailing_blank_lines`, so a message padded with a
  hundred empty lines doesn't end in a screen of white. Blank lines inside
  the text are kept.
