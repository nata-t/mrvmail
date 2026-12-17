# Thunderbird inspiration

Paths are relative to the Thunderbird source tree. Each section says what we
copy, what we simplify and what we skip. Sections are completed as each
topic's code lands.

## Part numbers (`mailnews/mime/jsmime/jsmime.mjs`)

- The "Part numbering" comment above `JsMIMEmimeparser` defines the scheme:
  `""` for the outermost message, `1`, `1.2` for multipart sections
  (`_whenMultipart` appends `.` and a counter starting at 1), and `$` for the
  body of a `message/rfc822`, `message/global` or `message/news` part
  (`_startBody` sets `_subPartNum = partNum + "$"`).
- Prologue and epilogue text of a multipart has no number.
- A `multipart/digest` child without a Content-Type defaults to
  `message/rfc822`.
- Nesting stops at 64 levels: `MAX_NESTING_DEPTH` in jsmime and
  `kMaxAcceptedMimePartDepth` in libmime's `mimei.cpp`. Deeper parts drain
  the input without being decoded.

**Copy:** the numbering exactly, the 64-level cap, and `message/news` read as
a message (libmime's `mimei.cpp` maps both `rfc822` and `news` to
`mimeMessageClass`). **Simplify:** we number a finished parse from
`mail-parser` instead of streaming. **Skip:** `pruneat` and the other
streaming options; the reader asks for a part by number after parsing.

