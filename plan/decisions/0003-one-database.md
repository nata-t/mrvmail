# 0003: One SQLite database and a content-addressed blob store

- Status: Accepted
- Date: 2026-12-03
- Phase: plan

## Context
Thunderbird's classic storage is one Mork `.msf` summary file per folder, next
to mbox or maildir message stores. Its new design, Panorama
(`TB/mailnews/db/panorama/docs/index.md`), replaces that with one global SQLite
database, because per-folder files make cross-folder features hard: "proper
global conversation views", full-text search inside the database, and a single
place to migrate. `TB/mailnews/db/panorama/src/DatabaseCore.cpp` opens it in
WAL mode with `cache_size=-200000` and runs `PRAGMA optimize` on shutdown.

## Options
1. One database per folder (the classic design): small files, but cross-folder
   views and search need extra indexes outside the files.
2. One SQLite database for all metadata, with raw messages stored outside it.
3. Everything in SQLite, including raw messages: one file, but it grows huge,
   and vacuuming and backups get slow.

## Decision
Option 2. `mrvmail.sqlite` holds all metadata (06-data-model). Raw messages are
stored compressed in `blobs/ab/cd/<blake3>.eml.zst`, named by their content
hash, so the same message is stored once (Phase 4).

## Consequences
- Unified views, threads across folders, and FTS5 search are plain SQL.
- One writer connection (the writer actor, Phase 4.1) keeps writes ordered and
  avoids `SQLITE_BUSY`.
- Migrations are numbered `PPNN_<name>.sql` and tracked with `user_version`.
  Panorama has no versioning, and we need it for existing users' data.
