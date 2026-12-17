# Attachments

**In one sentence:** an attachment is decoded from the stored message on
demand, given a safe file name that no other attachment of the message
shares, and either written to a private cache for the system app to open
or saved where the user picks.

**Where it lives:** `crates/mrv-mailbox/src/attachments/` ·
`crates/mrv-core/src/attachments.rs` · `content/serve.rs` (thumbnails) ·
`apps/desktop/src-tauri/src/features/reader/attachments.rs` ·
`apps/desktop/src/features/reader/attachment-list/` · tests in
`crates/mrv-mailbox/tests/attachments.rs`, `crates/mrv-core/tests/attachments.rs`
and `attachment-list.test.tsx`

## Names you can trust

An attachment's name comes from the sender, so it can be anything:
`../../.bashrc`, a name with a newline, or `invoice‮fdp.exe`, which a
right-to-left override shows as `invoiceexe.pdf`. Thunderbird runs every
name through Firefox's `DownloadPaths.sanitize`; we do the same job:

```rust,ignore
{{#include ../../../../crates/mrv-mailbox/src/attachments/file_name.rs:safe_file_name}}
```

Two attachments can still end up with the same name (`notes.txt` and
`NOTES.txt` are the same file on many disks). Thunderbird's
`#uniqueFilenames` numbers the later ones, and skips numbers another
attachment already uses:

```rust,ignore
{{#include ../../../../crates/mrv-mailbox/src/attachments/unique_names.rs:unique_file_names}}
```

## Decoding on demand

Attachments aren't stored separately. The message's raw bytes are in the
blob store and the `attachments` table only records each part's number, so
opening one parses the message and decodes that part:

```rust,ignore
{{#include ../../../../crates/mrv-mailbox/src/attachments/decode.rs:attachment_content}}
```

## Opening: the cache

The system app needs a real file. Thunderbird's `setupTempFile` writes it
in a folder only you can read (0700) as a file only you can read (0600).
Ours lives in the data folder, one folder per message, and survives the
run, because the app you opened it in may still be reading it. Files older
than a week go at startup.

```rust,ignore
{{#include ../../../../crates/mrv-mailbox/src/attachments/cache.rs:attachment_cache}}
```

The file is written to a `.partial` name and renamed, so an app never
sees half a file.

Two checks come before anything is written. An empty attachment is
refused, as Thunderbird's `open` does. And a file that would *run* when
opened (`.desktop`, `.sh`, `.AppImage`, `.exe`) waits for the user to say
yes. This one is ours, not Thunderbird's:

```rust,ignore
{{#include ../../../../crates/mrv-core/src/attachments.rs:prepare_open}}
```

```rust,ignore
{{#include ../../../../crates/mrv-mailbox/src/attachments/risky.rs:needs_open_confirmation}}
```

The Tauri command hands the cached file to the system opener, or tells the
UI to ask:

```rust,ignore
{{#include ../../../../apps/desktop/src-tauri/src/features/reader/attachments.rs:open_attachment}}
```

## Saving

Save as… writes where the save dialog says; the dialog already asked
before replacing a file. Save all differs from Thunderbird on one point:
Thunderbird asks about each file that exists, we pick the next free name,
so nothing is replaced and nothing interrupts.

```rust,ignore
{{#include ../../../../crates/mrv-core/src/attachments.rs:save_all_attachments}}
```

## Thumbnails

Image chips load their picture from `mrv://localhost/attachment/<id>`. The
response carries the stored type, `Content-Disposition: attachment` with the
name percent-encoded so it can't break the header, and the sandboxing CSP
every part gets:

```rust,ignore
{{#include ../../../../crates/mrv-core/src/content/serve.rs:serve_attachment}}
```

## The list

Under the body: a count and total size, Save all, and a chip per file.
Images are Wikis-style embed cards with a thumbnail; other files are
bookmark rows with an icon for their type.

```ts
{{#include ../../../../apps/desktop/src/features/reader/attachment-list/attachment-list.logic.ts:list_summary}}
```

```tsx
{{#include ../../../../apps/desktop/src/features/reader/attachment-list/attachment-chip.tsx:attachment_chip}}
```

Every action ends in a toast, "Saved to …" or the core's error message:

```ts
{{#include ../../../../apps/desktop/src/features/reader/attachment-list/use-attachment-actions.ts:use_attachment_actions}}
```

![Attachments under a message](../images/attachments.png)
