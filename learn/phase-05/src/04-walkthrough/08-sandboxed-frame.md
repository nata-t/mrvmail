# The sandboxed frame

**In one sentence:** the body loads in an `<iframe>` that is sandboxed with
no same-origin, so it has an opaque origin. It can't touch the app, and a
single hashed script inside tells the app how tall it is.

**Where it lives:** `apps/desktop/src/features/reader/message-frame/`,
`message-body/` · `crates/mrv-core/src/content/frame_height_reporter.js` ·
tests in `message-frame.test.tsx` and
`apps/desktop/e2e-desktop/reader-security.spec.ts`

## The sandbox flags

```tsx
{{#include ../../../../apps/desktop/src/features/reader/message-frame/message-frame.tsx:message_frame}}
```

- `allow-scripts`: needed for the height reporter. Message scripts are
  stripped by the sanitizer and blocked by the CSP anyway.
- No `allow-same-origin`: the frame's origin is `null`. It has no
  `localStorage`, no cookies, no access to `window.parent.document`, and no
  `__TAURI_INTERNALS__`, so no IPC.
- `allow-popups` and `allow-popups-to-escape-sandbox`: a link with
  `target="_blank"` can ask for a new window, which the app turns into the
  system browser (`navigation.rs`).

## Sizing the frame

A conversation shows many bodies one after another, so a body can't have
its own scrollbar; the frame must be exactly as tall as its content. The
app can't measure a cross-origin frame, so the frame reports its own height:

```js
{{#include ../../../../crates/mrv-core/src/content/frame_height_reporter.js}}
```

The app takes a height only from this frame's own window, and only if it is
a number between 0 and 200,000:

```ts
{{#include ../../../../apps/desktop/src/features/reader/message-frame/use-frame-height.ts:use_frame_height}}
```

The reporter's SHA-256 is computed once, at startup:

```rust,ignore
{{#include ../../../../crates/mrv-core/src/content/body_document.rs:reporter_hash}}
```

A test checks that the hash in the CSP matches the script the document
actually carries, so editing the script can't silently break every body.

## Links

```rust,ignore
{{#include ../../../../apps/desktop/src-tauri/src/navigation.rs:decide}}
```

The app's page stays on its own origin. Web and mail links go to the system
handler, and anything else is refused.

## Proving it

`reader-security.spec.ts` drives the real app through WebDriver. It opens a
message full of `onerror`, inline, SVG and `srcdoc` scripts, a form and a
`javascript:` link, and checks from inside the frame that nothing ran, the
bridge is absent, storage is blocked and the parent's DOM is out of reach.
`navigation.spec.ts` clicks real links and checks the app never left its
page.

One gotcha: a script's `element.click()` doesn't count as a user gesture,
so WebKit's popup blocker drops a `target="_blank"` link silently. The test
has to click through WebDriver to exercise the popup path at all.

## Dark text on a dark page

Many emails are written for a white page: Outlook sets its text to a dark
navy, signatures use greys. On the dark theme those become unreadable. The
frame's script first checks every piece of text against what is behind it
and lightens any that falls under 4.5:1, keeping its hue, so navy becomes a
light blue. Text sitting on the email's own light boxes is left alone, since
it reads there. It runs only when `<html data-theme="dark">`, inside the
same hashed script as the height reporter:

```js
{{#include ../../../../crates/mrv-core/src/content/frame_dark_colors.js}}
```
