# Phase 8 Thunderbird study notes

Working notes, not part of the mdBook site. `TB/` is
`../thunderbird-desktop`. Line numbers are from the checkout read on
2026-12-24 and drift; search by function name. Behaviour is paraphrased; no TB
code is copied (MPL-2.0).

## Read this first: where TB differs from the Phase 8 plan

These are the findings that change a step or a decision. Each is explained in
the per-file sections below.

1. **ENABLE is two separate commands, and CONDSTORE is off by default.** TB
   sends `ENABLE CONDSTORE` and `ENABLE UTF8=ACCEPT` as two commands, with `ID`
   between them. `mail.server.default.use_condstore` defaults to **false**. Even
   when it is on, `UseCondStore()` also needs `fUseModSeq`, which only becomes
   true after a SELECT returned `[HIGHESTMODSEQ]`. So on a fresh connection TB
   effectively never sends `ENABLE CONDSTORE` after login. CONDSTORE is turned on
   by `SELECT "x" (CONDSTORE)` instead. Plan 8.2.4 (one combined
   `ENABLE QRESYNC CONDSTORE UTF8=ACCEPT`, `imap.use_condstore` true) is a
   deliberate departure, so write it down in decision 0009 or the 8.2 walkthrough.
2. **Timeouts: APPEND is shorter, not longer.** The read/write timeout is
   `mailnews.tcptimeout` = 100 s. APPEND uses **100 / 5 = 20 s**. The connect
   timeout is 100 + 60 = **160 s**. A COPY or MOVE of more than 2400 messages
   gets `max(100, count / 40)` s. Timeouts are switched off (`PR_UINT32_MAX`)
   while a connection sits idle in the cache. Plan 8.2.5 says "a longer limit for
   APPEND". That is the opposite of TB.
3. **LIST-EXTENDED form.** TB sends `LIST (SUBSCRIBED) "" "<pat>" RETURN (SPECIAL-USE)`.
   `SUBSCRIBED` is a *selection* option there, and `RETURN (SPECIAL-USE)` is added
   only when SPECIAL-USE is advertised. TB never sends `RETURN (SUBSCRIBED ...)`.
   This matters in two ways:
   - The selection form also returns subscribed mailboxes that no longer exist,
     marked `\NonExistent`. TB keeps them as Noselect folders, and
     `test_listSubscribed.js` and `test_lsub.js` assert that `folder2` exists. With
     `RETURN (SUBSCRIBED)` they disappear.
   - TB's fake server only has `_LIST_SUBSCRIBED`, `_LIST_RETURN_SUBSCRIBED` and
     `_LIST_RETURN_CHILDREN`. It has no `_LIST_RETURN_SPECIAL_USE_SUBSCRIBED`, so
     the plan's command gets `BAD unknown LIST request options` from a straight
     port. The Rust fake must implement the combination.
4. **Zimbra fallback loses flags.** On a broken Zimbra version (see
   `GetListSubscribedIsBrokenOnServer`), TB sends plain `LSUB` *without* the LIST
   pass it uses on non-LIST-EXTENDED servers. LSUB attributes are empty on the
   fake, so `\Noselect` is lost, and the test asserts that.
5. **TB uses XLIST even when SPECIAL-USE is advertised.** The check is
   `XLIST && using_subscription`, and Gmail advertises both. The plan's "XLIST
   only without SPECIAL-USE" is a simplification and is fine.
6. **TB creates Trash on the server** if discovery finds none (delete model
   "move to trash", the default). It sends `LIST <trash>`, then `CREATE`, plus
   `SUBSCRIBE` when auto-subscribe is on, then `LIST` again.
   `test_imapTrashDiscovery.js` (`test_missingTrash`) expects exactly one CREATE
   on the first discovery and none on the second. Phase 8 must decide whether to
   copy this or skip it.
7. **Special-use attributes are parsed from every LIST/LSUB/XLIST reply**,
   whether or not SPECIAL-USE is advertised. The TB tests rely on this: the fake
   sends `\Trash` with no SPECIAL-USE capability.
8. **The Gmail limit of 10 and NOOP after 5 minutes idle are mrvmail
   inventions.** TB has neither. The limit is 5 for every server, and the only
   idle rule is the 29-minute drop.
9. **Name heuristics in TB only flag Inbox and Trash.** Trash is matched against
   the `trash_folder_name` pref, default `Trash`, case-insensitively. Sent,
   Drafts, Archives and Templates come from identity prefs, not names. The long
   alias lists (`Sent Items`, `Deleted Items`, `Junk E-mail`, ...) exist only for
   *display* localisation in `GetLocalizedNameInternal`. The plan's 8.5.2 name
   fallback is an mrvmail extension, so source its names from that list (below).
10. **A failed discovery never deletes folders.** In
    `test_imapOutOfStepResponse.js`, a response with the wrong tag kills the
    connection mid-setup, and `Archives` must survive. Reconcile only after a
    *complete* listing.
11. **NAMESPACE runs before `ENABLE UTF8=ACCEPT`** in TB order, so namespace
    prefixes arrive in modified UTF-7 even when later LIST replies are UTF-8. If
    we keep TB order, decode prefixes as MUTF-7, or move ENABLE ahead of
    NAMESPACE (both are allowed after login). Note this in the 8.2.4 walkthrough.

---

## `TB/mailnews/imap/src/nsImapCore.h`

**Studied:** the capability bits (`eIMAPCapabilityFlag`, a `uint64_t`) and the
mailbox `kXxx` box flags.

**Capability bits (exact values):**

| Bit | Name | Token |
|---|---|---|
| 0x1 | kCapabilityDefined | (set whenever any CAPABILITY was parsed) |
| 0x2 | kHasAuthLoginCapability | AUTH=LOGIN |
| 0x4 | kHasAuthOldLoginCapability | plain `LOGIN`: **on by default**, cleared by `LOGINDISABLED` |
| 0x8 | kHasXSenderCapability | XSENDER |
| 0x10 / 0x20 / 0x40 | kIMAP4 / kIMAP4rev1 / kIMAP4other | IMAP4 / IMAP4rev1 / any other `IMAP4*` (so IMAP4rev2 → other) |
| 0x80 | kNoHierarchyRename | X-NO-ATOMIC-RENAME, X-NON-HIERARCHICAL-RENAME |
| 0x100 | kACLCapability | ACL |
| 0x200 | kNamespaceCapability | NAMESPACE |
| 0x400 | kHasIDCapability | ID |
| 0x800 | kXServerInfoCapability | XSERVERINFO |
| 0x1000 | kHasAuthPlainCapability | AUTH=PLAIN |
| 0x2000 | kUidplusCapability | UIDPLUS |
| 0x4000 | kLiteralPlusCapability | LITERAL+ |
| 0x10000 | kHasLanguageCapability | LANGUAGE |
| 0x20000 | kHasCRAMCapability | AUTH=CRAM-MD5 |
| 0x40000 | kQuotaCapability | QUOTA |
| 0x80000 | kHasIdleCapability | IDLE |
| 0x100000 / 0x200000 | NTLM / MSN | AUTH=NTLM / AUTH=MSN |
| 0x400000 | kHasStartTLSCapability | STARTTLS |
| 0x800000 | kHasAuthNoneCapability | (internal) |
| 0x1000000 | kHasAuthGssApiCapability | AUTH=GSSAPI |
| 0x2000000 | kHasCondStoreCapability | CONDSTORE |
| 0x4000000 | kHasEnableCapability | ENABLE |
| 0x8000000 | kHasXListCapability | XLIST |
| 0x10000000 | kHasCompressDeflateCapability | COMPRESS=DEFLATE |
| 0x20000000 | kHasAuthExternalCapability | AUTH=EXTERNAL |
| 0x40000000 | kHasMoveCapability | MOVE |
| 0x80000000 | kHasHighestModSeqCapability | HIGHESTMODSEQ (non-standard token) |
| 0x1_0000_0000 | kHasListExtendedCapability | LIST-EXTENDED |
| 0x2_0000_0000 | kHasSpecialUseCapability | SPECIAL-USE |
| 0x4_0000_0000 | kGmailImapCapability | X-GM-EXT-1 |
| 0x8_0000_0000 | kHasXOAuth2Capability | AUTH=XOAUTH2 |
| 0x10_0000_0000 | kHasClientIDCapability | CLIENTID |
| 0x20_0000_0000 | kHasUTF8AcceptCapability | UTF8=ACCEPT **or** UTF8=ONLY |

TB has no bits for QRESYNC, CHILDREN, BINARY, LITERAL-, SASL-IR, LIST-STATUS or
IMAP4rev2. Our `Capabilities` adds those (plan 8.2.2). TB has no AUTH=OAUTHBEARER
bit either.

**Mailbox box flags (`kXxx`, used between the parser and the folder code):**
`kMarked` 0x1, `kUnmarked` 0x2, `kNoinferiors` 0x4, `kNoselect` 0x8,
`kImapTrash` 0x10 (Trash found by name), `kJustExpunged` 0x20,
`kPersonalMailbox` 0x40, `kPublicMailbox` 0x80, `kOtherUsersMailbox` 0x100,
`kNameSpace` 0x200 (this mailbox *is* a namespace), `kNewlyCreatedFolder` 0x400,
`kImapDrafts` 0x800, `kImapSpam` 0x1000, `kImapSent` 0x2000, `kImapInbox` 0x4000,
`kImapAllMail` 0x8000, `kImapXListTrash` 0x10000 (`\Trash` attribute),
`kNonExistent` 0x20000, `kSubscribed` 0x40000, `kRemote` 0x80000,
`kHasChildren` 0x100000, `kHasNoChildren` 0x200000, `kImapArchive` 0x400000.
Delimiter sentinels: `kOnlineHierarchySeparatorUnknown` `'^'`,
`kOnlineHierarchySeparatorNil` `'|'`.

