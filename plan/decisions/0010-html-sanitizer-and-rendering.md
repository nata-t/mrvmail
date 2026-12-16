# 0010: HTML sanitizer and message rendering

- Status: Accepted
- Date: 2026-12-14
- Phase: 5.2

## Context
HTML mail is hostile input. It has to be cleaned in Rust and then shown in the
webview without reaching the app's origin, its IPC bridge or the network
(remote content is blocked until the user allows it, decision 0019). The
reader also needs the frame's content height to lay out a conversation of
cards, and a parent can't read the height of a cross-origin frame.
Thunderbird renders mail in a content docshell with JavaScript disabled, which
a webview can't reproduce one to one.

## Options
1. **Opaque-origin sandboxed iframe from `mrv://` with one hashed height
   reporter.** `sandbox="allow-scripts allow-popups
   allow-popups-to-escape-sandbox"`, no `allow-same-origin`. A per-response CSP
   allows only our script by its SHA-256; message scripts are stripped by the
   sanitizer and would be blocked by CSP anyway. The script can only
   `postMessage` the height, and the parent checks the source and range.
   Pros: message content never shares the app's origin; exact heights.
   Cons: one script runs inside the frame, so the hash and CSP must stay right.
2. **Same-origin `srcdoc` with no scripts.** The parent reads the height
   directly. Pros: no script in the frame. Cons: message content inherits the
   app's CSP and sits in the app's origin, so a sanitizer bug reaches the app.

Sanitizer (compared in 5.2.1, 2026-12-16):

| | `ammonia` (Rust) | Custom `html5ever` walker (Rust) | DOMPurify (webview) |
|---|---|---|---|
| Parser | html5ever, the spec's tree builder | html5ever | the webview's own |
| Model | allow-list of tags, attributes and URL schemes; `attribute_filter` hook per attribute | whatever we write | allow-list, hooks |
| Maintenance | maintained, used by crates.io and docs.rs, fuzzed | ours alone; every parser quirk is our bug | maintained, widely used |
| Runs | in the core, before anything reaches the webview; also from `mrv` and tests | in the core | only in a webview: hostile HTML enters the app's process first, and the CLI and core tests can't use it |
| `<style>` | can keep the element but not filter its selectors | could filter selectors | can keep or drop |
| Cost | one dependency (html5ever, already in the tree) | a few hundred lines to own | JS in the app origin, which decision 0010's frame exists to avoid |

`ammonia` wins: it is the html5ever walker someone else maintains and
fuzzes, and it runs where the rest of the reader's logic runs. Its one gap,
stylesheets, is covered by our own `filter_css` (5.2.3) on `<style>` text and
`style` attributes, and by the per-response CSP (5.3.3), which blocks every
remote URL a stylesheet could name until the user allows remote content.

## Decision
- Option 1: opaque-origin sandboxed iframe with one CSP-hashed height reporter.
- Sanitize with `ammonia` in Rust before anything reaches the webview, with
  our own CSS filter for `<style>` and `style` (chosen 2026-12-16, 5.2.1).
- Approved by the user on 2026-12-14.

## Consequences
- 02-architecture's security boundaries describe the sandbox (done when the
  plan was written).
- 5.3.3 builds the per-response CSP, 5.3.4 the reporter and a test that its
  hash matches, 5.3.5 the frame and the `postMessage` checks.
- Any change to the reporter changes its hash; the test catches a stale CSP.
- Revisit if WebKitGTK gains a reliable way to size cross-origin frames
  without script.