Ported tests: `test_mime_tree.js` (the "Simple", "Body", "Nested messages" and
"Torture" part numbers on jsmime's data files) and `test_mime_recursion.js`
(50 levels decode; 1,000 levels stop at the cap), in
`crates/mrv-mime/tests/mime_tree.rs`.

## Choosing the body (`mailnews/mime/src/mimemalt.cpp`, `mimemrel.cpp`)

- `MimeMultipartAlternative_prioritize_part` ranks parts (`priority_t` in
  `mimemalt.h`): text/plain is below html "because the html and the text part
  may be switched, or we have an extra text/plain added by f.ex. a buggy virus
  checker"; images are `PRIORITY_LOW`, or undisplayable with
  `prefer_plaintext`; `flush_children` keeps the **last** part of the highest
  priority.
- `MimeThisIsStartPart` strips the angle brackets from both the `start`
  parameter and the Content-ID before comparing (bug 471402, bug 1149663).

**Copy:** the priority order and the last-wins rule, and the `start` rule.
**Simplify:** `text/calendar` and `text/rtf` are undisplayable until the
reader can show them; an unmatched `start` falls back to the first part
instead of showing nothing. **Skip:** the "show all body parts" mode
(`html_as_p == 4`).

Ported tests: the 31 `tb-data` messages (`tests/body_select.rs`) and
`test_multipart_related_start.js`.

## Attachments (`mailnews/mime/src/mimemoz2.cpp`)

- `BuildAttachmentList` marks a child as an attachment when it has no type, a
  non-body type, isn't the first child (outside `multipart/alternative`), or
  has a name ("to work around bug 674473"). It recurses into containers, and
  lists an inline message and an AppleDouble pair as one item each.
- `NotifyEmittersOfAttachmentList` then skips parts that aren't
  `Content-Disposition: attachment`, are displayable inline and have no real
  name.
- `GenerateAttachmentData` names an unnamed `message/rfc822` after its subject
  plus `.eml`, or `ForwardedMessage.eml`.
- `mime_create` (`mimei.cpp`) keeps only what follows the last `?` of a
  content type (bug 659355).

**Copy:** both steps, the message naming and the bad-type rule.
**Simplify:** `cid:`-referenced parts are found by scanning the HTML for
`cid:` instead of libmime's related-part URL map; attachments inside an
attached message aren't listed (open the message to see them); unnamed parts
are called `part-<number>.<ext>` instead of "Part 1.2". The reader shows one
body part, where libmime also shows following inline text and images of a
`multipart/mixed`; those are neither listed nor shown, a known gap.
**Skip:** uuencode and yEnc (`mail-parser` doesn't decode them) and external
link attachments (feeds, Phase 33).

Ported tests: `test_hidden_attachments.js`, `test_text_attachment.js`,
`test_message_attachment.js`, `test_attachment_size.js` (decoded sizes),
`test_badContentType.js`, `browser_attachmentInAltPart.js` and
`browser_unreferencedRelatedPart.js`, in `tests/attachments.rs`.

## Charsets (`mailnews/mime/src/mimetext.cpp`, `comi18n.cpp`)

- `MimeInlineText_initializeCharset`: the Content-Type `charset`, else
  `X-Sun-Charset`, else UTF-8 for `text/calendar` ("Microsoft Outlook
  generates UTF-8 but omits the charset parameter"), else autodetect.
- Autodetect feeds the first lines (the "line dam") to `MIME_detect_charset`,
  which is Gecko's `EncodingDetector` (chardetng) with UTF-8 allowed.

**Copy:** the order and the detector. **Simplify:** detection reads the
whole part instead of the line dam. **Skip:** `X-Sun-Charset`, the
"Repair Text Encoding" override (`browser_detectCharset.js`'s
wrongly-declared cases need it; it may come with the reader's menu later),
and UTF-7, which `encoding_rs` doesn't decode (`test_jsmime_charset.js`'s
UTF-7 cases are header cases in any case).

## format=flowed (`mailnews/mime/src/mimetpfl.cpp`)

- `MimeInlineTextPlainFlowed_parse_line`: a leading space is stuffing; else
  count `>` then drop one space; a line whose last character is a space is
  flowed unless it is only quote marks and a space; `-- ` is a signature
  separator, never flowed; `delSp` drops the trailing space; a change in
  quote level ends the paragraph ("quote-depth-wins", RFC 2646 4.5); quote
  levels are capped at `MAX_CITE_LEVEL` (100).
- `mSanitizeTrailingBlankLines` holds empty lines back and only writes them
  when more content follows, so trailing ones vanish.

**Copy:** the line rules, the signature rule and the trailing-line rule.
**Simplify:** we build paragraphs first and render them second, instead of
streaming HTML per line; `mozITXTToHTMLConv` becomes escaping plus `linkify`
(no smileys or `*bold*` glyph substitution). **Skip:** the
`mail.body_sanitize_trailing_blank_lines` pref (always on) and quoting for
replies (Phase 13).

Ported test: `test_trailingBlankLines.js` (fixed and flowed, without the
pref-off case) in `tests/trailing_blank_lines.rs`.

## Snippets (`mailnews/db/panorama`, `nsMsgDBView`)

Thunderbird's message list shows a preview only for some accounts and
computes it lazily. We compute a snippet for every message at ingest instead,
so the list never parses bodies: first 200 characters, quotes and signature
removed.

## Rendering (`mail/base/content/aboutMessage.js`, `mailnews/base/src/nsMailChannel.cpp`)

Thunderbird streams a message through libmime into a content docshell with
JavaScript disabled, and the docshell sizes itself. A webview has no such
docshell.

**Simplify:** one `mrv://` request per body returns a whole sanitized
document, and an opaque-origin sandboxed frame with one hashed script
reports its height (decision 0010). **Skip:** libmime's streaming HTML
output and its emitters.

## Remote content (`mailnews/base/src/nsMsgContentPolicy.cpp`, `mail/modules/RemoteContentUtils.sys.mjs`)

Thunderbird checks every request a message makes against the message's
`remoteContentPolicy`, feed articles, `mail.trusteddomains` and the
permission manager, and marks the message blocked the first time it says no.

**Copy:** the order of the checks, the first-block marking, the permission
patterns (address, then `@domain`) and their normalization, and the
`browser_senderDomain.js` cases. **Simplify:** we decide once per message
when the body is served, and trusted domains become sources in the body's
CSP instead of a per-request check; permissions live in our own
`remote_content_senders` table instead of `permissions.sqlite` (decision
0019). **Skip for now:** feed articles (Phase 33).

## Attachments (`mail/modules/AttachmentInfo.sys.mjs`)

Thunderbird fetches an attachment by URL, names it with
`DownloadPaths.sanitize`, numbers clashing names in `#uniqueFilenames`,
writes temp files with `setupTempFile` (folder 0700, file 0600) and refuses
to open or save an empty one.

**Copy:** `#uniqueFilenames` exactly (case-insensitive, skipping numbers
another attachment has), the 0700/0600 modes, refusing empty attachments
(`open`, `saveAttachments`). **Simplify:** names are cleaned by our own
`safe_file_name` (Firefox's `DownloadPaths` isn't in this repository);
temp files live in `attachments-cache/` in the data folder and are pruned
after a week instead of being deleted on exit, since the app that opened
one may still be reading it; Save all picks the next free name where
Thunderbird asks about each existing file. **Add:** opening `.desktop`,
`.sh`, `.AppImage` or `.exe` asks first. **Skip for now:** detaching and
deleting attachments, external (linked) attachments, the PDF viewer tab.

## Conversation view (`mailnews/db/panorama/public/nsILiveView.idl` `initWithConversation`, `mail/base/content/widgets/treeview/thread-card.mjs`)

Panorama's `initWithConversation` is a live view of one thread's messages across
folders; the message list's card layout (`thread-card.mjs`) shows sender, subject and date.

**Copy:** one conversation across every folder, oldest first, through the
same `ViewSpec::Thread` filter the list uses. **Simplify:** the reader
stacks the messages as cards, open or closed, instead of a second list;
the closed card shows avatar, sender, snippet and date. **Add:** which
cards start open (unread, newest, picked) and folding long runs of read
cards, as webmail readers do.

## Message tabs and windows (`mail/base/content/mailCommon.js`, `mainKeySet.inc.xhtml`, `messageWindow.xhtml`)

Thunderbird opens a message in a tab (`mailMessageTab`), its conversation
in a tab (`cmd_openConversation`, Ctrl+Shift+O) or the message in a window
(`cmd_openMessage`, Ctrl+O, `openMessageInNewWindow`).

**Copy:** the three commands and their keys. **Simplify:** one window per
message, focused if it is already open, rather than Thunderbird's choice of
reusing one message window (`mail.openMessageBehavior`). **Add:** a reader
window is granted only the reader's commands (Tauri capabilities), which
Thunderbird's chrome windows have no need for.

## Quoted history (`mailnews/mime/src/mimetpla.cpp`, `mail.quoted_style`, `mail.citation_color`)

Thunderbird shows quoted text in full, styled by level (`mail.quoted_style`,
`mail.citation_color`); folding it is left to add-ons.

**Add:** quoted messages fold into stubs (5.9), Gmail-style but one layer at
a time, with Outlook's From/Sent blocks recognised as quotes. **Copy:** the
`blockquote type="cite"` and `moz-cite-prefix` markup Thunderbird writes, so
its replies fold too.

