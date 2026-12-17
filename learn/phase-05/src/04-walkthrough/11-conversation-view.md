# Conversation view

**In one sentence:** picking a message shows its whole conversation, from
every folder, oldest first, as a stack of cards: the ones you need to read
are open, older read ones fold away.

**Where it lives:** `crates/mrv-mailbox/src/reader/thread_detail.rs` ·
`apps/desktop/src/features/reader/thread-view/`, `message-card/`,
`reader.tsx` · tests in `crates/mrv-mailbox/tests/thread_detail.rs`,
`thread-view.logic.test.ts`, `thread-view.test.tsx`, `message-card.test.tsx`
and `reader.test.tsx`

## The query

Phase 4 already has a view of one conversation: `ViewSpec::Thread`,
Thunderbird's `initWithConversation`. The reader reuses its filter, so
"which messages are in this thread" has one answer in the whole app:

```rust,ignore
{{#include ../../../../crates/mrv-mailbox/src/reader/thread_detail.rs:thread_detail}}
```

The filter has no folder in it, so your replies in Sent appear between the
messages you received. The test files the root message in Sent and checks
it still comes back.

## Which cards start open

```ts
{{#include ../../../../apps/desktop/src/features/reader/thread-view/thread-view.logic.ts:initial_expanded}}
```

Unread messages are open because you haven't read them; the newest because
that's usually what you came for; the picked one because you picked it.

## Folding

A long conversation of read messages would push the new ones far down.
Like Gmail, runs of closed read cards fold into one row:

```ts
{{#include ../../../../apps/desktop/src/features/reader/thread-view/thread-view.logic.ts:thread_items}}
```

The logic is plain functions over message rows, so the tests read like a
picture: `["E1", "[2,3,4,5]", "E6"]` is "open, a fold of four, open".

## The cards

```tsx
{{#include ../../../../apps/desktop/src/features/reader/message-card/message-card.tsx:message_card}}
```

A closed card is a `<button>`, so Enter opens it. An open card has a
"Collapse message" button next to its details, so Enter on that closes it.
Each open card mounts its own sandboxed frame; a closed card has none, so a
conversation of fifty messages doesn't load fifty bodies.

The picked card scrolls to the top twice: when it mounts, and again when its
body reports its height. At mount the bodies above it are still short
skeletons, so there may be nothing to scroll yet.

## One message or the conversation

```tsx
{{#include ../../../../apps/desktop/src/features/reader/reader.tsx:reader}}
```

`reading.conversation_view` is on by default. Off, the reader shows the one
message with its subject, exactly as before.

![A conversation with a closed card and two open ones](../images/conversation-view.png)

## Folding the quoted history

Every reply carries a copy of the conversation so far under it. In a long
thread that copy is most of each message, and you read it again in every
card. So the frame folds it: each earlier message quoted under a reply
becomes one stub showing who wrote it, when, its first words, and how many
more messages are stacked inside it. Opening a stub opens that one layer;
the quote inside it is its own stub.

Mail programs mark quotes differently. Gmail, Thunderbird and Apple Mail use
a `blockquote` after an "On … wrote:" line. Outlook writes a "From: … Sent:
… Subject:" block instead, which the script wraps, with everything after it,
into a quote of its own:

```js
{{#include ../../../../crates/mrv-core/src/content/frame_quotes.js}}
```

Two rules keep folding from hiding something new. A forward stays open:
it is content you have never had. And a quote followed by new text at its
own level is an inline reply, with the answer written between the quoted
lines, so it stays open too.

![A reply with its quoted history folded, two layers opened](../images/quote-stubs.png)

