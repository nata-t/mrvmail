# Thunderbird map

`TB/` means `../thunderbird-desktop/`, the cloned Thunderbird source. Every
path here was checked against the repo on 2026-12-01. `just check-plan` checks
them again.

Each entry says **Copy** (rebuild the idea closely), **Simplify** (keep the
behavior, use a smaller design) or **Skip** (don't build it, or build it much
later).

Facts that change the plan:

- **IMAP is all C++**, in `TB/mailnews/imap/src/`. There is no JavaScript IMAP
  client. POP3, SMTP and NNTP are JavaScript (`*.sys.mjs`).
- **Thunderbird doesn't implement QRESYNC**, and its default
  `use_condstore` is false. It uses CONDSTORE. Our QRESYNC path
  (Phase 9.3) comes from RFC 7162, not from Thunderbird.
- **There is no undo-send or scheduled send.** Thunderbird only has "Send Later"
  to the Outbox (`nsMsgSendLater`). Ours are new features.
- **The old account wizard is gone.** The new **Account Hub** is in
  `TB/mail/components/accountcreation/`.
- **Panorama** (`TB/mailnews/db/panorama/`) is Thunderbird's new single SQLite
  database. It is the closest match to our design.

## 1. Accounts, setup and auth

| Area | Paths | Verdict |
|---|---|---|
| Account Hub UI | `TB/mail/components/accountcreation/content/accountHub.js`, `views/{start,email,address-book}.mjs`, `content/widgets/*.mjs`, `templates/*.html` | **Copy** the flow (email → find config → confirm → password/OAuth → done) |
| Config discovery | `TB/mail/components/accountcreation/modules/FindConfig.sys.mjs` (`parallelAutoDiscovery`), `FetchConfig.sys.mjs` (`fetchConfigFromDisk`, `fetchConfigFromISP`, `fetchConfigFromDB`, `fetchConfigForMX`) | **Copy**: ISPDB, then well-known autoconfig, then MX lookup, run in parallel |
| Autoconfig XML | `TB/mail/components/accountcreation/modules/readFromXML.sys.mjs`, `AccountConfig.sys.mjs` | **Copy** the data model and parser behavior |
| Server guessing | `TB/mail/components/accountcreation/modules/GuessConfig.sys.mjs` (`guessConfig`, `HostDetector`, `getIncomingTryOrder`, `chooseBestAuthMethod`) | **Copy** the try order and auth choice |
| Exchange autodiscover | `TB/mail/components/accountcreation/modules/ExchangeAutoDiscover.sys.mjs` | **Copy** in phase 21 |
| Safe HTTP fetches | `TB/mail/components/accountcreation/modules/FetchHTTP.sys.mjs` (`canForwardCredentials`, `retryRedirectWithAuth`) | **Copy** the redirect and credential rules |
| Verify login | `TB/mail/components/accountcreation/modules/ConfigVerifier.sys.mjs` | **Copy** |
| Create account | `TB/mail/components/accountcreation/modules/CreateInBackend.sys.mjs` (`checkIncomingServerAlreadyExists`) | **Simplify** |
| Autoconfig prefs | `TB/mailnews/mailnews.js` (`mailnews.auto_config_url`, `mailnews.auto_config.*`) | **Copy** the defaults |
| Account model | `TB/mailnews/base/src/nsMsgAccountManager.cpp`, `nsMsgAccount.cpp`, `nsMsgIdentity.cpp`, `TB/mailnews/base/public/nsIMsgIdentity.idl`, `nsIMsgIncomingServer.idl` | **Simplify** into tables `accounts`, `identities`, `servers` |
| Incoming server base | `TB/mailnews/base/src/MsgIncomingServer.sys.mjs`, `nsMsgIncomingServer.cpp` | **Simplify** |
| Account settings UI | `TB/mailnews/base/prefs/content/` (`am-server.*`, `am-identity-edit.*`, `am-smtp.*`, `am-offline.*`, `am-junk.*`, `am-copies.*`) | **Copy** which settings exist; rebuild the UI from the references |
| Passwords | `TB/mailnews/base/src/MsgPasswordAuthModule.sys.mjs`, `MsgIncomingServer.sys.mjs` (login manager use) | **Simplify**: use the system keychain |
| OAuth2 | `TB/mailnews/base/src/OAuth2.sys.mjs` (`ExternalRequest`, `startLoopbackRedirectListener`, `requestAccessToken`), `OAuth2Module.sys.mjs`, `OAuth2Providers.sys.mjs` | **Copy** the loopback + PKCE flow and the hostname → issuer table. **Never reuse Thunderbird's client IDs.** |
| SASL | `TB/mailnews/base/src/MailAuthenticator.sys.mjs` (builds the tokens), `TB/mailnews/compose/src/SmtpClient.sys.mjs` (`_preferredAuthMethods`), `TB/mailnews/imap/src/nsImapProtocol.cpp` (`ChooseAuthMethod`), `TB/mailnews/base/src/nsMailAuthModule.cpp` | **Copy** the mechanism order from SmtpClient and nsImapProtocol; **Skip** GSSAPI and NTLM at first |

