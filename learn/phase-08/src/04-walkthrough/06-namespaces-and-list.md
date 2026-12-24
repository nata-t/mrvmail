# Namespaces and LIST

**In one sentence:** the client asks each namespace for its mailboxes,
merges in subscriptions, decodes the names and builds a tree, so the sidebar
can show every folder in the right place.

**Where it lives:** `crates/mrv-imap/src/folders/` · `namespace.rs` ·
`list.rs` · `remote_mailbox.rs` · `tree.rs` · `mutf7.rs` · `zimbra.rs`

## Namespaces

A server can keep personal folders under a prefix (`INBOX.` on Courier and
old Dovecot), other users' under `other/user/`, and shared ones under
`shared/`. NAMESPACE (RFC 2342) lists them, and `NamespaceList::for_mailbox`
says which one a name belongs to, with Thunderbird's rules:

```rust,ignore
{{#include ../../../../crates/mrv-imap/src/folders/namespace.rs:for_mailbox}}
```

INBOX is always personal. A namespace's root mailbox (`shared` for
`shared/`) belongs to it (`test_imapNamespaceRootMailbox.js`). A server
without NAMESPACE gets one personal namespace `""`, with the delimiter from
`LIST "" ""`.

## Listing

```rust,ignore
{{#include ../../../../crates/mrv-imap/src/folders/list.rs:list_mailboxes}}
```

Each namespace is listed with its prefix and `*`. The LIST command depends
on the server:

- **LIST-EXTENDED:** `LIST "" "<prefix>*" RETURN (SUBSCRIBED SPECIAL-USE)`
  returns every mailbox and marks the subscribed ones. Some Zimbra versions
  answer it wrongly (`GetListSubscribedIsBrokenOnServer`: before 7.2.3, and
  8.0.0 to 8.0.2), so those get a plain LIST.
- **XLIST:** only for a server that has XLIST but not SPECIAL-USE, such as
  old Gmail. Its `\Inbox`, `\Sent` and other attributes are what SPECIAL-USE
  gives others.
- **Plain LIST** otherwise.

Then LSUB on the same pattern, for two reasons. Without LIST-EXTENDED it's
the only way to know subscriptions. And a subscribed name with no mailbox
behind it shows up only there. Thunderbird keeps such a name as a folder you
can't open (`test_lsub.js`), and so do we: it becomes `\NonExistent`
`\Noselect`.

**A deliberate difference:** Thunderbird lists only subscribed folders when
it uses subscriptions. We list them all and keep the subscription with each
one, so "Show unsubscribed folders" (8.8.4) is a filter, not a new round
trip.

`imap-types` has no LIST `RETURN` options and no XLIST, so these commands go
out as text through `ImapConnection::execute_raw`. That's the fallback
decision 0009 planned for. The replies are parsed as usual.

## Names

Mailbox names travel in *modified UTF-7*: `Entwürfe` is `Entw&APw-rfe` on the
wire. Each `RemoteMailbox` keeps both forms: `raw_name` for commands, and
`name` decoded for people. Once `ENABLE UTF8=ACCEPT` succeeds, names are
plain UTF-8 and nothing is decoded. A trailing delimiter (`Projects/`) is
dropped, as `PossibleImapMailbox` does.

## The tree

```rust,ignore
{{#include ../../../../crates/mrv-imap/src/folders/tree.rs:build_folder_tree}}
```

Names are split on the delimiter. When a server lists `a/b/c` without
`a/b`, the missing levels are added as folders you can't open, so the tree
has no holes. `Inbox/Sub` is filed under `INBOX`, since INBOX is
case-insensitive.

## Try it

```bash
cargo nextest run -p mrv-imap namespace list folders::tree
```
