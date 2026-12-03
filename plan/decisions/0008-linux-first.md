# 0008: Linux first; macOS and Windows later

- Status: Accepted
- Date: 2026-12-03
- Phase: plan

## Context
The project owner works on Linux. Tauri supports Linux, macOS and Windows, but
each needs its own webview testing (WebKitGTK, WKWebView, WebView2), packaging
and signing.

## Options
1. Linux only, until the app is complete.
2. All three platforms from the start: wider reach, but three times the
   packaging, CI and webview quirks during the most active development.

## Decision
Linux first. CI, packaging (AppImage, deb, rpm, Flatpak in Phase 32),
notifications and the tray target Linux. Code stays portable: no Linux-only
paths outside `shared/platform` and the Tauri glue.

## Consequences
- Performance budgets are measured on WebKitGTK.
- Porting to macOS and Windows later is a new phase: packaging, signing, and
  webview differences.
