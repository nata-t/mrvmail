# Tray and badge

**In one sentence:** a tray icon with the number of unread inbox messages
drawn into its pixels, a three-item menu, and a window that can hide there
when you close it or when mrvmail starts at login.

**Where it lives:** `crates/mrv-mailbox/src/unread_total/` ·
`crates/mrv-core/src/notify/unread_badge.rs` ·
`apps/desktop/src-tauri/src/features/tray/` ·
`apps/desktop/src/features/settings/notifications/tray-rows/`

## The idea

**What counts.** Thunderbird's `MailNotificationService.confirmShouldCount`
decides which folders add to the badge: never a special folder other than
the Inbox, never a virtual one, and by default
(`mail.notification.count.inbox_only`) only Inboxes. `counts_toward_badge`
is the same rule, and `MailboxService::unread_total` adds up `unread_count`
over the folders that pass. The setting is `notifications.count_inbox_only`.

**When to count again.** Folder counts, the folder tree, the account list
and that setting can move the total. Each of those events ticks a `watch`
channel. The follower waits 500 ms after a tick, marks what it has seen,
then counts. A tick that comes in while it counts makes it count once more.
That is the "pending update" guard of `_updateUnreadCount`: a quick run of
changes always ends on the latest value. A change in the total becomes
`CoreEvent::UnreadTotalChanged`.

**Drawing the badge.** StatusNotifierItem overlay icons are unreliable on
KDE and AppIndicator, so Thunderbird's `mergeTrayIconBadge` draws the badge
into the icon itself: a circle 60% of the icon's size at the bottom right.
`render_badge` does the same with a 5×7 bitmap font scaled by whole steps,
so the pixels are the same on every machine and a test can compare their
hash. Past 99 the badge says "99+".

**The tray itself.** Tauri's tray on Linux normally goes through
libappindicator, which never reports a click and has no tooltip. Its
`linux-ksni` backend talks StatusNotifierItem over D-Bus directly, as
Thunderbird's `sys_tray` crate does (it uses ksni too). That backend reports
a left click, which toggles the window, and it shows the "42 unread
messages" tooltip. The icon shows only while a tray host is running:
GNOME has none without the AppIndicator extension.

**Close to tray.** `closeToTray.mjs` hides the last main window instead of
closing it when `mail.closeToTray` is on. The webview already listens for
the close request so that it can save the open tabs, and while it listens
Tauri hands every close to it. So the page saves the session, then asks the
`close_to_tray` command. The command hides the window and answers `true`
when the setting is on and the tray icon is there to bring the window back.

**Start at login.** With `general.start_at_login` on (the default), a
release build writes `~/.config/autostart/app.mrvmail.desktop`. The entry
runs mrvmail with `--hidden`: the main window starts unmapped, and sync and
notifications run as usual. If there's no tray to click, the window shows
after all.

## The code

**File:** `crates/mrv-mailbox/src/unread_total/mod.rs`

```rust
{{#include ../../../../crates/mrv-mailbox/src/unread_total/mod.rs:counts_toward_badge}}
```

**File:** `crates/mrv-mailbox/src/unread_total/follow.rs`

```rust
{{#include ../../../../crates/mrv-mailbox/src/unread_total/follow.rs:follow_unread_total}}
```

**File:** `crates/mrv-core/src/notify/unread_badge.rs`

```rust
{{#include ../../../../crates/mrv-core/src/notify/unread_badge.rs:follow_unread_badge}}
```

**File:** `apps/desktop/src-tauri/src/features/tray/tray.rs`

```rust
{{#include ../../../../apps/desktop/src-tauri/src/features/tray/tray.rs:build_tray}}
```

**File:** `apps/desktop/src-tauri/src/features/tray/badge.rs`

```rust
{{#include ../../../../apps/desktop/src-tauri/src/features/tray/badge.rs:render_badge}}
```

**File:** `apps/desktop/src-tauri/src/features/tray/follow.rs`

```rust
{{#include ../../../../apps/desktop/src-tauri/src/features/tray/follow.rs:draw_badge}}
```

**File:** `apps/desktop/src-tauri/src/features/tray/close_to_tray.rs`

```rust
{{#include ../../../../apps/desktop/src-tauri/src/features/tray/close_to_tray.rs:close_to_tray}}
```

**File:** `apps/desktop/src-tauri/src/features/tray/autostart.rs`

```rust
{{#include ../../../../apps/desktop/src-tauri/src/features/tray/autostart.rs:autostart_entry}}
```

**File:** `apps/desktop/src/features/settings/notifications/tray-rows/tray-rows.tsx`

```tsx
{{#include ../../../../apps/desktop/src/features/settings/notifications/tray-rows/tray-rows.tsx:tray_rows}}
```

## Try it

```bash
cargo nextest run -p mrv-mailbox unread_total
cargo nextest run -p mrvmail-desktop tray
MRV_E2E_SPECS=./close-to-tray.spec.ts pnpm -C apps/desktop e2e-desktop
```

With the app running, you can read the tray item over D-Bus. Its name is
`org.kde.StatusNotifierItem-<pid>-1`:

```bash
busctl --user get-property org.kde.StatusNotifierItem-<pid>-1 /StatusNotifierItem org.kde.StatusNotifierItem ToolTip
```
