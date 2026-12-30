# Notification text

**In one sentence:** "Work: 1 new message", then "subject from sender" and
a preview cut at a word after 40 characters, shown through the desktop's
notification server.

**Where it lives:** `crates/mrv-core/src/notify/notice_text.rs` ·
`notice_burst.rs` · `apps/desktop/src-tauri/src/features/notifications/` ·
`apps/desktop/src/features/settings/notifications/`

## The idea

Thunderbird's `_getAlertTitle` counts the messages, and `_getAlertBody`
puts the subject and the sender on one line, then the preview. The preview
is cut at the first word that starts after `preview_length` characters (40
by default), with "…". `Intl.Segmenter` finds the words there; here
`unicode-segmentation` does, so Chinese or Japanese text, which has no
spaces, is cut between characters.

Mail that arrives in a burst gets one notice per account: batches within
2 s join, and the notice names the newest message. Only a notice about one
message carries its ID, because only then can a click open "the" message.

The desktop shows the notice. Decision 0031 calls
`org.freedesktop.Notifications` directly with the app's `zbus`: no new
crate, and every hint the spec has. That includes `sound-name` for the
new-mail sound, which the server mutes under Do Not Disturb. A click
arrives as `ActionInvoked`, which focuses the app and opens the message.

## The code

**File:** `crates/mrv-core/src/notify/notice_text.rs`

```rust
{{#include ../../../../crates/mrv-core/src/notify/notice_text.rs:build_notice}}
```

```rust
{{#include ../../../../crates/mrv-core/src/notify/notice_text.rs:cut_preview}}
```

**File:** `crates/mrv-core/src/notify/notice_burst.rs`

```rust
{{#include ../../../../crates/mrv-core/src/notify/notice_burst.rs:notice_bursts}}
```

**File:** `apps/desktop/src-tauri/src/features/notifications/show.rs`

```rust
{{#include ../../../../apps/desktop/src-tauri/src/features/notifications/show.rs:show_notice}}
```

**File:** `apps/desktop/src-tauri/src/features/notifications/mod.rs`

```rust
{{#include ../../../../apps/desktop/src-tauri/src/features/notifications/mod.rs:follow_clicks}}
```

**File:** `apps/desktop/src/features/settings/notifications/notifications-page.tsx`

```tsx
{{#include ../../../../apps/desktop/src/features/settings/notifications/notifications-page.tsx:notifications_page}}
```

## Try it

```bash
cargo nextest run -p mrv-core notice_text notice_burst
cargo run -p mrvmail-desktop --example notify_spike
```

The spike shows one notification on your desktop and prints what the
server reports when you click it.
