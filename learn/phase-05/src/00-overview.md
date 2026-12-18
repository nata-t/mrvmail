# Overview

Phase 5 makes imported mail readable, and safe to read. A message is parsed
into its part tree, its HTML is sanitized in Rust and shown in a sandboxed
frame that can't touch the app, nothing loads from the web until you say so,
and the reader shows the whole conversation, with each reply's quoted
history folded away.

![A conversation in the reader](images/conversation-view.png)

## What we built

- **Parts and bodies:** jsmime part numbers, Thunderbird's body choice
  (alternative, related) and attachment rules, charset detection and
  format=flowed (5.1).
- **Sanitizing:** an `ammonia` allow-list with our own CSS filter, `cid:`
  images rewritten to `mrv://` parts, and every remote resource counted
  (5.2, decision 0010).
- **The frame:** one `mrv://` request per body with its own CSP; an
  opaque-origin sandbox; one hashed script that reports the height, lightens
  dark text in the dark theme and folds quoted history (5.3, 5.9).
- **The header:** sender, recipients ("To me, Ana +3"), date, labels, and
  a details popover with every header (5.4).
- **Remote content:** blocked by default, with "Show once", "Always for the
  sender" and "Always for the domain", a Privacy list, and a test that proves
  a blocked message makes no request (5.5, decision 0019).
- **Attachments:** a list under the body with thumbnails, Open (programs ask
  first), Save as… and Save all, from a private cache (5.6).
- **Conversation view:** the thread from every folder, oldest first; unread,
  newest and picked messages open; long runs of read ones folded (5.7).
- **Tabs, windows and panels:** Enter opens a message tab, Ctrl+Shift+O the
  conversation, Ctrl+O a reader window that can call only the reader's
  commands; a side-panel slot with a Details panel (I) (5.8).
- **Quoted history:** each earlier message quoted under a reply folds into a
  stub that opens one layer at a time (5.9).
- **Budget:** B6, opening a message, median 35 ms on the 500k corpus.

![Remote content blocked](images/remote-content-banner.png)

## The demo in eight steps

1. Import mail (Phase 4) and select an HTML message from a newsletter: the
   body shows in the reader with "Remote content blocked (12 items)".
2. Choose "Show once": the images load and the banner goes. The menu offers
   "Always for" the sender or the domain; Settings → Privacy lists them.
3. Select a plain-text message with `>` quotes and a format=flowed one: the
   quotes show as bars and flowed lines rewrap to the pane.
4. Open the `⋯` beside the date for every header, and turn on "Show all
   headers".
5. Select a message with attachments: open one (a `.sh` asks first), Save
   as…, and Save all.
6. Select a reply in a long thread: the conversation shows, opened at that
   message, and its quoted history folds into stubs; open them one by one.
7. Press Enter for a message tab, Ctrl+Shift+O for the conversation in a
   tab, and Ctrl+O for a window of its own; press I for Details.
8. Switch to the dark theme: text an email colored for a white page stays
   readable.

![A reply with its quoted history folded](images/quote-stubs.png)