## 2. Protocols

| Area | Paths | Verdict |
|---|---|---|
| IMAP protocol | `TB/mailnews/imap/src/nsImapProtocol.cpp` (`SelectMailbox`, `FetchMessage`, `ProcessMailboxUpdate`, `Idle`, `EnableCondStore`, `StartCompressDeflate`, `DiscoverMailboxList`, `TryToLogon`) | **Copy** the behavior and quirks; **Skip** the threading model and URL queue |
| IMAP parser | `TB/mailnews/imap/src/nsImapServerResponseParser.cpp`, `nsImapGenericParser.cpp` | **Copy** the quirk handling; parse with an IMAP codec crate |
| Capabilities | `TB/mailnews/imap/src/nsImapCore.h` (capability bits) | **Copy** the list |
| Per-folder UID/flags | `TB/mailnews/imap/src/nsImapFlagAndUidState.cpp` | **Simplify**: use the `message_locations` table |
| Namespaces | `TB/mailnews/imap/src/nsImapNamespace.cpp` | **Copy** |
| Connection cache | `TB/mailnews/imap/src/nsImapIncomingServer.cpp` (`GetImapConnection`, `max_cached_connections`), `nsImapHostSessionList.cpp` | **Copy** the limits and reuse rules |
| Offline playback | `TB/mailnews/imap/src/nsImapOfflineSync.cpp` | **Copy** the idea; it becomes `pending_ops` replay |
| Auto-sync | `TB/mailnews/imap/src/nsAutoSyncManager.cpp`, `nsAutoSyncState.cpp` | **Copy** the prefetch policy |
| Move batching | `TB/mailnews/base/src/nsImapMoveCoalescer.cpp` | **Copy** |
| Undo | `TB/mailnews/imap/src/nsImapUndoTxn.cpp` | **Simplify** into `undo_group` |
| POP3 | `TB/mailnews/local/src/Pop3Client.sys.mjs` (UIDL state, leave-on-server, CAPA), `Pop3IncomingServer.sys.mjs` | **Copy** |
| SMTP | `TB/mailnews/compose/src/SmtpClient.sys.mjs` (SMTPUTF8/8BITMIME/SIZE/DSN, CLIENTID), `SmtpServer.sys.mjs`, `OutgoingServerService.sys.mjs` | **Copy** the behavior; build on `lettre` |
| NNTP | `TB/mailnews/news/src/NntpClient.sys.mjs`, `NntpIncomingServer.sys.mjs` | **Copy** in phase 33 |
| Exchange (C++ side) | `TB/mailnews/protocols/exchange/src/` (`ExchangeMessageSync`, `ExchangeFolder`), `TB/mailnews/protocols/exchange/docs/architecture.md` | **Copy** the sync design |
| EWS client (Rust) | `TB/rust/ews_xpcom/src/client/*.rs`, `TB/rust/ews_xpcom/src/server_version.rs`, `TB/rust/ews_xpcom/src/response_parser.rs` | **Copy** the operation list and throttling. Use the `ews` crate from crates.io |
| Graph client (Rust) | `TB/rust/graph_xpcom/src/client/`, `TB/rust/ms_graph_tb/` (no Gecko dependencies) | **Copy** or reuse the types |
| Shared Rust plumbing | `TB/rust/protocol_shared/src/authentication/`, `TB/rust/protocol_shared/src/operation_sender/` | **Copy** the ideas |

**IMAP quirks to port.** Each needs a fake-server test.

- **Gmail:**
  - fetch `X-GM-MSGID X-GM-THRID X-GM-LABELS` (`TB/mailnews/imap/src/nsImapProtocol.cpp`, parsed in `nsImapServerResponseParser.cpp`),
  - delete means move to trash, then UID EXPUNGE,
  - detect Gmail by `X-GM-EXT-1` (`nsImapIncomingServer.cpp`),
  - always select `INBOX`, even when the server shows a localized name.
