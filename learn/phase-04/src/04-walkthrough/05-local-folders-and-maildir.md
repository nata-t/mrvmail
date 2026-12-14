# Local Folders and maildir

**In one sentence:** the importers find the messages and folders in three other
layouts: Thunderbird's Local Folders, maildir directories and loose `.eml`
files.

**Where it lives:** `crates/mrv-import/src/tb_local_folders/` ·
`crates/mrv-import/src/maildir/` · `crates/mrv-import/src/eml/`

## Thunderbird's Local Folders

A Thunderbird profile keeps each local folder as one mbox file, named after the
folder. A folder's subfolders live in a directory beside it, with `.sbd` added
to the name. Next to each mbox sits a `.msf` summary file (Thunderbird's index),
plus filter rules, logs and other state:

```text
Local Folders/
  Inbox             ← mbox
  Inbox.msf         ← summary, ignored
  Inbox.sbd/
    Work            ← mbox, a subfolder of Inbox
  Trash
  msgFilterRules.dat
```

The walker follows `nsMsgBrkMBoxStore::DiscoverChildFolders`: every file that
isn't on Thunderbird's ignore list is a folder, and the matching `.sbd`
directory holds its children. A `.sbd` with no mbox beside it is skipped, as
Thunderbird skips it:

```rust,ignore
{{#include ../../../../crates/mrv-import/src/tb_local_folders/walk.rs:walk_local_folders}}
```

The ignore list is a port of `nsShouldIgnoreFile`. Names are compared without
case, but suffixes like `.msf` are compared exactly, as Thunderbird does:

```rust,ignore
{{#include ../../../../crates/mrv-import/src/tb_local_folders/ignore.rs:should_ignore_file}}
```

### Default folders

Eight top-level names get a special-use flag (and so a special icon) and a fixed
place in the sidebar, from Thunderbird's `kDefaultFolders`:

```rust,ignore
{{#include ../../../../crates/mrv-import/src/tb_local_folders/default_folders.rs:default_folders}}
```

We match these without case, so an IMAP offline store's `INBOX` counts as the
Inbox. Like Thunderbird, only top-level folders qualify. Some servers nest
`Drafts` and `Sent` under `INBOX`, and those import as plain subfolders: the
name alone isn't proof of a folder's role. Accounts, which know the server's
real special-use folders, arrive in Phase 6.

## Maildir

A maildir is a directory per folder with three subdirectories: `tmp/` for
deliveries in progress, `new/` for mail nobody has looked at, and `cur/` for
the rest. Each message is its own file, and its flags are written into the file
name after `:2,`:

```rust,ignore
{{#include ../../../../crates/mrv-import/src/maildir/info.rs:maildir_flags}}
```

Thunderbird's maildir store only reads `cur/`, because it never leaves mail in
`new/`. Other programs do, so we read `cur/` and then `new/`, and skip `tmp/`.

## Loose `.eml` files

An `.eml` file is one raw message. Import accepts a single file or a directory,
taking every file with an `.eml` extension (any case) sorted by name.

## How it's tested

- `tb_local_folders/walk_tests.rs`: the plan's tree (`Inbox`, `Inbox.sbd/Work`,
  `Trash.msf`) gives two folders with the right flags and parent. It also
  checks that ignored files and orphan `.sbd` directories are skipped, that
  three levels of nesting keep their links, and that `%2F` in a file name
  decodes to `/`.
- `tests/eml_and_maildir.rs` runs on fixtures in `mrv-testkit/fixtures/`: a
  maildir with `S`, `FRS` and `P` messages in `cur/`, one in `new/`, and a
  dotfile; and an `.eml` directory with a text file mixed in.

On a real copy of a Thunderbird profile, the walker found an IMAP store's
`INBOX` with `Drafts` and `Sent` beneath it, and Local Folders' `Trash` and
`Unsent Messages` with their flags, skipping `msgFilterRules.dat` and every
`.msf`.
