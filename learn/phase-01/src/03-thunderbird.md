# Thunderbird inspiration

Phase 1 builds no mail features, so it borrows Thunderbird's *infrastructure*
habits: how the new global database is opened, where profile data lives, and
how the project records decisions and instructs coding agents.

## Files studied

| Thunderbird file | What we took | Copy / Simplify / Skip |
|---|---|---|
| `mailnews/db/panorama/src/DatabaseCore.cpp` | Opening and creating the database, the pragmas, `PRAGMA optimize` before closing | Copy |
| `mailnews/db/panorama/docs/index.md` | Why one global database replaces one file per folder | Copy (into decision 0003) |
| `mailnews/base/src/nsMailDirProvider.cpp` | Where mail data lives, and creating missing folders with mode `0700` | Simplify |
| `docs/adr/` | Writing decisions down as short records | Copy the habit |
| `AGENTS.md` | A short root file that points agents to the real rules | Copy the idea |
| `eslint.config.mjs` | Lint configuration | Ideas only |
| `mail/components/storybook/` | Component previews | Skip until Phase 2 |

## Opening the database (`DatabaseCore.cpp`)

- `EnsureConnection()` opens `panorama.sqlite` in the profile folder. If the file
  did not exist before, it calls `CreateNewDatabase()`, which first runs
  `PRAGMA journal_mode=WAL;` and then creates every table.
- **WAL is set once, at creation.** The journal mode is stored in the database
  file, so it sticks. `cache_size=-200000` (about 200 MB) is a per-connection
  setting, so Panorama runs it on *every* open.
- **Shutdown** runs `PRAGMA optimize;` and then closes the connection, as
  [SQLite recommends](https://sqlite.org/lang_analyze.html#periodically_run_pragma_optimize_).
- Panorama also registers custom SQL functions per connection (`tags_include`,
  `address_format`, `date_group`). We will add our own when views need them
  (Phase 4).

**What we copy:** the same `cache_size`, WAL, and `optimize` on close.

**What we change:**

- We set every pragma on every open, not only at creation. Setting WAL again is
  harmless, and it also repairs a database file that was created some other way.
- We add `foreign_keys=ON`, `synchronous=NORMAL` and `temp_store=MEMORY`
  (06-data-model). Panorama leaves them at their defaults.
- Panorama has **no schema versioning**: it builds the schema only when the file
  is new. We number our migrations (`PPNN_<name>.sql`) and track them with
  `user_version`, so existing users' databases can move forward.

## Where data lives (`nsMailDirProvider.cpp`)

Thunderbird resolves fixed folder names (`Mail`, `ImapMail`, `News`) under the
profile directory, and creates a missing folder with permissions `0700` so other
users on the machine can't read the mail.

**We simplify:** one data folder, which is Tauri's `app_data_dir`
(`~/.local/share/app.mrvmail.desktop`) unless `MRV_DATA_DIR` overrides it. There
is no profile manager. **We keep** the `0700` permission on the folder we create.

## One global database (`panorama/docs/index.md`)

Panorama replaces Mork's one-`.msf`-file-per-folder with a single SQLite
database. That makes cross-folder views possible ("proper global conversation
views"), along with full-text search inside the database and a single place to
migrate. That reasoning is decision 0003.

## Decision records (`docs/adr/`)

Thunderbird's records have the sections Status, Context, Decision, Consequences
and Risks, and Alternatives. Our template in `plan/decisions/README.md` keeps
the same idea with fewer headings: Context, Options, Decision and Consequences.

## Agent instructions (`AGENTS.md`)

Thunderbird's root `AGENTS.md` is short. It covers code structure, version
control, search, build, lint and tests, and points to longer guidance. Ours does
the same: `AGENTS.md` points to `plan/foundations/01-rules-for-agents.md`, and
`CLAUDE.md` points to `AGENTS.md`.

## Skipped

- **XPCOM services and observers.** Thunderbird's `profile-before-change`
  observer becomes a plain `Core::shutdown()` call.
- **The storybook.** It informs Phase 2's Design Preview.
- **Thunderbird's ESLint rules.** They are tuned for a large legacy codebase
  (for example `complexity: 80`). Our limits are much tighter
  (04-tooling-and-ci).