- **Zimbra:**
  - `LIST (SUBSCRIBED)` crashes old versions (`nsImapProtocol.cpp`),
  - no space between UID and MODSEQ (`nsImapServerResponseParser.cpp`).
- **Broken CRAM-MD5 and GSSAPI servers.** Fall back to the next mechanism
  (`nsImapProtocol.cpp`, near `TryToLogon`).
- **CRLF split across reads** (Dovecot, Gmail, Outlook, Yahoo), in
  `nsImapServerResponseParser.cpp`.
- **No UIDNEXT on SELECT** (`nsImapMailFolder.cpp`).
- **A mailbox listed with a trailing delimiter** (`nsImapIncomingServer.cpp`).
- **Slow APPEND responses** need a longer timeout (`nsImapProtocol.cpp`).
- **Adaptive fetch chunk size.** `mail.imap.chunk_size` in `nsImapProtocol.cpp`
  limits body bytes, not header batches. We apply the same `AdjustChunkSize`
  rule to both.
- **SMTP: DATA answered with 250 instead of 354** (`TB/mailnews/compose/src/SmtpClient.sys.mjs`).
- **POP3:**
  - the server closes the connection on a bad password,
  - XOAUTH2 isn't listed in CAPA.

  Both are in `TB/mailnews/local/src/Pop3Client.sys.mjs`.

## 3. Folders, storage and the database

| Area | Paths | Verdict |
|---|---|---|
| Folder base | `TB/mailnews/base/src/nsMsgDBFolder.cpp`, `TB/mailnews/imap/src/nsImapMailFolder.cpp`, `TB/mailnews/local/src/nsLocalMailFolder.cpp` | **Simplify**: a `folders` table plus a backend trait |
| Folder flags | `TB/mailnews/base/public/nsMsgFolderFlags.idl` | **Copy** the bit values |
| Message flags | `TB/mailnews/base/public/nsMsgMessageFlags.idl` | **Copy** the bit values |
| Folder helpers | `TB/mailnews/base/src/FolderUtils.sys.mjs` | **Copy** the ordering and special-folder naming |
| Pluggable store | `TB/mailnews/base/public/nsIMsgPluggableStore.idl`, `TB/mailnews/local/src/nsMsgBrkMBoxStore.cpp`, `nsMsgMaildirStore.cpp` | **Copy** the token contract; use one blob store |
| Safe writes | `TB/mailnews/base/src/MboxMsgOutputStream.cpp`, `MboxMsgInputStream.cpp` | **Copy** commit/rollback; read mbox for import only |
| Compaction | `TB/mailnews/base/src/FolderCompactor.cpp`, `TB/mailnews/local/src/MboxCompactor.cpp` | **Simplify**: blob garbage collection |
| Archiving | `TB/mail/modules/MessageArchiver.sys.mjs` | **Copy** the granularity rules |
| Unified folders | `TB/mail/modules/SmartMailboxUtils.sys.mjs` | **Copy** |
| Panorama schema | `TB/mailnews/db/panorama/src/DatabaseCore.cpp` (`CreateNewDatabase`), `TB/mailnews/db/panorama/docs/index.md` | **Copy**: the base of our schema |
| Panorama live views | `TB/mailnews/db/panorama/src/LiveView.cpp`, `LiveViewFilters.cpp`, `TB/mailnews/db/panorama/content/LiveViewDataAdapter.mjs` | **Copy**: the base of our list queries |
| Panorama messages | `TB/mailnews/db/panorama/src/MessageDatabase.cpp`, `FolderDatabase.cpp`, `Thread.cpp` | **Copy** the ideas, but fix their threading shortcut |
| Panorama tests | `TB/mailnews/db/panorama/test/xpcshell/` (`test_liveViewSQL.js`, `test_threads.js`, `test_sort.js`, `test_messageIngestion.js`, `test_reconcile.js`) | **Copy** as test scenarios |
| Legacy msgdb threading | `TB/mailnews/db/msgdb/src/nsMsgDatabase.cpp` (`ThreadNewHdr`, `GetThreadForReference`, `GetThreadForSubject`), `nsMsgThread.cpp` | **Copy** the order (References, then subject, then reverse lookup) inside JWZ |
| Threading prefs | `TB/mailnews/mailnews.js` (`mail.strict_threading`, `mail.correct_threading`, `mail.thread_without_re`) | **Copy** the defaults |
| Re: stripping | `TB/mailnews/mime/src/MsgSubjectUtils.cpp` | **Copy** |
| Mork | `TB/mailnews/db/mork/`, `TB/mailnews/base/src/MorkParser.sys.mjs` | **Skip**, except reading `.msf` files when importing (phase 29) |