**Copy:** the capability list as `bitflags` (by name, not TB's bit values). Keep
the defaults "LOGIN allowed unless LOGINDISABLED" and "UTF8=ONLY counts as
UTF8=ACCEPT".
**Simplify:** a `RemoteMailbox` with an `attributes: BTreeSet<Attr>`, plus
separate `subscribed` and namespace-kind fields, replaces the `kXxx` box-flag
word.
**Skip:** XSENDER, XSERVERINFO, LANGUAGE, NTLM, MSN, GSSAPI, CLIENTID (off by
default in TB).

---

## `TB/mailnews/imap/src/nsImapProtocol.cpp`

**Studied:** `EstablishServerConnection`, `ProcessCurrentURL` (the login part),
`StartTLS`, `Capability`, `ID`, `EnableCondStore`, `EnableUTF8Accept`,
`StartCompressDeflate`, `BeginCompressing`, `ProcessAfterAuthenticated`,
`ChooseAuthMethod`, `MarkAuthMethodAsFailed`, `ResetAuthMethods`, `AuthLogin`,
`TryToLogon`, `SendDataParseIMAPandCheckForNewMail`, `CreateNewLineFromSocket`,
`LoadImapUrlInternal` (timeouts), `DiscoverMailboxList`,
`GetNamespaceRootToList`, `DiscoverMailboxSpec`, `MailboxDiscoveryFinished`,
`GetListSubscribedIsBrokenOnServer`, `Lsub`, `List`, `OnStatusForFolder`,
`IsBusy`, `CanHandleUrl`, `UseCondStore`, `UseCompressDeflate`, `SelectMailbox`
(the CONDSTORE part), `CreateMailbox` and `DeleteMailbox`.

### Greeting (`EstablishServerConnection`)
- `* OK`: if the socket type is **not** STARTTLS and the greeting starts with
  `* OK [CAPABILITY`, the text up to `]` is parsed as a CAPABILITY reply. Under
  STARTTLS the greeting capabilities are **ignored**, because they could have
  been injected before TLS.
- `* PREAUTH`: under STARTTLS → alert "server disconnected" and drop (possible
  MITM). Otherwise → authenticated state, `CAPABILITY` if none known yet, fail if
  there is no IMAP4/IMAP4rev1/IMAP4other bit, then `ProcessAfterAuthenticated`.
- `* BYE`: fail. Show the server's BYE text **only when not STARTTLS**. Under
  STARTTLS show the generic "has disconnected" alert.

### Login sequence (`ProcessCurrentURL`, not-authenticated branch)
1. `CAPABILITY` if no capabilities are known **and** the socket type is not
   STARTTLS.
2. Fail if (no caps and not STARTTLS) or (caps without any IMAP4 bit, which
   gives the "not IMAP4" alert).
3. STARTTLS (`alwaysSTARTTLS`): send `STARTTLS` **without checking** that it is
   advertised. `StartTLS()` reads lines, throws away anything that isn't
   `<tag> OK `, `<tag> NO ` or `<tag> BAD `, and stops on one of them or when the
   read times out. On OK it starts the TLS handshake, then **drains and discards**
   every byte already in the socket and line buffer (pre-TLS injection defence),
   resets the parser's caps, ID and alert state (`ResetStateAfterStartTLS`) and
   sends `CAPABILITY`. If that returns no capabilities, the connection fails.
   Courier quirk: if the post-TLS CAPABILITY lacks STARTTLS, TB adds the bit back
   so later connections still try STARTTLS. NO/BAD on STARTTLS → fail at once
   and close the transport (the test checks for under 30 s, no socket timeout).
4. `TryToLogon()`, run under a per-server "logon exclusive" lock so that several
   connections don't each try an outdated password (bug 1862111). Then
   `ProcessAfterAuthenticated()` runs *after* the lock is released.
5. On a transport error after the greeting (NET_RESET, NET_TIMEOUT, stream
   closed, NET_INTERRUPT), the URL is **retried once** (`m_retryUrlOnError`),
   except a timeout during online copy or move.

### Auth (`ChooseAuthMethod`, `TryToLogon`, `AuthLogin`)
- Available = server caps & pref methods & ~failed. Order tried: EXTERNAL >
  GSSAPI > CRAM-MD5 > NTLM > MSN > XOAUTH2 > PLAIN > AUTH=LOGIN > LOGIN command.
- Pref auth method → candidate set: cleartext (3, the default) = LOGIN cmd |
  AUTH=LOGIN | PLAIN. encrypted (4) = CRAM-MD5. secure (8) = CRAM | GSSAPI |
  NTLM | MSN. OAuth2 (10) = XOAUTH2.
- If no pref method matches the server's caps at all, TB alerts with a specific
  hint (switch to encrypted or plaintext) and doesn't try. Otherwise, when every
  method has failed, it resets the failed set once and tries again.
- The loop: get the password (not for GSSAPI, EXTERNAL or XOAUTH2), then
  `AuthLogin`. On failure: stop on a transport failure (no prompt, the retry path
  takes over); stop on `[UNAVAILABLE]` (no password prompt); otherwise mark the
  method failed and choose the next. When all have failed: GSSAPI-only or OAuth2
  → alert and stop. Otherwise prompt Retry / Cancel / New password, and **only
  if interactive**.
- `AuthLogin` details to copy:
  - **Clear the previous challenge** before each method
    (`PR_FREEIF(fAuthChallenge)`). That is the stale-challenge fix.
  - If a method gives up while the server still waits for client input, send a
    line containing only `*` to cancel the exchange before trying the next one.
  - CRAM-MD5: `authenticate CRAM-MD5`. If the server answers tagged OK **without
    a challenge**, fail that method (no crash, no digest sent). The digest
    response is base64 of `user<SP>hex(hmac_md5)`, with the user truncated to
    255 bytes.
  - PLAIN: `authenticate PLAIN`, then on `+` send base64 of
    `\0user\0pass` (each part truncated to 255 bytes). If the server sends `+`
    again, resend the same string **once**, then fail (so a resend request never
    loops).
  - AUTH=LOGIN: base64 user, then base64 password, each on its own `+`.
  - LOGIN command: `login "user" "pass"` with `\` and `"` escaped. The password
    is converted *lossily to ASCII*. Don't copy that; use a literal or UTF-8 when
    needed.
  - EXTERNAL: `authenticate EXTERNAL <base64 user>`. On failure the bit is
    removed from the caps.
- `m_capabilityResponseOccurred` is reset before login. If no
  `[CAPABILITY ...]` came with the auth OK, `ProcessAfterAuthenticated` sends
  `CAPABILITY` again. The tests' transcripts show `capability, authenticate PLAIN,
  capability, list, lsub`.

### After login (`ProcessAfterAuthenticated`), exact order
1. `CAPABILITY`, if none arrived during auth.
2. (Netscape/XSERVERINFO admin URLs: **skip**.)
3. `NAMESPACE`, if advertised **and** `override_namespaces` (default true)
   **and** not already fetched this session. It is sent once per host per
   session (`fGotNamespaces`).
4. `COMPRESS DEFLATE`, if advertised and `use_compress_deflate` (default true)
   and not already requested on this connection. The comment says this happens
   after login because IMAP proxies (perdition, nginx) speak IMAP until login and
   then hand off to the backend.
5. `ENABLE CONDSTORE`, if ENABLE is advertised and `UseCondStore()` (pref and
   CONDSTORE cap and `fUseModSeq`; see finding 1).
6. `ID ("name" "<app>" "version" "<ver>")`, if ID is advertised and
   `send_client_info` (default true). Only name and version are sent. The raw
   paren-group reply is stored as the server ID pref, and only when it is
   non-empty.
7. `ENABLE UTF8=ACCEPT`, if `allow_utf8_accept` (default true) and **both**
   ENABLE and UTF8=ACCEPT are advertised. UTF-8 mode is on only if the reply
   carried `* ENABLED ... UTF8=ACCEPT`.
8. Later in `ProcessCurrentURL`: the Trash path is encoded as MUTF-7 unless
   UTF-8 is on; `LANGUAGE` if advertised; then folder discovery if it hasn't
   happened yet this session.

### COMPRESS (`StartCompressDeflate`, `BeginCompressing`)
- On tagged OK, wrap both streams. **Before** creating the inflater, take
  whatever is left in the line buffer (`TakeUnreadData`) and feed it to the
  inflater first. Dovecot flushes an empty deflate block right after its OK, in
  the same TCP segment, and without this step those bytes would be parsed as
  plain text in front of the next response.
- Inflate and deflate are **raw DEFLATE** (RFC 1951, zlib window bits −15). The
  writer uses `Z_SYNC_FLUSH` after every write.
- If wrapping fails, the connection is dead: kill it (it can't continue
  uncompressed).
- A NO to COMPRESS just continues uncompressed (only OK triggers wrapping).

### Lines and errors (`CreateNewLineFromSocket`, `nsMsgLineStreamBuffer`)
- Lines split on **LF**. A CR before the LF is stripped. NUL bytes inside a line
  become spaces (the buffer keeps the raw NULs for `TakeUnreadData`).
- `mailnews.max_response_line_length` (64 MiB) is measured **without** the
  trailing CR/LF. A line exactly at the limit passes. One byte over fails with
  `NS_ERROR_ILLEGAL_INPUT`. A partial line that already exceeds the limit fails
  early, before its LF arrives. Literals are read line by line through the same
  buffer, so the limit applies to each physical line.
- Error mapping: unknown host, connection refused, timeout ("imapNetTimeoutError"),
  reset/closed ("server disconnected" or "dropped connection"), TLS (overridable
  certificate errors keep the security info for the override dialog).

### Unexpected tags
- `ParseIMAPandCheckForNewMail`: if the tagged line's tag isn't the current
  command's tag (`fUnexpectedTag`, set in `response_done`), **close the
  connection** and fail the URL. Later responses can't be trusted. The parser
  never pipelines, except IDLE and AUTHENTICATE continuations.

### Discovery (`DiscoverMailboxList`), exact command order
1. Reset "Trash exists" for the host.
2. If XLIST **and** `using_subscription`: `xlist "" "%"`, then
   `xlist "" "%<sep>%"`, where `<sep>` is the delimiter learned from the INBOX
   entry of the first XLIST. This records special flags by mailbox name
   (`m_specialXListMailboxes`), and later LIST and LSUB entries OR them in.
   (Gmail.)
3. For each namespace in list order (personal, other users, public, in the order
   the NAMESPACE reply gave them):
   - If `GetNamespaceRootToList(ns)` gives a root: list the root, with errors
     ignored.
   - Then list `prefix + "*"`.
   - "List" means:
     - Using subscription with LIST-EXTENDED: `list (subscribed) "" "<pat>"`,
       plus ` return (special-use)` when SPECIAL-USE is advertised, **unless**
       Zimbra is broken, in which case `lsub "" "<pat>"`.
     - Using subscription without LIST-EXTENDED: `list "" "<pat>"` with the
       state set to "store flags only" (fills `m_standardListMailboxes`), then
       `lsub "" "<pat>"`. Every LSUB entry ORs in the LIST flags, and an LSUB
       entry **not seen in LIST gets `\Noselect`** (subscribed but gone).
     - Not using subscription: `list "" "<pat>"`, or `xlist` if XLIST is
       advertised.
   - The server directory pref (`server_sub_directory`) is prepended to patterns
     (`AddOnlineDirectoryIfNecessary`).
4. `list "" "INBOX"`, always (`fShouldAlwaysListInbox` is hard-wired true).
5. `MailboxDiscoveryFinished`: if no Trash was found and the delete model is
   move-to-trash and subscription is in use and there is a personal namespace,
   send `list "" "<trash path>"`. If still none: `create "<trash>"` (plus
   `subscribe` if auto-subscribe) and `list` it. If CREATE fails, TB *pretends*
   Trash exists so it won't try again. Then `DiscoveryDone` runs.
6. ACL: `MYRIGHTS` for each newly discovered folder when ACL is advertised
   (Phase 18).

`GetNamespaceRootToList(ns)`: false for other-users namespaces, when a server
directory is set, or when the prefix is shorter than 2. Otherwise root = prefix
minus its last character. It is listed only if root isn't `inbox`
(case-insensitive), `ns.IsRootMailbox(root)` holds (prefix = root + delimiter),
and no *earlier* non-other-users namespace has a prefix that root starts with.
An empty personal prefix `""` matches everything, so with `"" + "shared/"` the
root `shared` comes from the personal `*` listing instead.

`gHideUnusedNamespaces` (pref `mail.imap.hide_unused_namespaces`, true): no
synthetic Noselect folder per namespace in the normal tree. The subscribe dialog
path (`DiscoverAllAndSubscribedBoxes`) LSUBs and LISTs every namespace.

### Per-mailbox discovery (`DiscoverMailboxSpec`)
- OR in the XLIST special flags recorded for this name.
- Trash: if the mailbox has `\Trash` (`kImapXListTrash`) or `kImapTrash`, mark
  "Trash exists". Otherwise, when there is a personal namespace, the delete model
  is move-to-trash and no Trash exists yet, compare the mailbox's canonical name
  **case-insensitively** with the `trash_folder_name` pref (default `Trash`).
  A relative pref is resolved into the personal namespace the same way CREATE
  would resolve it (`INBOX.` + `Trash`). A match gets `kImapTrash`.
- An empty name (the root) isn't discovered. Mailboxes found while creating a
  folder get `kNewlyCreatedFolder`.

### Zimbra (`GetListSubscribedIsBrokenOnServer`)
- Only applies when the stored server ID contains `"NAME" "Zimbra"`
  (case-insensitive).
- The version is the text after `"version" "`. It is compared with
  `mozilla::Version`: broken when **version < `7.2.3_` or
  `8.0.0_` ≤ version < `8.0.3_`**.
- Bug: the substring length passed is an absolute index, so the "version" string
  runs past the closing quote. `mozilla::Version` ignores the trailing junk.
  Parse it properly in Rust: take the value of the `version` key from the parsed
  ID list.
- `_` sorts *before* `_GA_…`, so `7.2.3_GA_2790` ≥ `7.2.3_` (fixed) and
  `7.2.2_GA_2790` < `7.2.3_` (broken). Test cases: 6.3.1 broken, 7.2.2 broken,
  7.2.3 ok, 8.0.2 broken, 8.0.3 ok, 9.0.0 ok. Our check: numeric
  `(major, minor, patch)` < (7,2,3) or in [(8,0,0), (8,0,3)).
- Only the LIST (SUBSCRIBED) choice in `Lsub()` reads this. Nothing else does.

### STATUS (`OnStatusForFolder`)
- On the folder that is currently selected, send **NOOP instead of STATUS**
  (RFC 3501 says STATUS shouldn't be used on the selected mailbox).
- Otherwise `STATUS "<box>" (UIDNEXT MESSAGES UNSEEN RECENT)`. TB does not ask
  for UIDVALIDITY. If EXISTS or RECENT arrived for the selected mailbox during
  STATUS, treat it like an IDLE wake-up.
- `GetMyRightsForFolder` skips Noselect folders. STATUS skipping happens at the
  folder level (`test_dontStatNoSelect.js`).

### Mailbox names in commands
- `CreateEscapedMailboxName` = quoted string with `\` and `"` escaped. TB
  **always** uses quoted strings (never literals) for mailbox names and LIST
  patterns. With UTF8=ACCEPT the raw UTF-8 goes inside the quotes. Otherwise the
  name is MUTF-7.
- `SelectMailbox`: `select "<name>"` plus ` (CONDSTORE)` when `UseCondStore()`.
- `DeleteMailbox` and `RenameMailbox` send `CLOSE` first if this connection has
  that folder selected ("some UW servers don't like you deleting a folder you
  have open").
- `CreateMailbox`: on failure, `LIST` the parent so TB learns `\Noinferiors` and
  stops trying.

### Other quirks seen while grepping
- Courier: a NOOP after APPEND clears Courier's confusion about recently
  appended messages (Phase 18).
- Cyrus: ignores the "INBOX.Trash" pattern constraint when emptying Trash, so
  check that only children are deleted (Phase 18).
- Cyrus SASL may send zero-length GSSAPI tokens (skip).
- Gmail: when `\Deleted` is set, move the message to `[Gmail]/Trash` (Phase 19).

**Copy:** the greeting rules, STARTTLS hardening, auth order and recovery, the
after-login order (with the departures noted above), compress buffering,
unexpected-tag kill, discovery order, the namespace root rule, LSUB-not-in-LIST
→ Noselect, the Zimbra rule, NOOP-instead-of-STATUS and the escaping rules.
**Simplify:** one async task per connection, not a thread plus URL queue.
Discovery becomes a pure `ListPlan` built from caps, namespaces and settings;
the "hierarchy name state" machine becomes separate calls whose results are
merged.
**Skip:** XSERVERINFO and Netscape, LANGUAGE, CLIENTID, NTLM, MSN, GSSAPI, the
subscribe-dialog discovery, ACL refresh (Phase 18), the logon lock (keep the
idea: one login at a time per account in the pool), and the interactive prompt
loop (mrvmail sets `NeedsAuth` instead).

---

## `TB/mailnews/imap/src/nsImapServerResponseParser.cpp`

**Studied:** `ParseIMAPServerResponse`, `response_data`, `resp_text_code`,
`capability_data`, `namespace_data`, `id_data`, `enable_data`, `mailbox_data`,
`mailbox_list`, `mailbox`, `numeric_mailbox_data`, `msg_fetch` (UID and MODSEQ),
`msg_fetch_literal`, `response_done` and `ResetStateAfterStartTLS`.

### Before authentication
- `response_data`: while not authenticated, untagged replies other than `OK`,
  `NO`, `BAD`, `BYE` and `CAPABILITY` are **skipped** (RFC 9051 §3.1). That
  covers `LIST`, `FETCH`, `MYRIGHTS` and so on (`test_imapPreAuthUntaggedIgnored.js`).
- `resp_text_code`: while not authenticated, only `ALERT]`, `UNAVAILABLE]` and
  `CAPABILITY` codes are processed. Everything else is skipped.
- `UNAVAILABLE` sets `fServerUnavailable`, which stops password prompts.
  `ALERT` text is shown, de-duplicated against the last alert.

### Capability parsing
- Every CAPABILITY reply (untagged or a `[CAPABILITY ...]` code) **replaces** the
  whole set. It starts from `Defined | OldLogin`. Tokens are matched
  case-insensitively and a trailing `]` is cut. The result is committed to the
  server object (`SetCapability`, which also sets `isGMailServer` from
  X-GM-EXT-1).

### Response codes worth keeping
`PERMANENTFLAGS`: an empty list keeps the FLAGS-derived settable flags ("in case
the server is broken"). Also `READ-ONLY`, `READ-WRITE`, `UIDVALIDITY` (resets the
highest UID seen), `UNSEEN` (the *sequence number of the first unseen message*,
not a count), `UIDNEXT`, `APPENDUID`, `COPYUID`, `HIGHESTMODSEQ` (sets
`fUseModSeq`), `NOMODSEQ` (clears it) and `CAPABILITY`. Unknown codes are eaten
up to `]` or end of line.

### `namespace_data`
- Three groups in order: personal, other users, public. Each is `NIL` or
  `(("prefix" "delim")...)`. The delimiter is a quoted char or `NIL` (stored as
  `\0`). Extension data inside a namespace entry is skipped. Several namespaces of
  one type are allowed.
- Multiple-line padding: `fAtEndOfLine` tokens are skipped between groups.
- Only committed if the whole reply parsed. Otherwise the uncommitted
  namespaces are flushed.

### `id_data`
- `* ID NIL` → nothing stored. `* ID (...)` → the raw paren group text is
  stored. **Anything else** (for example `* ID ` with nothing after it) is
  malformed per RFC 2971 §3.2 but **must not fail the command**; the server ID
  stays unset (`test_imapIDNoParenGroup.js`).
- Note: the `'I'` branch of `response_data` sends *any* untagged token starting
  with I to `id_data`.

### `enable_data`
Only `UTF8=ACCEPT` in `* ENABLED` is recorded (`fUtf8AcceptEnabled`). We also
need CONDSTORE and QRESYNC there.

### `mailbox_list` (LIST, LSUB and XLIST replies)
- Attributes are matched case-insensitively **by prefix**, with TB's lengths
  (for example `\Remot` would match `\Remote`). Use exact matches in Rust.
- `\Noinferiors` → Noinferiors, **plus HasNoChildren when LIST-EXTENDED is
  advertised** (RFC 5258).
- `\Noselect`; `\NonExistent` → NonExistent **and** Noselect (RFC 5258).
- `\Drafts`, `\Trash` (→ `kImapXListTrash`), `\Sent`, `\Spam` or `\Junk` (→
  Spam), `\Archive`, `\All` or `\AllMail` (→ AllMail), `\Inbox`, `\Subscribed`,
  `\Remote`, `\HasChildren`, `\HasNoChildren`, `\Marked` and `\Unmarked` are
  recognised. Other attributes (`\Flagged`, `\Important`) are ignored.
- **These are parsed for every reply type, whatever the capabilities.**
- Delimiter: a quoted char (`"\\"` handled as an escaped char) or NIL (→ `'|'`).
  Literal delimiters aren't handled ("almost impossibly unlikely").

### `mailbox` (the name)
- A name equal to `INBOX` (case-insensitive, quoted or not) → `INBOX`.
- **XLIST `\Inbox` → the name is forced to `INBOX`**, whatever the localised
  name was (the Gmail localised inbox).
- The namespace delimiter is learned from the first mailbox listed in a
  namespace whose delimiter isn't known yet.
- The namespace type flags (Personal, Public, OtherUsers) are set from
  `GetNamespaceForMailbox(name)`.

### Zimbra UID/MODSEQ quirk (`msg_fetch`)
- After `UID`, if the token's last character is neither `)` nor a digit, and the
  token is longer than 6 characters and ends with `MODSEQ`, then it is
  "pre-5.08 Zimbra omitting a space between the UID and MODSEQ". Parse the number
  and re-scan from the `MODSEQ` part. Fixture: `* 1 FETCH (UID 5MODSEQ (7) FLAGS ())`.
- `MODSEQ (n)` updates the highest modseq seen. A missing `)` is a syntax error.

### Large sequence numbers
- `numeric_mailbox_data` reads the number with `atoi` and uses it as an index
  into the flag state with bounds checks (`GetUidOfMessage(index − 1)`). Sequence
  numbers of 16777217 and 1073741823 arriving in authenticated (not selected)
  state must not crash or allocate (`test_imapHugeFetchIndex.js`). In Rust:
  never size a buffer from a sequence number, and ignore FETCH when nothing is
  selected.

### CRLF split (`msg_fetch_literal`)
- This applies to **chunked partial fetches** (`BODY[]<start.count>`), so it
  matters most in Phase 9. When a chunk boundary falls between the `\r` and `\n`
  inside the literal content, TB re-adds the `\n` to the last line of chunk X and
  drops the lone `\n` line at the start of chunk X+1 (`fNextChunkStartsWithNewline`).
  The fake server sends `\r\n` instead of `\n` there (its LF munging), and the
  parser handles both. The aim is to keep signed messages byte-exact.
- For the Phase 8 library choice the lesson is: framing must work for any split
  of the byte stream (mid-CRLF, mid-literal-length `{12` / `3}`, mid-literal
  body). The literal byte count is authoritative and line boundaries inside a
  literal mean nothing. TB's line-based reader only gets away with it by counting
  `strlen` of the lines.

### Other
- `ResetStateAfterStartTLS` clears caps, the UTF-8 flag, the server ID,
  `fServerUnavailable` and the admin URLs.
- `response_done` with a foreign tag → `fUnexpectedTag` and the connection drops.
- An untagged `X…` reply is ignored only when no URL is running (an IDLE
  leftover). Otherwise it is a syntax error.

**Copy:** the pre-auth filter, the attribute mapping and its implications, the
INBOX normalisation, malformed-ID tolerance, the Zimbra token split (as a codec
quirk or a pre-parse fix-up), the bounds on sequence numbers, and the line
limit.
**Simplify:** the tokenizer and grammar come from the 8.1 library. Each quirk
becomes a byte fixture in `quirks_framing.rs` / `quirks_zimbra.rs`.

---

## `TB/mailnews/imap/src/nsImapIncomingServer.cpp`

**Studied:** `GetMaximumConnectionsNumber`, `ConnectionTimeOut`,
`GetImapConnection`, `CreateProtocolInstance`, `PossibleImapMailbox`,
`OnlineFolderDelete`, `DiscoveryDone`, `SetCapability` and `SetServerID`. Also
read for context: `nsImapProtocol::IsBusy` and `CanHandleUrl`.

### Limits and expiry
- `GetMaximumConnectionsNumber`: pref `max_cached_connections`. If it is > 0, use
  it. If it is missing, failed or 0 → **5**. If it is negative → **1**. The
  normalised value is written back. There is no default in `mailnews.js`, so it
  is effectively 5 (`test_dontStatNoSelect.js` asserts 5).
- `ConnectionTimeOut`: pref `timeout` (minutes). If it is ≤ 0 or > 29, use
  **29** (and write it back). A connection idle for ≥ the limit is removed and
  killed. This is checked lazily, each time `GetImapConnection` scans the cache.
  The last-active time is updated when a URL runs and when IDLE data arrives.

### Choosing a connection (`GetImapConnection`)
Scan the cache **newest first** and stop early on the first "can run now" or
"must wait":
1. Drop dead or timed-out connections.
2. `CanHandleUrl`:
   - Selected-state URLs (folder status, delete or rename folder, move
     hierarchy and APPEND are treated as selected-state too) can use a connection
     that is selected on (or busy *about to select*) the same folder. INBOX is
     compared case-insensitively, other names case-sensitively. If that
     connection is idle → **run now**. If it is busy → **must wait** (the URL is
     queued behind it, and no second connection is opened on that folder).
   - Authenticated-state URLs: any idle connection can run them. Subscription
     URLs queue behind a running subscription URL.
3. A connection that isn't busy and can't take the URL becomes the "free"
   candidate **unless it is the INBOX connection** (selected on INBOX), except
   when max ≤ 1. Among candidates, prefer one with **no selected mailbox**.

Then: run now → that connection. Must wait → queue. Otherwise **create a new
connection if count < max and (there is no free connection or the URL needs
selected state)**. Otherwise use the free connection. Otherwise queue. The cache
count is re-read after dead connections are removed, so a cache full of dead
connections still allows new ones.

`IsBusy`: "INBOX connection" = in selected state with the selected name equal to
`inbox` case-insensitively.

### `PossibleImapMailbox(path, delimiter, boxFlags)` (the canonical path uses `/`)
- A trailing `/` is dropped. If the path is then empty, fail (so `"/"` is
  rejected; `test_mailboxes.js` checks it doesn't crash). A trailing delimiter
  also sets `explicitlyVerify` unless the mailbox is a namespace ("what we did in
  4.x … to get the \NoSelect flag" for UW).
- The **first path component** equal to INBOX in any case is rewritten to
  `INBOX` (`inbox/sub` → `INBOX/sub`).
- An INBOX with a NIL delimiter gets the default delimiter `/`.
- A missing parent is created recursively as **Noselect**, inheriting only the
  namespace-type flags.
- An existing folder that was Noselect and is now selectable counts as "new" (so
  its ACL is fetched).
- `kImapTrash` sets the Trash flag only under the move-to-trash model.
  `SetBoxFlags` then maps the rest.
- Online name: `\Inbox` (Gmail XLIST) → online name **`INBOX`** ("GMail gives us
  a localized name for the inbox but doesn't let us select that localized name").
  Otherwise the canonical path with `/` swapped back to the server delimiter.
- Display name = the leaf, MUTF-7 decoded (UTF-8 when UTF8=ACCEPT is on).

### `OnlineFolderDelete`
Drops one trailing `/` (servers that list a mailbox with a trailing delimiter),
looks the folder up by canonical name and propagates the delete from its parent.
A folder with no parent (already gone) is a no-op.

### `DiscoveryDone` (TB's reconcile step)
1. Each identity reconciles its special folders (prefs win, then the
   server-flagged folder; see `nsMsgIdentity::ReconcileSpecialFolders`: Sent,
   Drafts, Archive (if archiving is enabled), Templates).
2. Unverified folders (local but not seen in this discovery): skip `Virtual`.
   If not using subscription, or `explicitlyVerify`, or the folder has
   subfolders of which at least one *is* verified → run an explicit `LIST` on it
   (namespaces excluded). Otherwise remove it locally.
3. Then make sure **at most one** folder carries the Trash flag, and sync the
   `trash_folder_name` pref (stored as UTF-8 even for MUTF-7 servers; see
   `test_mutf7TrashPref`).

### Server ID
`SetServerID` stores the raw ID reply in the server pref `serverIDResponse`.

**Copy:** the limit normalisation (0 → 5, negative → 1), the 29-minute clamp,
the checkout order (same folder → free not-INBOX with nothing selected
preferred → new under the limit → free → queue), "never open a second connection
for a folder that's busy on another one", INBOX naming, missing parents as
Noselect, the trailing-delimiter drop, the Gmail INBOX online name, and
at-most-one Trash.
**Simplify:** the URL queue becomes a FIFO `Notify`/semaphore in `ImapPool`.
`explicitlyVerify` re-LIST becomes "trust the complete listing". Our reconcile
is keyed by full remote path, so stale parents simply disappear.

---

## `TB/mailnews/imap/src/nsImapNamespace.cpp`

**Studied:** the `nsImapNamespace` constructor, `MailboxMatchesNamespace`,
`IsRootMailbox`, and `nsImapNamespaceList::AddNewNamespace`,
`GetDefaultNamespaceOfType`, `GetNamespaceForMailbox` and
`SuggestHierarchySeparatorForNamespace`. Also `nsImapHostSessionList` for how
namespaces from prefs are persisted.

- `MailboxMatchesNamespace(box)` returns the match length or −1:
  - An empty prefix → 0 (matches everything).
  - Box starts with the prefix (**case-sensitive** `strstr == box`) → prefix
    length.
  - Box empty → −1.
  - Box is the namespace's root mailbox → length of box.
- `IsRootMailbox(box)`: false for an empty prefix. If the prefix doesn't end in
  the delimiter, box == prefix. Otherwise box == prefix without its last
  character.
- `GetNamespaceForMailbox(box)`: `INBOX` (case-insensitive) → the *default
  personal* namespace. Otherwise the longest match, iterating the list **from the
  end**, with a strict `>`, so on a tie the namespace added *later* wins. That
  handles nested namespaces (`Public/` and `Public/Users/`).
- `GetDefaultNamespaceOfType(t)`: the first namespace of that type with an
  **empty prefix**, else the first of that type.
- `AddNewNamespace`: a namespace from the server removes every namespace that
  came from prefs, and any exact duplicate (same prefix, type and delimiter).
- Without NAMESPACE (or with no prefs): personal `""` from prefs, delimiter
  unknown until the first LIST fills it in (`m_delimiterFilledIn` false for pref
  namespaces).
- Prefs persistence: `namespace.personal`, `namespace.public` and
  `namespace.other_users` hold comma-joined quoted prefixes (`"a,","b"`).
  `UnserializeNamespaces` splits on `,`, so a comma inside a prefix breaks it. The
  test only checks the raw pref is kept. We store `imap.namespaces` as JSON, so
  we have no such bug. Port the test as a JSON round trip.

**Copy:** all of the matching rules, including the INBOX special case and the
tie order.
**Simplify:** `NamespaceList { entries: Vec<Namespace{kind, prefix, delimiter:
Option<char>}> }`, from the server only. Pref overrides are not needed in Phase 8.

---

## `TB/mailnews/imap/src/nsImapMailFolder.cpp`

**Studied:** `SetBoxFlags`, and `mLockedFlags` together with
`nsMsgDBFolder::SetFlags`, `ClearFlag` and `ToggleFlag`.

`SetBoxFlags(box)` starts from the folder's **current** flags:
- Always sets `ImapBox`.
- **Mirrors** (sets or clears): `ImapNoinferiors` ← `\Noinferiors`,
  `ImapNoselect` ← `\Noselect`, `ImapPublic`, `ImapOtherUser`, `ImapPersonal`
  from the namespace type.
- **Only ORs, never clears**: `Drafts` ← `\Drafts`, `Junk` ← `\Junk` or `\Spam`,
  `SentMail` ← `\Sent`, `Inbox` ← `\Inbox`.
- `\Trash` → `Trash` **only under move-to-trash and only if no folder on the
  account has Trash yet**.
- `\All` or `\AllMail` → `Archive | AllMail`. `\Archive` → `Archive`.
- Then `mLockedFlags = newFlags & SpecialUse`, where SpecialUse = Inbox | Drafts
  | Trash | SentMail | Templates | Junk | Archive | Queue. `SetFlags` always ORs
  the locked flags back in, and `ClearFlag` and `ToggleFlag` ignore locked bits.
  So server-designated roles can't be removed locally.

**Copy:** the mapping, the one-Trash rule, AllMail → Archive|AllMail, and
"server roles are locked".
**Decide:** TB never clears a special-use flag when the server stops reporting
it (OR only). Because our reconcile recomputes flags from the listing, we need
our own rule: recompute the server-derived roles each refresh, and keep the
user-chosen roles from the copies settings (`mLockedFlags`-like) separately.

---

## `TB/mailnews/base/public/nsMsgFolderFlags.idl`

Already mirrored in `mrv-types` (Phase 4). Values to double-check: Newsgroup
0x1, Mail 0x4, Directory 0x8, Elided 0x10, Virtual 0x20, Trash 0x100, SentMail
0x200, Drafts 0x400, Queue 0x800, Inbox 0x1000, ImapBox 0x2000, Archive 0x4000,
AllMail 0x8000, ImapPersonal 0x80000, ImapPublic 0x100000, ImapOtherUser
0x200000, Templates 0x400000, PersonalShared 0x800000, ImapNoselect 0x1000000,
ImapNoinferiors 0x4000000, Offline 0x8000000, OfflineEvents 0x10000000, CheckNew
0x20000000, Junk 0x40000000, Favorite 0x80000000. **SpecialUse = Inbox | Drafts
| Trash | SentMail | Templates | Junk | Archive | Queue** (AllMail is *not* in
it).

---

## `TB/mailnews/base/src/nsMsgDBFolder.cpp`

**Studied:** `AddSubfolder` (names under the root), `GetLocalizedNameInternal`,
`GetSortOrder`, and `ClearFlag`, `SetFlags` and `ToggleFlag` (locked flags).

- `AddSubfolder` on the server root, matched case-insensitively, rewrites the
  case of the name and sets flags: `inbox` → `Inbox` + Inbox flag;
  `unsent messages` → Queue; `drafts`, `sent`, `templates` and `archives` → case
  fixed only, **no flag**; `trash` → `Trash` + Trash flag.
- Display aliases (`GetLocalizedNameInternal`, used only for display, and only
  when the folder already has the flag): Sent = `sent`, `sent mail` (Gmail),
  `sent items` (Thundermail), `outbox` (French providers). Drafts = `drafts`,
  `draft` (Yahoo). Templates = `templates`. Trash = `trash`, `bin` (Gmail),
  `deleted`, `deleted items` (Thundermail, Office 365). Queue =
  `unsent messages`, `outbox` (Exchange). Junk = `junk`, `junk mail`,
  `junk email` (Exchange), `spam` (Gmail), `bulk` (Yahoo). Archive = `archives`,
  `archive` (Yahoo, Office 365). AllMail → always the localised "All Mail". The
  inbox is shown localised only when the name is `inbox`.
- `GetSortOrder` (when no user sort order is set): Inbox 0, Drafts 1, Templates
  2, SentMail 3, Archive 4, Junk 5, Trash 6, Virtual 7, Queue 8, others 9. The
  first matching flag wins, in that order.

**Copy:** the sort ranks, and the alias list as the source for the 8.5.2 name
fallback. Plan additions not in TB: `Sent Messages` and `Deleted Messages`
(Apple, Dovecot defaults); keep them, but mark them as ours.

---

## `TB/mailnews/base/src/FolderUtils.sys.mjs`

**Studied:** `compareFolders`, `getFolderIcon`, `getSpecialFolderString` and
`folderNameCollator`.

- `compareFolders(a, b)` = `a.sortOrder − b.sortOrder`, then
  `Intl.Collator(undefined, { numeric: true })` on the **localised name**.
  Numeric collation means "Folder 2" sorts before "Folder 10". `icu_collator`
  must be set up with numeric ordering on.
- `getSpecialFolderString` precedence (used for icons) is **different from the
  sort**: Inbox > Trash > Queue ("Outbox") > Sent > Drafts > Templates > Junk >
  Archive > Virtual > none. Icons: inbox, trash, outbox, sent, draft, template,
  spam, archive, folder-filter or tag (virtual), folder. **There is no separate
  All Mail icon**: AllMail carries Archive, so it gets the archive icon. The plan
  lists "all mail" as its own icon, which is our choice.

**Copy:** the ordering (including numeric collation) and the icon precedence.
Icons come from our set.

---

## `TB/mailnews/db/panorama/src/FolderDatabase.cpp` (+ `FolderComparator.cpp`)

**Studied:** `Reconcile`, `SaveOrdinals`, `InsertFolder`, `DeleteFolder`,
`GetFolderChildNamed`, `GetFolderChildren` and `FolderComparator`.

- `Reconcile(parentId, childNames)` works on **one level, by leaf name**:
  1. Delete every existing child whose name isn't in the list, unless it has
     `Virtual`. `DeleteFolder` removes **all descendants** too.
  2. Insert every listed name that `GetFolderChildNamed` can't find. That lookup
     NFC-normalises the name, and inserts NFC-normalise too.
  - TODO in TB: step 1 compares *un-normalised* `childNames` with stored NFC
    names, so a non-NFC server name deletes and re-inserts the folder on every
    reconcile. Ours: NFC-normalise both sides before comparing (the plan already
    keys by NFC `remote_path`).
  - A second TODO (BenC) questions whether to delete at all. We do delete:
    decision 0026 makes the server the source of truth.
- `SaveOrdinals(ids)`: ordinal = 1, 2, 3, … in the given order (used by manual
  reordering). New folders get `ordinal NULL`.
- Children sort: folders with an ordinal first (by ordinal), then by
  `SpecialFlagsOrder`, then by `AppCollator::CompareBase` on the name. There is a
  FIXME: no numeric compare. FolderUtils uses numeric, so we follow FolderUtils.

**Copy:** the delete-then-insert semantics, Virtual never deleted, descendants
removed with their parent, and NFC on both sides. **Change:** key by full NFC
`remote_path` per account (not leaf per parent), so moves across parents show as
delete plus insert (decision 0026). Keep local-only (`remote_path IS NULL`)
folders.

---

## `TB/mailnews/test/fakeserver/Imapd.sys.mjs`

**Studied:** `ImapDaemon`, `ImapMailbox`, `ImapMessage`, `parseCommand`,
`formatArg`, `IMAP_RFC3501_handler` (state table, dispatch, commands),
`configurations`, `mixinExtension` and every `*_extension`.

### Model
- `ImapDaemon`:
  - `namespaces` = `[root]`. The root is an `ImapMailbox("")` of personal type
    (0).
  - `inbox` = `INBOX` under the root.
  - `idResponse` defaults to **`"NIL"`**, so the default fake sends `* ID NIL`.
  - `uidvalidity` = current time in seconds, incremented per mailbox.
  - `commandToFail`: any command with this name answers `NO <cmd> failed`.
  - `copySleep`, and a `_handlers` set (live connections, used for
    `sendUnsolicited` to idling connections).
- `getMailbox(name)`: `""` → root. An `INBOX` prefix is case-insensitive. Names
  starting `#` are resolved against namespace roots by their delimiter;
  everything else is split by the INBOX delimiter. A `nonExistent` mailbox
  counts as missing.
- `createMailbox(name, opts)`: no intermediate parents are created (fails if a
  parent is missing or has `\NoInferiors`). The flag `IMAP_FLAG_NEEDS_DELIMITER`
  (2) makes `CREATE a` create a `\NoInferiors` box unless the name ends with the
  delimiter. It also serves RENAME, which moves messages and re-creates INBOX if
  INBOX was renamed.
- `deleteMailbox`: a box with no children is removed (its subscription is lost).
  A box with children is emptied and gets `\Noselect`.
- `ImapMailbox` defaults: `subscribed` false, `nonExistent` false, `delimiter`
  `/`, `flags` [], `specialUseFlag` "", `rights` `lrswipkxtea`, **`uidnext`
  5000**, `msgflags` = \Seen \Answered \Flagged \Deleted \Draft, and `permflags`
  = the same plus `\*`. `displayName` = MUTF-7 of the full name with `\` and `"`
  escaped.
- `matchKids(pattern)`: splits the pattern on the delimiter. `*` matches any
  depth, `%` one level, and other text is substring-matched in order.
- `ImapMessage(URI, uid, flags)`: lazy body from a data: URI, a size, a flags
  list, and `_truncateBodyAt` for short-chunk tests.

### Handler
- States: 0 not authed, 1 authed, 2 selected. `_enabledCommands`:
  - 0: CAPABILITY, NOOP, LOGOUT, STARTTLS, CLIENTID, AUTHENTICATE, LOGIN.
  - 1: CAPABILITY, NOOP, LOGOUT, SELECT, EXAMINE, CREATE, DELETE, RENAME,
    SUBSCRIBE, UNSUBSCRIBE, LIST, LSUB, STATUS, APPEND.
  - 2: all of state 1 plus CHECK, CLOSE, EXPUNGE, SEARCH, FETCH, STORE, COPY,
    UID.
  - A command outside its state → `BAD illegal command for current state`. An
    unknown command → `BAD <cmd> not implemented`.
- The base `kCapabilities` is `["CLIENTID"]`. STARTTLS is added when
  `supportsStartTLS` and TLS isn't active yet. `AUTH=` values come from
  `kAuthSchemes`.
- Greeting: `* OK IMAP4rev1 Fakeserver started up` (no CAPABILITY code).
- Responses are built as strings with `\0` between lines. Every line not
  starting with `+` or `*` gets the tag prepended. A pending `EXISTS` for the
  selected mailbox is prepended before the response.
- `parseCommand` handles quoted strings (only `\"` and `\\` escapes), literals
  (throws a "need more" state; the reply is `+ More!`), parentheses and NIL.
  `formatArg` specs: atom (uppercased), mailbox (MUTF-7 decoded), string, flag
  (titlecased), number, date, lists, alternatives, `[optional]` and `...`.
- **LOGIN or AUTH with a wrong password answers `BAD`, not `NO`.** Our client
  must treat both as an auth failure.
- `LIST`: the handler function name is built from the options:
  `_LIST` + `_<SELECTION...>` (sorted) + `_RETURN` + `_<RETURN...>` (sorted,
  with `CHILDREN` auto-added when CHILDREN is advertised). Existing: `_LIST`,
  `_LIST_SUBSCRIBED`, `_LIST_RETURN_CHILDREN`, `_LIST_RETURN_SUBSCRIBED`, and
  (Gmail) `_LIST_RETURN_CHILDREN_SPECIAL_USE`. A missing one → `BAD unknown LIST
  request options`. Plain `_LIST` skips `nonExistent` boxes. `_LIST_SUBSCRIBED`
  returns subscribed boxes, adds `\Subscribed`, and adds `\NonExistent` for gone
  ones.
- `LSUB`: `* LSUB () "<d>" "<name>"` for subscribed boxes, **always with an
  empty attribute list**.
- `STATUS`: `NO` on a `\Noselect` box. Supports MESSAGES, RECENT, UIDNEXT,
  UIDVALIDITY and UNSEEN. Any other item → BAD. It echoes the requested name
  back unencoded.
- `SELECT` and `EXAMINE` reply in this order: FLAGS, EXISTS, RECENT,
  `OK [UNSEEN n]` (first unseen sequence number, if any), PERMANENTFLAGS,
  UIDNEXT, UIDVALIDITY, then `OK [READ-WRITE]` or `[READ-ONLY]`.
- `postCommand(reader)`: in order, closing, STARTTLS pending → `reader.startTLS()`,
  compression pending → `reader.startCompression()`, a literal being sent →
  `preventLFMunge`, then `setMultiline`, then the watch word stops the test.

### Extensions (`mixinExtension`)
- `preload(handler)` runs first. Then functions are copied onto the handler,
  arrays (`kCapabilities`, `kAuthSchemes`) are concatenated, and objects
  (`_enabledCommands`, `_argFormat`) are merged recursively.
- RFC2177 (IDLE): `+ idling`, and `DONE` → `OK IDLE terminated`.
- GMAIL:
  - `XLIST` = LIST.
  - **LIST always appends `RETURN SPECIAL-USE`**, and
    `_LIST_RETURN_CHILDREN_SPECIAL_USE` adds HasChildren/HasNoChildren plus the
    box's `specialUseFlag`. It needs CHILDREN (RFC3348) to resolve.
  - X-GM-MSGID, X-GM-THRID and X-GM-LABELS fetch items, and STORE of labels.
  - Advertises `XLIST` and `X-GM-EXT-1` (not SPECIAL-USE), and enables XLIST in
    states 1 and 2. So with the Gmail profile and using subscription, TB sends
    the two-level XLIST pass first.
- MOVE, CUSTOM (X-CUSTOM fetch items), RFC2087 (QUOTA, GETQUOTAROOT).
- RFC2197 (ID): records `daemon.clientID` and replies `* ID <idResponse>`.
- RFC2342 (NAMESPACE): builds the three groups from `daemon.namespaces` by type,
  with NIL for empty groups.
- RFC3348: the CHILDREN cap only.
- RFC4314: MYRIGHTS and GETACL.
- RFC4315: APPENDUID and COPYUID (also on MOVE).
- RFC4978 (COMPRESS): `DEFLATE` only, otherwise BAD. A second COMPRESS →
  `NO [COMPRESSIONACTIVE]`. On OK it sets `_compressionPending`.
- RFC5258 (LIST-EXTENDED): the LIST arg format becomes
  `[(sel)] mailbox mailbox|(mailbox) [RETURN] [(ret)]`, so several patterns are
  allowed.
- RFC2195 (auth schemes CRAM-MD5, PLAIN and LOGIN): the LOGIN mechanism doesn't
  reveal a bad username until the password step.
- OAUTH2 (XOAUTH2).
- **Not present:** ENABLE, CONDSTORE, QRESYNC, SPECIAL-USE (other than Gmail's
  LIST), LIST-STATUS, UTF8=ACCEPT, BINARY. Plan 8.7.1 adds these to ours.

### `configurations` (profiles)
- Cyrus: RFC2342, RFC2195, RFC5258.
- UW: RFC2342, RFC2195.
- Dovecot: RFC2195, RFC5258.
- Zimbra: RFC2197, RFC2342, RFC2195, RFC5258.
- Exchange: RFC2342, RFC2195.
- LEMONADE: RFC2342, RFC2195.
- CUSTOM1: MOVE, RFC4315, CUSTOM.
- GMail: GMAIL, RFC2197, RFC2342, RFC3348, RFC4315.
- `makeServer(daemon, "")` defaults to RFC2195 only.

**Copy (design):** the daemon/mailbox/message split, the per-state command
table, extension mixing (as an `ImapExtension` trait with `capabilities()`, an
enabled-commands contribution and `handle()`), the `commandToFail` hook,
`sendUnsolicited` for idlers, `getConnections()` so a test can assert
"compression active" or "connection closed", and the profiles above plus
`ModernDovecot`.
**Fix in ours:** NO (not BAD) for a wrong password in at least the Dovecot-like
profiles (keep BAD as a fault option); the `LIST RETURN (SUBSCRIBED
SPECIAL-USE)` combination; STATUS echoing the name *encoded*. Default `uidnext`
should be 1 unless a test sets it (TB's 5000 is arbitrary).

---

## `TB/mailnews/test/fakeserver/Maild.sys.mjs`

**Studied:** `nsMailServer` (`performTest`, `playTransaction`, the STARTTLS
socket), `nsMailReader` (`_findLines`, `_handleLines`, `send`,
`startCompression`, `startTLS`, `_beginStartTLS`), `deflateStored` and
`Inflater`.

- The fake server splits lines on **CRLF only** (`13, 10`). A bare LF from the
  client is not a line end.
- Transaction log: `them` = every non-multiline client line (commands, not
  literal or auth continuation lines). `us` = every response string sent.
  `do_check_transaction` compares lowercased command names after the tag.
  Ours: the transcript records all lines but tags each one (command, literal
  data, auth). Assertions on "commands" filter to command lines.
- `send()` converts lone `\n` to `\r\n` unless `preventLFMunge` (set while a
  literal is being sent), and appends CRLF if it is missing.
- **COMPRESS:** after the OK line, `send` appends an empty *stored* deflate
  block (`00 00 00 FF FF`) **in the same write**, exactly like Dovecot. From then
  on every response is sent as stored (uncompressed) deflate blocks. Client input
  goes through a raw-deflate inflater, and bytes already buffered before the
  switch are inflated too. Our Rust fake does the same, using a real deflater
  (flate2, raw, sync flush), plus a fault that splits the OK and the empty block
  across writes.
- **STARTTLS:** after the OK is sent, any lines already received are discarded
  and the connection is relayed to a TLS server socket. `dropOnStartTLS` closes
  the socket instead of answering (`test_starttlsFailure.js`).
- Inactivity timeout: 3 minutes (the fake's "autologout"). `closeSocket` waits
  50 ms before closing so the last response gets out.

**Simplify:** one tokio task per connection with a `Framed`-style reader
(the codec from 0009 if it can parse commands), `start_tls()` via
tokio-rustls, and `start_compress()` wrapping the halves. The transcript is a
`Vec<(Dir, Bytes)>` behind `TranscriptGuard`.

---

## Tests to port

Unless noted, server = `makeServer(new ImapDaemon(), "")` = RFC 3501 + AUTH
CRAM-MD5/PLAIN/LOGIN + `CLIENTID` cap, login `user`/`password`, account auth =
cleartext (PLAIN first), using subscription. "Transcript" = client command
names.

1. **test_imapStartTLS.js.** Real TLS cert, fake with STARTTLS, socket type
   STARTTLS.
   - (a) Discovery succeeds and INBOX is found.
   - (b) STARTTLS answered `NO STARTTLS is not available right now` → discovery
     fails **in under 30 s** (no socket timeout).
   - (c) Greeting `* BYE Call 555-0100 …` under STARTTLS → exactly one alert, the
     generic "has disconnected" one, without the BYE text. On a plain socket the
     alert contains `555-0100`.
   - (d) Greeting `* OK [CAPABILITY … X-GM-EXT-1] Hi`, and CAPABILITY after TLS
     returns only `OK` → connection fails, and the account must *not* be marked
     Gmail.
   - (e) Self-signed cert → fails with an overridable bad-cert error; capabilities
     persisted earlier are kept.
2. **test_starttlsFailure.js.** Fake with `dropOnStartTLS` (it closes the socket
   on STARTTLS), socket type STARTTLS, max connections 1. Updating INBOX fails
   and the alert starts with `Server localhost has disconnected`.
3. **test_imapPreAuthUntaggedIgnored.js.** Before auth, CAPABILITY also returns
   `* LIST () "/" Injected`, `* 1 FETCH (UID 5 FLAGS (\Deleted))` and
   `* OK [MYRIGHTS lrswipkxtecda] hi`. Transcript: `capability, authenticate
   PLAIN, capability, list, lsub`. INBOX is discovered; no `Injected` folder.
4. **test_imapPasswordFailure.js.** Stored password `imaptest` is wrong (valid:
   `password`); the daemon has `Subscribed` (subscribed).
   - First expand: the prompts answer Retry and then Cancel → 2 prompts; INBOX
     found, `Subscribed` not; the stored password is still the wrong one.
   - Second expand: Retry, then New password (`password`, saved) → `Subscribed`
     found and the store updated.
   - Port (no prompts): wrong password → PLAIN, AUTH=LOGIN and LOGIN each tried
     once, then `ImapError::Auth`; the stored credential is unchanged; with the
     right password, login succeeds and folders are listed. The fake rejects with
     **BAD**.
5. **test_imapCramMD5NoChallenge.js.** `kAuthSchemes: ["CRAM-MD5"]`, AUTHENTICATE
   answers a tagged `OK` immediately (no `+` challenge), account auth =
   encrypted. Transcript is exactly `capability, authenticate CRAM-MD5`: no
   digest sent, no crash, login fails.
6. **test_imapAuthStaleChallenge.js.** Schemes CRAM-MD5 and NTLM. The CRAM-MD5
   challenge is a valid NTLM type-2 blob and its answer gets `NO`. NTLM
   AUTHENTICATE gets an empty `+`, and its next line gets `OK`. Account auth =
   secure. Transcript: `capability, authenticate CRAM-MD5, authenticate NTLM`.
   The second mechanism must not reuse the first one's challenge. Port: we have
   no NTLM (`mrv_net::sasl` has Plain, Login, ImapLogin, CramMd5, OAuthBearer
   and XOAuth2). Assert the same invariant with OAUTHBEARER failing after a `+`
   challenge, then XOAUTH2 starting with a fresh state (and a `*` cancel sent
   if the server was still waiting).
7. **test_imapID.js.** GMail profile, `idResponse = ("name" "GImap" "vendor"
   "Google, Inc." "support-url" "http://mail.google.com/support")`. Two INBOX
   updates. Afterwards the server saw clientID `("name" "xpcshell" "version"
   "1")` (ours: `mrvmail` and the crate version), and the stored server ID equals
   the raw paren group exactly.
8. **test_imapIDNoParenGroup.js.** GMail profile, `idResponse = ""`, so the
   server sends `* ID ` (neither NIL nor a list). Both INBOX updates succeed, and
   the stored server ID stays unset. Add our own case for `* ID NIL` too (the
   fake default).
9. **test_imapCompress.js.** Extensions RFC2197 (ID) and RFC4978 (COMPRESS),
   with `Archives` (subscribed).
   - Discovery succeeds, some connection has `_compressionActive`, and INBOX and
     Archives are discovered.
   - Then add a message whose body is `"0123456789abcdef\r\n" × 8000` (about
     144 kB) to INBOX: the update shows 1 message, and streaming it returns
     content ending with the whole body.
   - The fake sends the empty deflate block in the same write as the OK.
10. **test_imapNamespaceComma.js.** Prefs only:
    `namespace.personal = "x,"` and `namespace.public = "a,","b"` must read back
    unchanged. Port: `imap.namespaces` JSON round trip with prefixes `x,` and
    `a,`, `b` (and one with `"`).
11. **test_imapNamespaceRootMailbox.js.** RFC2342 with NAMESPACE
    `(("" "/")) NIL (("shared/" "/"))`. Mailboxes `shared`, `shared/sub` and
    `folder` (all subscribed), and one message each in INBOX and shared. Max
    connections 1.
    - `shared` is discovered.
    - Moving the INBOX message into `shared` leaves 2 messages there.
    - Moving folder `folder` into `shared` creates `shared/folder`.
    - Second server: NAMESPACE `(("INBOX/" "/")) NIL (("shared/" "/"))`, with
      `shared` and `shared/sub` unsubscribed. The subscribe list offers
      `shared` as subscribable.
    - Phase 8 part: the root mailbox of a public namespace is a real, selectable
      folder.
12. **test_listSubscribed.js.** Zimbra profile (ID, NAMESPACE, LIST-EXTENDED).
    Setup: INBOX subscribed; `folder1` (subscribed, `\Noselect`); `folder1/folder11`
    (subscribed, `\Noinferiors`); `folder2` (subscribed, nonExistent); `folder3`
    (not subscribed).
    - With `* ID NIL`: folder1 is Noselect and not Noinferiors; folder11 is
      Noinferiors and not Noselect; folder2 exists; folder3 is absent.
    - Then, for ID `("NAME" "Zimbra" "VERSION" "<v>" "RELEASE" … )` with v in
      6.3.1_GA_2790, 7.2.2_…, 7.2.3_…, 8.0.2_…, 8.0.3_… and 9.0.0_…: reconnect and
      update. folder1 Noselect = false, false, true, false, true, true (false =
      LSUB was used).
13. **test_lsub.js.** Default server (no LIST-EXTENDED), the same mailboxes as 12.
    folder1 is Noselect (from the LIST pass) and not Noinferiors; folder11 is
    Noinferiors; folder2 exists (LSUB-only → Noselect); folder3 is absent. (The
    JS asserts `folder1` Noselect twice; the second was meant for folder2.
    Assert folder2 is Noselect in ours.)
14. **test_ignoreSubscription.js.** `usingSubscription = false`. `top1` (not
    subscribed), `top2` (subscribed), `INBOX/sf1` (not subscribed) and
    `INBOX/sf2` (subscribed). All of top1, top2, INBOX, INBOX/sf1 and INBOX/sf2
    are discovered (LIST only).
15. **test_imapMailboxNameRoundTrip.js.** Helper: create the mailboxes (all
    subscribed, given delimiter), RFC2342 with a custom NAMESPACE, max
    connections 1. Update INBOX, then update every selectable folder and record
    the name in its `select "..."`. The sorted list of SELECTed names must equal
    the sorted list of server mailboxes that aren't Noselect (filtered to INBOX +
    `serverDirectory/` when one is set). Cases:
    - `["shared","shared/sub","folder","sha","other"]` with
      `(("" "/")) (("other/user/" "/")) (("shared/" "/"))`. No list or lsub
      command ends in `"shared"` or `"other/user"`.
    - A second personal namespace: `(("" "/")("Archive/" "/")) NIL NIL` with
      `Archive`, `Archive/2020` and `folder`.
    - `(("INBOX/" "/")) NIL (("shared/" "/"))`: a list or lsub command **does**
      end in `"shared"`. Same again with usingSubscription false.
    - Personal `(("Mail/" "/"))` with `Mail` and `Mail/sub`.
    - serverDirectory `Mail` with `Mail`, `Mail/Mail` and `Mail/folder`.
    - serverDirectory `Mail` + public `shared/`: no command contains
      `"Mail/shared"`.
    - Delimiter `.` with names `a/b`, `a//b`, `a^b`, `/^`, `^/`, `50%`, `50%25`,
      `x%5E`, `parent` and `parent.a/b^c`, which tests TB's `/` → `^` escaping.
      For us the point is that raw remote paths round-trip unchanged.
16. **test_imapTrashDiscovery.js.** Helper defaults: prefix `INBOX.`, delimiter
    `.`, trash name `Trash`. The server has `<prefix>Other.Trash`,
    `<prefix>Trashcan` and (if it exists) `<prefix><name>` with intermediate
    boxes, all subscribed. `\Trash` is set if specialUse. NAMESPACE is
    `(("<prefix>" "<delim>")) NIL NIL`. CREATE is recorded. Max connections 1,
    forceSelect on.
    - Discovery runs twice. Each time: CREATE happened `[]` (exists) or
      `[onlineName]` (missing, first run only); **exactly one** folder has the
      Trash flag; and updating it SELECTs the existing server name (count equals
      the run number).
    - Variants: relative pref `Trash`; full `INBOX/Trash`; `inbox/Trash`
      (INBOX case-insensitive); unsubscribed Trash (prefix "" and INBOX.); empty
      namespace; prefix `Mail/`, delimiter `/`; serverDirectory `INBOX`; nested
      `Deleted/Items` (relative and full pref); name `TRASH`; non-ASCII
      `Corbeille é`; special-use `Deleted`; missing; missing non-ASCII `回收筒`;
      special-use non-ASCII `Gelöscht` (pref ends up `Gelöscht` in UTF-8);
      pref given as MUTF-7 `Gel&APY-scht` → stored as `Gelöscht`.
    - Decide on auto-create first (finding 6).
17. **test_folderNamesImap.js.** Extensions GMAIL and RFC3348.
    - Mailboxes: `Trash`, `Sent`, `Drafts`, `Spam` and `Archives` with `\Trash`,
      `\Sent`, `\Drafts`, `\Junk` and `\Archive`, plus `All Mail` with
      `\Archive` and specialUse `\AllMail`, all subscribed.
    - After discovery: INBOX has the Inbox flag, its name is `INBOX`, and it
      shows localised. Each of the others has its flag (All Mail = Archive +
      AllMail), keeps its server name, and shows its localised name.
18. **test_mailboxes.js.** Default server.
    - Mailboxes: `I18N boxá` (subscribed), `Unsubscribed box`, and `TRASH`
      (subscribed).
    - After the INBOX update: the root has exactly 3 children (Inbox, TRASH and
      `I18N boxá`); `TRASH` is the only Trash (matched by name,
      case-insensitively); `Unsubscribed box` is absent.
    - Renaming the leaf to `test ä` works (Phase 18), and updating the renamed
      folder works.
    - `possibleImapMailbox("/")` must not crash.
19. **test_imapDeleteFolderDotDelimiter.js.** Root and INBOX delimiter `.`;
    `parent` and `parent.my child` (subscribed). The tree shows `parent` → `my
    child`. Deleting it removes `parent.my child` on the server and the folder
    locally. Phase 8 part: tree building with `.` and a space in the leaf, and a
    reconcile delete when the mailbox disappears.
20. **test_dontStatNoSelect.js.** Default server; `folder 1` (subscribed,
    `\Noselect`) and `folder 2` (subscribed, 1 message); max connections
    asserted to default **5**, then set to 1. Both folders are CheckNew.
    - Get-new-messages on INBOX sends STATUS (for `folder 2` only); updating
      INBOX sends NOOP.
    - Then add a message to `folder 2`, *clear* Noselect locally on `folder 1`,
      and get new messages again: STATUS on `folder 1` gets `NO` and must not stop
      `folder 2` from reporting NewMessages (unread 2).
    - Port to counts: no STATUS for Noselect folders, a NO on one folder doesn't
      abort the others, and NOOP instead of STATUS on the selected folder.
21. **test_imapLongLine.js.** `mailnews.max_response_line_length = 65536`.
    CAPABILITY is preceded by `* OK ` + `x` × (L − 5), so the line is exactly L
    bytes before CRLF. L = 65536 → discovery succeeds; L = 65537 → discovery
    fails. Ours: `max_line_len` is a connection option (default 64 MiB),
    measured without CRLF.
22. **test_imapHugeFetchIndex.js.** CAPABILITY (both before and after auth) is
    preceded by `* 16777217 FETCH (UID 1 FLAGS ())` and
    `* 1073741823 FETCH (UID 1 FLAGS ())`. Transcript:
    `capability, authenticate PLAIN, capability, list, lsub` (no crash, no huge
    allocation, FETCH ignored outside the selected state).
23. **test_imapOutOfStepResponse.js.** Extension RFC2197 (ID); `Archives` and
    `Trash` (subscribed).
    - Discovery 1 succeeds and finds Archives. Close the connections.
    - Make ID send `X1 OK Not the response you're looking for` before its real
      reply. Discovery 2 **fails**, the connection is closed by the client, and
      **Archives is still in the tree**.
    - Restore ID: discovery 3 succeeds and Archives is still there.
24. **panorama test_reconcile.js.** DB rows: grandparent(3, root) → parent(6) →
    {child(4) → grandchild(1), siblîng(2)}; also other root(5) → other child(7).
    - `reconcile(parent, ["siblîng", "inserted"])` → `inserted` is created under
      parent (root = grandparent, ordinal NULL, flags 0); child **and grandchild**
      are deleted; children(parent) = [inserted, siblîng] (collation order).
    - Set inserted's flags = Virtual, then `reconcile(parent, ["siblîng"])` →
      inserted is kept; children are unchanged.
    - Ours: the same with remote paths `grandparent/parent/…`. Also give a
      non-NFC `siblîng` (`i` + U+0302) in the remote list, and expect no
      delete/insert churn.

---

## Pref defaults (`TB/mailnews/mailnews.js`, plus code defaults)

| Pref | Default | Notes for mrvmail |
|---|---|---|
| `mailnews.tcptimeout` | 100 s | Command read/write timeout. Connect = +60 s (160). APPEND = /5 (20 s). COPY/MOVE > 2400 msgs = count/40 s |
| `mailnews.max_response_line_length` | 67108864 (64 MiB) | Excludes CRLF; read at startup |
| `mail.server.default.max_cached_connections` | *unset* → code 5 | 0 → 5, negative → 1 |
| `mail.server.default.timeout` | *unset* → code 29 min | Clamped to 1..29 |
| `mail.server.default.use_condstore` | **false** | "in case client or server has bugs". Plan departs (true) |
| `mail.server.default.use_compress_deflate` | true | |
| `mail.server.default.allow_utf8_accept` | true | ENABLE UTF8=ACCEPT |
| `mail.server.default.send_client_info` | true | Send ID |
| `mail.server.default.using_subscription` | true | Ours: `imap.use_subscription` |
| `mail.server.default.override_namespaces` | true | Allows NAMESPACE to replace pref namespaces |
| `mail.server.default.dual_use_folders` | true | Folders can hold mail and subfolders |
| `mail.server.default.delete_model` | 1 | 0 = mark deleted, 1 = move to Trash, 2 = delete now |
| `trash_folder_name` (server) | *unset* → `"Trash"` | Relative to the personal namespace; stored UTF-8 |
| `server_sub_directory` (server) | "" | Prepended to LIST patterns |
| `namespace.personal/public/other_users` | unset → personal `""` | Comma-joined quoted prefixes |
| `mail.server.default.use_idle` | true | Phase 10 |
| `mail.server.default.is_gmail` | false | Set from X-GM-EXT-1 |
| `mail.server.default.authMethod` | 3 (cleartext) | PLAIN > AUTH=LOGIN > LOGIN |
| `mail.server.default.socketType` | 0 (plain) | |
| `mail.server.default.clientidEnabled` | false | CLIENTID unused |
| `mail.server.default.force_select_imap` | false | SELECT instead of NOOP for new mail |
| `mail.server.default.check_all_folders_for_new` | false | Otherwise only CheckNew folders |
| `mail.server.default.check_time` | 10 min | Biff interval |
| `mail.server.default.fetch_by_chunks` | true | Phase 9 |
| `mail.server.default.autosync_offline_stores` | true | Phase 9+ |
| `mail.imap.chunk_size` / `min_chunk_size_threshold` | 65536 / 98304 | Code defaults 250000 / 375000; the prefs win |
| `mail.imap.chunk_fast` / `chunk_ideal` / `chunk_add` | 2 s / 4 s / 8192 | Adaptive chunking (Phase 9) |
| `mail.imap.hide_other_users` | false | |
| `mail.imap.hide_unused_namespaces` | true | No synthetic namespace folders |
| `mail.imap.use_literal_plus` | true | |
| `mail.imap.use_status_for_biff` | true | STATUS for new-mail checks |
| `mail.imap.tcp_keepalive.enabled` / `idle_time` / `retry_interval` | true / 100 s / 5 s | TCP keepalive (not IMAP IDLE) |
| `mail.imap.expunge_after_delete` | false | Phase 18 |
