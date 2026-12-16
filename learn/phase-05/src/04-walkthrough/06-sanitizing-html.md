# Sanitizing HTML

**In one sentence:** `sanitize_html` turns hostile HTML into HTML that can't
run code, submit forms, navigate or load anything uncounted. It keeps an
allow-list of tags with `ammonia`, filters every bit of CSS itself, and
rewrites every URL.

**Where it lives:** `crates/mrv-mime/src/sanitize/` · decision 0010 · tests
in `sanitize/*_tests.rs` and `crates/mrv-mime/tests/sanitize_hostile.rs`

## The idea

An HTML email is a web page written by a stranger. It can carry scripts,
event handlers, forms that look like a login, frames, `<base>` tags that
redirect every link, tracking pixels, and CSS that draws a fake dialog. The
reader shows it anyway, safely, in three layers:

1. **Allow-list** (`email_policy`): only tags and attributes known to be
   presentation survive. Everything else goes, and `<script>`, `<title>` and
   `<template>` go with their contents.
2. **Rewrite** (`UrlRewriter`): every URL attribute passes through our code.
3. **Contain** (5.3): the result loads in an opaque-origin sandboxed frame
   whose CSP blocks anything the first two layers missed.

```rust,ignore
{{#include ../../../../crates/mrv-mime/src/sanitize/mod.rs:sanitize_html}}
```

## The allow-list

```rust,ignore
{{#include ../../../../crates/mrv-mime/src/sanitize/policy.rs:email_policy}}
```

Layout tags stay (`table`, `font`, `center`), because newsletters are built
from them. So do presentation attributes such as `bgcolor` and
`cellpadding`. `<style>` stays too; `ammonia` can't check stylesheets, so
our CSS filter does.

## URLs

```rust,ignore
{{#include ../../../../crates/mrv-mime/src/sanitize/url_rewrite.rs:url_rewrite}}
```

`cid:` references point at another part of the same message, usually the
logo of a newsletter. They become `mrv://` URLs that the app serves itself.
Remote URLs are kept but counted, so the banner can say "Remote content
blocked (12 items)" and the CSP can block them until the user agrees.

## CSS

```rust,ignore
{{#include ../../../../crates/mrv-mime/src/sanitize/css_filter.rs:filter_css}}
```

The CSS filter strips comments first, so `exp/**/ression` can't sneak past.
It drops any declaration whose property name holds an escape, so
`posit\ion` can't either. It also ends an unclosed string at the line break,
as a CSS parser does, so a stray `"` can't hide the declarations after it.

## Before and after

```html
<style>@import url(https://x.example/a.css); .promo { position: fixed; color: #c00 }</style>
<table background="https://cdn.example/bg.png"><tr><td>
<img src="cid:logo@shop.example" onerror="steal()"> <a href="https://shop.example/sale" onclick="track()">Sale</a>
<a href="javascript:alert(1)">Click</a><script>alert(document.cookie)</script></td></tr></table>
```

becomes (with no `cid:` map, so the logo's `src` is empty):

```html
<style> .promo { color: #c00 }</style>
<table background="https://cdn.example/bg.png"><tbody><tr><td>
<img src=""> <a href="https://shop.example/sale" target="_blank" rel="noopener noreferrer">Sale</a>
<a target="_blank" rel="noopener noreferrer">Click</a></td></tr></tbody></table>
```

One remote resource is counted: `cdn.example`.

## Gotchas we hit

- `ammonia` calls the attribute filter even for elements it then removes. A
  dropped `<iframe src>` was counted as remote content until the rewriter
  learned to ignore tags outside the allow-list.
- `ammonia` checks URL schemes before our filter runs. So the scheme list
  must include `mrv`, the scheme we rewrite `cid:` to, and the filter itself
  refuses an `mrv:` URL the message wrote.