## 4. MIME and message display

| Area | Paths | Verdict |
|---|---|---|
| libmime | `TB/mailnews/mime/src/` (`mimemoz2.cpp` `BuildAttachmentList`, `mimemalt.cpp`, `mimemrel.cpp`, `mimetpfl.cpp`) | **Skip** the code; **Copy** the attachment-vs-inline rules and format=flowed handling |
| jsmime | `TB/mailnews/mime/jsmime/jsmime.mjs`, `TB/mailnews/mime/src/mimeParser.sys.mjs`, `MimeJSComponents.sys.mjs` | **Copy** the part numbering and header-parsing behavior; use `mail-parser` |
| Header parsing | `TB/mailnews/base/src/MailHeaderParsing.cpp` (`ParseRawMailHeaders`) | **Copy** which fields go into the database |
| Charsets | `TB/mailnews/mime/src/comi18n.cpp`, `TB/mailnews/base/src/nsMsgI18N.cpp` (modified UTF-7) | **Copy** the fallbacks |
| Display pipeline | `TB/mail/base/content/aboutMessage.js` (`displayMessage`), `TB/mailnews/base/src/nsMailChannel.cpp`, `TB/mail/base/content/msgHdrView.js` | **Simplify**: sanitized HTML in an iframe through `mrv://` |
| Remote content | `TB/mailnews/base/src/nsMsgContentPolicy.cpp` (`ShouldLoad`, `ShouldAcceptRemoteContentForMsgHdr`), `TB/mail/modules/RemoteContentUtils.sys.mjs` | **Copy** the policy |
| Phishing | `TB/mail/modules/PhishingDetector.sys.mjs` | **Copy** in phase 27 |
| Attachments UI | `TB/mail/modules/AttachmentInfo.sys.mjs`, `TB/mail/base/content/widgets/attachment-list.mjs` | **Copy** the behavior |

## 5. Search, filters, views, junk

| Area | Paths | Verdict |
|---|---|---|
| Search terms | `TB/mailnews/search/src/nsMsgSearchTerm.cpp`, `TB/mailnews/search/public/nsMsgSearchCore.idl` | **Copy** the attribute/operator model |
| IMAP server search | `TB/mailnews/search/src/nsMsgImapSearch.cpp` | **Copy** in phase 15.5 |
| Filters | `TB/mailnews/search/src/nsMsgFilter.cpp`, `nsMsgFilterList.cpp` (file format table), `nsMsgFilterService.cpp`, `TB/mailnews/search/public/nsMsgFilterCore.idl` | **Copy** the types and actions; store them in SQLite; import `.dat` |
| Periodic filters | `TB/mailnews/search/src/PeriodicFilterManager.sys.mjs` | **Copy** |
| Quick filter | `TB/mail/modules/QuickFilterManager.sys.mjs`, `TB/mail/base/content/quickFilterBar.js` | **Copy** the filter set |
| Gloda | `TB/mailnews/db/gloda/modules/GlodaDatastore.sys.mjs` (schema), `GlodaMsgSearcher.sys.mjs` (ranking: body 1.0, subject 2.0, attachment names 2.0, author 1.5, recipients 1.5), `GlodaIndexer.sys.mjs`, `IndexMsg.sys.mjs` (the message indexer; `GlodaMsgIndexer.sys.mjs` is actually the address-book indexer) | **Simplify**: FTS5 with the same bm25 weights |
| FTS tokenizer | `TB/mailnews/extensions/fts3/` | **Skip** (use unicode61 and trigram) |
| Virtual folders | `TB/mailnews/base/src/VirtualFolderWrapper.sys.mjs`, `TB/mail/modules/SearchSpec.sys.mjs` | **Copy** as Views |
| View, sort and group | `TB/mail/modules/DBViewWrapper.sys.mjs`, `TB/mailnews/base/src/nsMsgDBView.cpp`, `nsMsgGroupView.cpp` | **Simplify**: SQL live views |
| Tags | `TB/mailnews/base/src/nsMsgTagService.cpp`, `TB/mail/modules/TagUtils.sys.mjs` | **Copy** the default tags and colors |
| Junk | `TB/mailnews/extensions/bayesian-spam-filter/nsBayesianFilter.cpp`, `TB/mailnews/base/src/nsSpamSettings.cpp` | **Copy** the algorithm. The compiled threshold is 0.99, but the shipped pref `mail.adaptivefilters.junk_threshold` = 90 means users actually get 0.90 |
| MDN | `TB/mailnews/extensions/mdn/nsMsgMdnGenerator.cpp`, `MDNService.sys.mjs` | **Copy** in phase 14 |

