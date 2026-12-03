# 0001: Rust core, Tauri 2 and React/TypeScript, built on open protocols

- Status: Accepted
- Date: 2026-12-03
- Phase: plan

## Context
mrvmail aims to do everything Thunderbird does, with a modern interface.
Thunderbird is a Gecko application built on XPCOM, XUL and C++/JS components
(`TB/mailnews/`). Its behavior is the reference, but its structure is decades
old and tied to Gecko.

## Options
1. Build on top of Thunderbird (a theme, an add-on or a fork): every protocol
   comes for free, but we inherit Gecko, XPCOM and the legacy UI, and can't
   reshape the data model.
2. Electron with a Node core: a familiar stack, but large binaries, high memory
   use, and weaker typing for protocol code.
3. A Rust core with Tauri 2 and React/TypeScript, speaking IMAP, SMTP, POP3,
   EWS/Graph, CardDAV and CalDAV directly: small binaries, a fast and typed core
   that runs headless, and a web UI stack that fits shadcn/ui.

## Decision
Option 3. `mrv-core` is a family of Rust crates with no UI and no knowledge of
Tauri. The desktop app is Tauri 2 with React and TypeScript. Thunderbird is
studied for behavior, and its code is never embedded or linked.

## Consequences
- Every protocol is implemented (or chosen from crates) and tested against our
  own fake servers (`mrv-testkit`).
- The core runs from `mrv-cli` and tests without a window.
- The UI depends on WebKitGTK on Linux, which sets the performance and feature
  limits for the frontend (budgets in 13-performance-budgets).
