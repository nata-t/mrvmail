# 0030: Where network status comes from

- Status: Accepted
- Date: 2026-12-29
- Phase: 10.3.3

## Context
The sync engine should stop trying while the computer is offline and
reconnect at once when the network returns, instead of waiting out a
backoff of up to five minutes. Thunderbird follows the OS through
`nsIOService` offline state and `network:offline-status-changed`. On Linux
that comes from GIO's network monitor, which asks NetworkManager. mrvmail
has no GIO in the core. Some desktops run without NetworkManager, and some
servers sit on the local network with no route to the internet.

## Options
1. **NetworkManager over D-Bus with `zbus`**: read `State` on
   `org.freedesktop.NetworkManager` and follow `StateChanged`. `zbus` is
   already in the build (the keyring store's Secret Service client), so this
   adds no dependency. NetworkManager is missing on some systems.
2. Route changes over netlink (`rtnetlink`): works without NetworkManager,
   but a route doesn't mean the network works, and it needs a new
   dependency.
3. GIO `GNetworkMonitor` through `gio` bindings: what Thunderbird and GNOME
   use, but it pulls GLib into the core.
4. No monitor: rely on backoff alone.

## Decision
Option 1, with an `AlwaysOnline` fallback when the system bus or
NetworkManager isn't there, so behavior is then the same as before this
phase. `NM_STATE_CONNECTED_LOCAL` (50) and above count as online, so a mail
server on the LAN still works without internet access. `zbus` is used with
the features the build already has (`async-io`), so the keyring's runtime is
unchanged. The monitor lives in `mrv-net/src/connectivity/` behind the
`ConnectivityMonitor` trait, so tests use a scripted monitor.

## Consequences
- Offline means no connection attempts at all; going online resets the
  backoff and connects at once (10.3.5).
- On systems without NetworkManager, an offline network shows as
  "Reconnecting" with backoff, never as "Offline".
- logind's `PrepareForSleep` (10.3.4) uses the same `zbus` connection type.
- Revisit if a Flatpak build can't reach the system bus: the portal
  `org.freedesktop.portal.NetworkMonitor` is the sandboxed equivalent.