## 6. Compose

| Area | Paths | Verdict |
|---|---|---|
| Compose session | `TB/mailnews/compose/src/nsMsgCompose.cpp` (`QuoteMessage`, `ProcessSignature`, `BuildBodyMessageAndSignature`), `nsMsgCompFields.cpp` | **Copy** the rules |
| Building MIME | `TB/mailnews/compose/src/MimeMessage.sys.mjs`, `MimePart.sys.mjs`, `MimeEncoder.sys.mjs` | **Copy** the encoding choices; use `mail-builder` |
| Send pipeline | `TB/mailnews/compose/src/MessageSend.sys.mjs` (`_deliverAsMail`, `_doFcc`) | **Copy** the copy-to-Sent behavior |
| Send later | `TB/mailnews/compose/src/nsMsgSendLater.cpp` | **Simplify** into the `outbox` queue |
| Address collection | `TB/mailnews/compose/src/AddressCollector.sys.mjs` | **Copy** |
| Compose UI | `TB/mail/components/compose/content/MsgComposeCommands.js` (`determineSendFormat`, `LoadIdentity`, `GenericSendMessage`), `addressingWidgetOverlay.js` | **Copy** the behavior; rebuild the UI |
| FileLink | `TB/mail/components/cloudfile/cloudFileAccounts.sys.mjs`, `TB/mail/components/compose/content/cloudAttachmentLinkManager.js` | **Skip** until the plugin phase |
| Autocomplete | `TB/mailnews/addrbook/src/AbAutoCompleteSearch.sys.mjs` | **Copy** the ranking |

## 7. App shell and UI

| Area | Paths | Verdict |
|---|---|---|
| Tabs | `TB/mail/base/content/tabmail.js` (`registerTabType`), `mailTabs.js`, `widgets/tabmail-tab.js` | **Copy** the tab-type concept |
| Session restore | `TB/mail/modules/SessionStoreManager.sys.mjs` | **Simplify** |
| Three-pane view | `TB/mail/base/content/about3Pane.js` (`folderPane`, `threadPane`, `sortController`) | **Copy** the behaviors |
| Virtual tree | `TB/mail/base/content/widgets/tree-view.mjs`, `widgets/treeview/thread-card.mjs` | **Copy** the ideas |
| Header view | `TB/mail/base/content/msgHdrView.js` | **Copy** the field set |
| Shortcuts | `TB/mail/modules/ShortcutsManager.sys.mjs`, `TB/mail/base/content/mainKeySet.inc.xhtml` | **Copy** the default keymap as a starting list |
| Notifications | `TB/mailnews/base/src/MailNotificationManager.sys.mjs` | **Copy** |
| Tray | `TB/rust/sys_tray/src/`, `TB/mailnews/base/src/MessengerLinuxTrayIntegration.sys.mjs` | **Simplify**: Tauri tray |
| State store | `TB/mail/base/content/state/store.mjs` | **Skip** (use Zustand) |
| Theme tokens | `TB/mail/themes/shared/mail/colors.css`, `variables.css`, `TB/mail/themes/linux/mail/variables.css` | **Copy** the layering only; the look comes from Notion Mail |
| Density and font size | `TB/mail/modules/UIDensity.sys.mjs`, `UIFontSize.sys.mjs` | **Copy** |
| Settings panes | `TB/mail/components/preferences/` | **Copy** the list of settings |
| Pref defaults | `TB/mailnews/mailnews.js`, `TB/mail/app/profile/all-thunderbird.js` | **Copy** the defaults that matter |

## 8. People, calendar, security, import, extensions

