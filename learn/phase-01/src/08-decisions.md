# Decisions

Written in this phase (`plan/decisions/`):

| # | Decision |
|---|---|
| 0001 | Rust core, Tauri 2 and React/TypeScript, built on open protocols |
| 0002 | Toolchain versions (Rust 1.100.1, Node 26.14, pnpm 12.26, ESLint 9, Playwright 1.65) |
| 0003 | One SQLite database and a content-addressed blob store |
| 0004 | shadcn/ui as the required component base |
| 0005 | mdBook for learning sites (0.5.4) |
| 0006 | Local-first: the UI reads only the local database |
| 0007 | tauri-specta for generated IPC types (pinned release candidate) |
| 0008 | Linux first |
| 0011 | License: MPL-2.0 |
| 0013 | Notion Icons and the Club illustrations, with shipping rights |

Smaller choices made along the way are logged in `plan/PLAN-CHANGES.md`, for
example why the workspace starts with no members, why ESLint is on version 9,
and why TanStack Query never retries.
