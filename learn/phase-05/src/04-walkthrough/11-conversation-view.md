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

Each message is its own bordered card, 12 px from the next, so it is always
clear where one message ends; the picked one carries a stronger border and a
soft shadow. The parts inside (header, banner, body, attachments) read their
side padding from `reader-inset.ts`, so the same components fill the whole
page for a single message and sit 24 px in on a card.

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