| Area | Paths | Verdict |
|---|---|---|
| Address book | `TB/mailnews/addrbook/modules/SQLiteDirectory.sys.mjs`, `AddrBookCard.sys.mjs`, `VCardUtils.sys.mjs`, `CardDAVDirectory.sys.mjs`, `CardDAVUtils.sys.mjs`, `TB/mail/components/addrbook/docs/` | **Copy** vCard-as-source and CardDAV sync |
| LDAP | `TB/mailnews/addrbook/modules/LDAPDirectory.sys.mjs` | **Skip** until late |
| Calendar core | `TB/calendar/base/src/CalEvent.sys.mjs`, `CalRecurrenceInfo.sys.mjs`, `CalAlarmService.sys.mjs` | **Simplify** |
| CalDAV | `TB/calendar/providers/caldav/CalDavCalendar.sys.mjs`, `TB/calendar/providers/caldav/modules/CalDavSession.sys.mjs`, `CalDavRequest.sys.mjs` | **Copy** |
| iTIP/iMIP | `TB/calendar/itip/CalItipEmailTransport.sys.mjs`, `TB/calendar/base/modules/utils/calItipUtils.sys.mjs`, `TB/calendar/base/content/imip-bar.js` | **Copy** |
| OpenPGP | `TB/mail/extensions/openpgp/content/modules/` (`RNP.sys.mjs`, `mimeDecrypt.sys.mjs`, `mimeEncrypt.sys.mjs`, `wkdLookup.sys.mjs`, `CollectedKeysDB.sys.mjs`), `TB/mail/extensions/openpgp/content/ui/keyAssistant.js` | **Copy** the UX; use Sequoia |
| S/MIME | `TB/mailnews/extensions/smime/` | **Copy** late |
| Profile import | `TB/mailnews/import/modules/ThunderbirdProfileImporter.sys.mjs`, `AddrBookFileImporter.sys.mjs` | **Copy** |
| Export | `TB/mailnews/export/modules/ProfileExporter.sys.mjs` | **Copy** |
| Extension APIs | `TB/mail/components/extensions/schemas/` (`messages.json`, `compose.json`, `folders.json`, `mailTabs.json`) | **Copy** the API shapes for our IPC and plugins |
| Chat | `TB/chat/` | **Skip** |

## 9. Thunderbird tests to port (by phase)

| Phase | Thunderbird tests |
|---|---|
| 4 | `TB/mailnews/db/panorama/test/xpcshell/test_messageIngestion.js`, `test_liveViewSQL.js` |
| 6 | `TB/mail/components/accountcreation/test/xpcshell/` (`test_guessConfig.js`, `test_findConfig.js`, `test_fetchConfig.js`, `test_autoconfigXML.js`, `test_configVerifier.js`) |
| 8–11 | `TB/mailnews/imap/test/unit/` (`test_imapMove.js`, `test_imapChunks.js`, `test_imapCompress.js`, `test_offlinePlayback.js`, `test_appendWithoutAppendUid.js`, `test_gmailAttributes.js`, `test_imapAutoSync.js`) |
| 13–14 | `TB/mailnews/compose/test/unit/` (`test_smtp*.js`) |
| 20 | `TB/mailnews/local/test/unit/` (`test_pop3*.js`) |
| 21 | `TB/mailnews/protocols/exchange/test/unit/` |
| Fake servers | `TB/mailnews/test/fakeserver/` (`Imapd.sys.mjs`, `Smtpd.sys.mjs`, `Pop3d.sys.mjs`, `Maild.sys.mjs`, `Auth.sys.mjs`, `IMAPServer.sys.mjs`) |

## RFCs to keep open

| RFC | Topic |
|---|---|
| 5322, 2045–2049, 2231, 6532 | Message format, MIME, parameter encoding, UTF-8 headers |
| 9051, 3501 | IMAP4rev2, IMAP4rev1 |
| 7162 | CONDSTORE and QRESYNC |
| 2177, 5465 | IDLE, NOTIFY |
| 4315, 6851 | UIDPLUS, MOVE |
| 6154, 5258 | SPECIAL-USE, LIST-EXTENDED |
| 4978, 2971, 2342 | COMPRESS, ID, NAMESPACE |
| 5321, 6409, 3461, 6531 | SMTP, submission, DSN, SMTPUTF8 |
| 1939, 2449 | POP3 and its extensions |
| 6749, 7636, 8252, 7628 | OAuth 2.0, PKCE, OAuth for native apps, OAUTHBEARER |
| 5545, 5546, 6047, 4791 | iCalendar, iTIP, iMIP, CalDAV |
| 6350, 6352 | vCard, CardDAV |
| 3798, 8098 | MDN |
| 9580, 8551 | OpenPGP, S/MIME 4.0 |
