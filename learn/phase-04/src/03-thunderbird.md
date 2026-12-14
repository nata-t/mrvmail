# Thunderbird inspiration

Paths are relative to the Thunderbird source tree. Each section says what we
copy, what we simplify and what we skip. Sections are completed as each
topic's code lands.

## The store: one connection (`mailnews/db/panorama/src/DatabaseCore.cpp`)

- Panorama keeps one static connection (`sConnection`), opened on the main
  thread with `cache_size=-200000`, and caches prepared statements by name.
  Savepoints are plain SQL on that connection. Reads run asynchronously on the
  storage thread.
- It registers `tags_include`, `tags_exclude`, `address_format` and
  `date_group` as SQL functions. `COLLATE locale` comes from mozStorage.
- Dates are PRTime: microseconds since the epoch.

**Copy:** one connection owns every write. **Simplify:** a writer thread plus a
read pool instead of one shared connection. **Skip:** SQL-side date groups; we
compute them in Rust.

## Date groups (`DatabaseUtils.cpp`, `GroupedByDateFunction`)

Boundaries are local midnights, computed with a noon step so a DST change
can't skip a day. In order: more than 30 minutes ahead is Future; then
`>= today`, `>= yesterday`, `>= 6 days before today`, `>= 13 days before
today`; otherwise the local year. The constants (Future 9999 … Last 14 days
9995) only need to sort above any year.

The JavaScript adapter (`LiveViewDataAdapter.mjs`) uses `>` where C++ uses
`>=`, so a message at exactly midnight lands in different groups. We follow
C++.

## Live views (`LiveView.cpp`, `LiveViewFilters.cpp`, `nsILiveView.idl`)

- Sort columns: date, subject, sender, recipients, read flag, marked flag.
  Groupings: unthreaded, threaded, grouped by sort. Default: date, descending,
  unthreaded.
- Threaded select uses `GROUP BY threadId` with `MAX(date)`, which picks the
  newest row per thread (SQLite's bare-column rule), and adds message, new and
  unread counts.
- Read sorts on `flags & 1` (unread first ascending); marked sorts on
  `~flags & 4` (marked first ascending).
- Filters: one folder, several folders, conversation, unread (`flags & 1 =
  0`), flagged (`flags & 4 = 4`), tag (whole-token match), date range
  (`BETWEEN`, inclusive).
- The UI asks for the count first, then fills rows lazily in chunks.

**Copy:** the SQL shapes and filter set. **Simplify:** keep an ordered key list
and serve windows by offset. **Skip:** the virtual-folder filter until Phase 12.

## Threading (`nsMsgDatabase.cpp` `ThreadNewHdr`, `mailnews.js`)

1. Walk references from the last to the first. The first one that resolves
   gives the thread and the parent. A reference to the message itself clears
   its Message-ID and moves on.
2. Without strict threading: the same stripped subject, only for `Re:`
   subjects unless `mail.thread_without_re`.
3. With correct threading: a thread holding a message that references this
   one, which makes the new message a parent.
4. Otherwise a new thread.

Defaults: `mail.strict_threading` true, `mail.correct_threading` true,
`mail.thread_without_re` false.

## Reply prefixes (`MsgSubjectUtils.cpp`)

- Prefixes are `Re` in any case, then `mailnews.localizedRe` split on commas
  (case-sensitive, empty in en-US).
- A prefix matches when followed by `:`, or by `[digits]:` / `(digits):`
  (zero digits and mismatched brackets are allowed).
- Leading ASCII whitespace and `\v` are skipped between prefixes, not NBSP.
  Trailing whitespace is kept. Only reply prefixes go; `Fwd:` stays.
- The result sets HasRe, which overrides any HasRe from `X-Mozilla-Status`.

## Header fields (`MailHeaderParsing.cpp`, `ParseRawMailHeaders`)

- From always wins over Sender. Every To, Cc and Bcc header is collected and
  joined with commas.
- Recipients fall back from To to Cc, then to the first newsgroup.
- References wins over In-Reply-To; the first Received date is a fallback.
- Flags: `X-Mozilla-Status` (4 hex digits) minus the runtime-only bits; else
  Berkeley `Status:` (`R`/`O` read, `N`/`U` unread).
- Thunderbird sets the attachment flag for `multipart/mixed` and then clears
  it with `flags = 0`. We keep it as a hint on purpose.

## Mbox (`MboxMsgInputStream.cpp`, `MboxMsgOutputStream.cpp`)

- A file that doesn't start with `From ` is malformed. An empty file is zero
  messages.
- A `From ` line only splits a message when the next two lines look like
  headers (folded lines are skipped). Running out of data counts as yes.
- `>From` at any depth loses one `>`. The blank line before a separator is
  dropped, and so is a final blank line at end of file.
- A truncated last message is still returned.
- The writer truncates back to its start position when closed without
  `Finish()`. Thunderbird has no test for this, so ours is new.

## Local Folders (`nsMsgBrkMBoxStore.cpp`, `nsMsgLocalStoreUtils.cpp`, `nsLocalMailFolder.cpp`, `nsMsgMaildirStore.cpp`)

- Children of a folder live in `<name>.sbd/`. Names are percent-decoded.
- Ignored: names starting with `.` or `#` or ending in `~`; filter, log and
  POP state files; `.snm`, `.toc`, `.msf`, `.sbd`, `.mozmsgs`; feed files.
- Default folders and flags: Inbox, Sent, Drafts, Templates, Trash, Unsent
  Messages (Queue), Junk, Archives.
- Thunderbird's maildir reads only `cur/`. We also read `new/`, which other
  maildir writers use.

## The list (`mail/base/content/widgets/tree-view.mjs`)

Fixed row height; rows are placed at `index * ROW_HEIGHT`. The visible rows
render at once, and a buffer of twice the visible count on each side fills
while the browser is idle.
