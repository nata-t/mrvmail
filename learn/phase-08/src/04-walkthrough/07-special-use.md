# Special-use folders

**In one sentence:** every folder gets Thunderbird's folder flags, and the
Inbox, Drafts, Sent, Archive, Junk, Trash and All Mail roles are found from
what the server says, then from names, then from the account's own choices.

**Where it lives:** `crates/mrv-imap/src/folders/` · `special_use.rs` ·
`special_names.rs` · `trash.rs`

## From attributes

Servers with SPECIAL-USE (RFC 6154) mark folders with `\Sent`, `\Trash`,
`\Junk`, `\Archive` and the like. Old Gmail did the same through XLIST, with
`\Spam` and `\AllMail`. `folder_flags_for` turns them into the same flag bits
Thunderbird uses, so later phases can read a role with one bit test:

```rust,ignore
{{#include ../../../../crates/mrv-imap/src/folders/special_use.rs:folder_flags_for}}
```

These attributes are read from every LIST, LSUB and XLIST reply, whether
SPECIAL-USE was announced or not. All Mail is both Archive and AllMail,
as in `SetBoxFlags`. The namespace adds Personal, Public or OtherUser.

## From names

```rust,ignore
{{#include ../../../../crates/mrv-imap/src/folders/special_names.rs:assign_special_roles}}
```

Many servers mark nothing. For each role still missing, a top-level folder
of the personal namespace with a well-known name takes it, compared without
case: `TRASH` counts as Trash (`test_mailboxes.js`), `Sent Items` as Sent.
Thunderbird matches only Inbox and Trash by name and takes the rest from the
identity's settings. Our longer list comes from its display aliases
(`GetLocalizedNameInternal`), so a fresh account finds Outlook-style names
too.

Trash goes to one folder only, as in `SetBoxFlags`. Other roles stay as the
server gave them: Archives and All Mail both keep Archive
(`test_folderNamesImap.js`). Folders the user chose in the identity's copies
settings win over all of this.

## Creating Trash

```rust,ignore
{{#include ../../../../crates/mrv-imap/src/folders/trash.rs:ensure_trash}}
```

When no folder is Trash and deleting moves messages there, Thunderbird
creates one, and so do we (decision 0090). Only once: the next discovery
finds it (`test_imapTrashDiscovery.js`).

## Gmail's INBOX

Through XLIST, Gmail lists INBOX under the account's language, such as
`Posteingang`, with `\Inbox`. A SELECT needs the name `INBOX`, so a mailbox
marked `\Inbox` is always listed as `INBOX`. Today's Gmail announces
SPECIAL-USE, so XLIST isn't used for it, but older servers still need the
rule.

## Try it

```bash
cargo nextest run -p mrv-imap special_use special_names gmail_inbox
```
