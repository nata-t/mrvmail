# 0031: Desktop notifications and the tray

- Status: Accepted
- Date: 2026-12-29
- Phase: 10.4.1 (notifications), 10.5 (tray)

## Context
New mail shows a desktop notification ("Work: 1 new message", sender,
subject, preview). A click must bring the app forward and open the message,
and Phase 11.8.6 adds Mark as read and Delete buttons. Linux notifications
go through the freedesktop Desktop Notifications spec on the session bus:
the `Notify` method, then `ActionInvoked` (a click on the body is the
`default` action) and `NotificationClosed` signals. Thunderbird uses the
same interface through GIO (`MailNotificationManager._showAlert`).

The spike (`apps/desktop/src-tauri/examples/notify_spike.rs`, 2026-12-29)
ran against GNOME Shell 50.1 (spec 1.2). The server reports the
capabilities `actions body body-markup icon-static persistence sound`, shows
the notification with the `email.arrived` category and the
`message-new-email` sound hint, and the app receives `ActionInvoked`.
No KDE session was available; Plasma implements the same spec with
`actions`.

## Options
1. **`tauri-plugin-notification` 2.8**: reports clicks on Linux since
   `on_action` (2.8), with JS bindings and Tauri permissions. Built on
   `notify-rust`, so it brings `zbus` 6 next to the `zbus` 5 the app already
   has, and exposes fewer hints than we need.
2. **`notify-rust` 4.19 directly**: all hints and actions, but it also needs
   `zbus` 6. In the spike its blocking call hung under the app's runtime.
3. **The D-Bus interface directly with the existing `zbus` 5**: about a
   hundred lines (`Notify`, `CloseNotification`, two signals), every hint
   (`category`, `sound-name`, `desktop-entry`, `urgency`), no new crate, the
   same connection type as the NetworkManager and logind watchers (0030).

## Decision
Option 3 for notifications. `src-tauri/src/features/notifications/` calls
`org.freedesktop.Notifications` with `zbus` and follows `ActionInvoked`: the
`default` action (a click on the body) focuses the main window and opens the
message. The sound is the `sound-name=message-new-email` hint, so the
server applies Do Not Disturb.

For the tray (10.5): Tauri's `tray-icon` feature with its `linux-ksni`
backend, which speaks StatusNotifierItem over D-Bus directly (amended
2026-12-30, step 10.5.1). The default backend, libayatana-appindicator,
reports no tray clicks and shows no tooltip, and 10.5 needs both: a left
click toggles the window, and the tooltip says "N unread messages".
Thunderbird's `rust/sys_tray` uses the same ksni crate. GNOME needs the
AppIndicator extension; KDE has it built in. The app shows the icon only
while `org.kde.StatusNotifierWatcher` has an owner, so close to tray never
hides a window that nothing can bring back.

## Consequences
- No new dependency for notifications; macOS and Windows, if they come,
  need their own backend behind the same module (Linux-first, 0008).
- A click is confirmed by hand in manual check 2 (10.4.5); the spike shows
  the signal subscription works.
- If a Flatpak build can't reach the session bus's notification service,
  the portal `org.freedesktop.portal.Notification` is the replacement.
