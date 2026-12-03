# Phase 22: Address book and contacts

> Part G: People and time · Previous: [Phase 21](phase-21-exchange.md) · Next: [Phase 23](phase-23-invitations.md)

## Goal and visible result

**Goal:** Add contacts. A new `mrv-contacts` crate stores each contact as a
vCard, which is the source of truth, as Thunderbird does. It provides local
address books, collected addresses, Thunderbird's autocomplete ranking,
vCard/CSV/LDIF import and CardDAV sync. The UI gets a Contacts tab and a
contact hover card in the reader.

**Visible result:**

1. Open the command palette and run "Open contacts". A **Contacts** tab opens
   with Personal Address Book and Collected Addresses on the left, a searchable
   list in the middle and a contact card on the right.
2. Import `fixtures/contacts/thunderbird-export.vcf` (and a Google CSV and an
   LDIF file). The contacts appear with names, emails, phones and photos.
3. Send a message to a new address. It shows up in Collected Addresses. Type
   two letters in the composer: the people you write to most come first.
4. Add a CardDAV book from `mrv dev serve-carddav` (or Fastmail/Nextcloud).
   Edit a contact on the server and it updates within one sync; edit it here
   and the server has the change.
5. Hover a sender's name in the reader: a card shows their details with
   **Add to contacts** or **Edit**.

## Pre-phase checklist

- [ ] Phase 21 is marked done in `plan/README.md`.
- [ ] Read the Phase 3, 5, 6, 13 and 14 files. This file uses their names: `TabTypeDefinition`, `registerTabType` and `app/tab-types.ts` (3.5.1, 3.5.5), `features/reader/message-header/` (5.4.2), `HttpClient` and `src/dns/` in `mrv-net` (6.3.1, 6.3.3), and `SrvResolver` (21.4.2). From Phases 13 and 14: the `suggest` history function (13.5.2), `collected_addresses` (13.5.1) and the outbox worker's address-collection step (14.4.3). If any name differs, fix this file first.
- [ ] Decision 0054 (vCard crate) is recorded in 22.1.1, and decision 0058 (shared WebDAV client) in 22.5.1, before code that uses them.
- [ ] **User action (optional):** a CardDAV test account (Fastmail, Nextcloud or Google) for `just smoke-live`. For Google, the Phase 7 OAuth client needs the CardDAV scope. Agents never enter passwords.
- [ ] Read every file in "Thunderbird reference files" below.
- [ ] Open every design surface listed in "Notion Mail design reference" in `design/references/catalog.md`.
- [ ] **Design-first:** run `python3 .claude/skills/mrvmail/scripts/design.py refs 22` and open every Figma frame (Figma tools; `design.py figma <label>` gives fileKey/nodeId) and screenshot it lists. Build from those references, never from memory (rules §6).

## Thunderbird reference files

| Path | What to study | Copy / Simplify / Skip |
|---|---|---|
| `TB/mail/components/addrbook/docs/` | `contacts.md` (vCard as storage, cached common fields), `directories.md` (two default books, directory types), `front_end.md` | **Copy** the model |
| `TB/mailnews/addrbook/modules/VCardUtils.sys.mjs` | `VCardProperties` and `VCardPropertyEntry`; 2.1 → 4.0 translation (quoted-printable, type params); `parseDate` (dates without a year, `X-APPLE-OMIT-YEAR`); `photoEntryFromDataURL`; `BANISHED_PROPERTIES` | **Copy** the compatibility rules on top of the crate |
| `TB/mailnews/addrbook/modules/AddrBookCard.sys.mjs` | Cached fields (`DisplayName`, `FirstName`, `LastName`, `PrimaryEmail`, `SecondEmail`, `NickName`), `PopularityIndex`, `emailAddresses`, `generateName` | **Copy** as columns |
| `TB/mailnews/addrbook/modules/AddrBookDirectory.sys.mjs` | The save path: force the UID, store `_vCard`, derive cached fields from `fn`, `n`, sorted `email`, `nickname`; set `LastModifiedDate` | **Copy** |
| `TB/mailnews/addrbook/modules/SQLiteDirectory.sys.mjs` | Key-value `properties` table, `lists`, `list_cards` | **Simplify**: columns plus the vCard; lists are vCard groups |
| `TB/mailnews/addrbook/src/AbAutoCompleteSearch.sys.mjs` | `_getScore` (nickname exact 101, nickname prefix 100, local-part prefix 100, word-boundary match 100, else 0), `_getPopularityIndex`, `_checkEntry` (every word must match), the final sort order | **Copy** |
| `TB/mailnews/addrbook/src/AbAutoCompleteMyDomain.sys.mjs` | Complete a bare name to `name@identity-domain` for To/Cc/Bcc/Reply-To when the identity allows it | **Copy** |
| `TB/mailnews/compose/src/AddressCollector.sys.mjs` | `collectSingleAddress`: skip known addresses, write to the collected book, refuse a read-only book | **Copy** |
| `TB/mailnews/compose/src/nsMsgCompose.cpp` | Incrementing `PopularityIndex` for recipients after sending (`kPopularityIndexProperty`) | **Copy**, plus a `last_used_at` time |
| `TB/mailnews/addrbook/modules/CardDAVUtils.sys.mjs` | `detectAddressBooks`: `PRESETS`, `_carddavs._tcp` SRV and TXT path, `/.well-known/carddav`, `current-user-principal`, `addressbook-home-set`, write privileges | **Copy** |
| `TB/mailnews/addrbook/modules/CardDAVDirectory.sys.mjs` | `syncWithServer` (pending deletes, then pending uploads, then V2 or V1), `updateAllFromServerV2` (`sync-collection`; 400 or `valid-sync-token` → full fetch), `updateAllFromServerV1` (`getctag`, etags, `addressbook-multiget`), `_sendCardToServer` (vCard 3 conversion, multiget after PUT because Google moves cards), `_scheduleNextSync` | **Copy** |
| `TB/mailnews/addrbook/test/CardDAVServer.sys.mjs` | Fake server: principals, `sync-collection`, multiget, `mimicYahoo`, `modifyCardOnPut` | **Copy** into `mrv-testkit` |
| `TB/mailnews/import/modules/AddrBookFileImporter.sys.mjs` | CSV/TSV detection by column count, header row mapping, `setCsvFields`; LDIF through `nsAbLDIFService`; vCard file splitting | **Copy** |
| `TB/mailnews/addrbook/src/nsAbLDIFService.cpp` | LDIF attribute → card field mapping | **Copy** the mapping table |
| `TB/mail/components/addrbook/content/vcard-edit/` | Which vCard fields the editor offers (`n`, `fn`, `email`, `tel`, `adr`, `nickname`, `note`, `impp`, custom) | **Copy** the field list; rebuild the UI |
| `TB/mailnews/addrbook/modules/LDAPDirectory.sys.mjs` | LDAP directories | **Skip**: parking lot |

**Thunderbird tests to port** (in `TB/mailnews/addrbook/test/unit/` unless
noted): `test_vCard.js`, `test_vCard21.js`, `test_vCardProperties.js`,
`test_addrBookCard.js`, `test_collection.js`, `test_nsAbAutoCompleteSearch1.js`
to `test_nsAbAutoCompleteSearch7.js`, `test_nsAbAutoCompleteMyDomain.js`,
`test_cardDAV_detect.js`, `test_cardDAV_syncV1.js`, `test_cardDAV_syncV2.js`,
`test_cardDAV_serverModified.js`, `test_cardDAV_offline.js`,
`test_cardDAV_vCard3.js`, `test_cardDAV_uploadQueue.js`, and
`TB/mailnews/import/test/unit/test_AddrBookFileImporter.js`.

## Notion Mail design reference

| Surface | Used in steps | Notes |
|---|---|---|
| `contacts-list` | 22.6.2 | Book list, search, letter groups, empty and loading states |
| `contact-card` | 22.6.3, 22.6.5 | Detail view, edit mode, hover card |
| `composer-recipients` | 22.4.5 | Autocomplete rows with name, email, book |
| `message-header` | 22.6.5 | Hover target on sender and recipients |
| `dialog` | 22.2a.4, 22.5.6 | Import wizard, add CardDAV book |
| `tab-bar` | 22.6.1 | Contacts tab icon and title |
| `empty-state` | 22.6.2 | Empty book, no search results |
| `settings-row` | 22.3.2, 22.5.6 | Collection settings, CardDAV book options |

**Library entries** (from `design/references/usage-map.md`; `design.py refs 22` lists the exact Figma entries):
every icon comes from **U1** icons (Notion Icons); this phase also builds from **U2** illustrations (Notion Club, Office Club); **U3** delivery and payment illustrations (Ecommerce Club); **U5** document layout (Page 1, Page 2, Wikis); **U6** right side panel (Page 2); **U9** option cards and security settings (Pricing, Enterprise); **U10** forms (Contact Sales); **U15** grouped lists (Careers); **U17** wallpapers (Notion Wallpapers).
Each UI file records the entries it used in its `// design-ref:` line.

## Data model changes

`crates/mrv-store/migrations/2201_contacts.sql`:

```sql
CREATE TABLE address_books (
  id INTEGER PRIMARY KEY,
  uid TEXT NOT NULL UNIQUE,
  name TEXT NOT NULL,
  kind TEXT NOT NULL CHECK (kind IN ('local','collected','carddav')),
  read_only INTEGER NOT NULL DEFAULT 0,
  sort_order INTEGER NOT NULL DEFAULT 0,
  created_at INTEGER NOT NULL);
CREATE TABLE address_book_properties (
  address_book_id INTEGER NOT NULL REFERENCES address_books(id) ON DELETE CASCADE,
  name TEXT NOT NULL, value ANY,         -- carddav_url, username, credential_ref, sync_token, ctag, vcard3, sync_minutes
  PRIMARY KEY(address_book_id, name));
CREATE TABLE contacts (
  id INTEGER PRIMARY KEY,
  address_book_id INTEGER NOT NULL REFERENCES address_books(id) ON DELETE CASCADE,
  uid TEXT NOT NULL,
  vcard TEXT NOT NULL,                   -- source of truth (vCard 4.0 text)
  kind TEXT NOT NULL DEFAULT 'individual' CHECK (kind IN ('individual','group')),
  display_name TEXT NOT NULL DEFAULT '',
  first_name TEXT, last_name TEXT, nickname TEXT, organization TEXT,
  primary_email TEXT,
  search_text TEXT NOT NULL DEFAULT '',  -- lowercased names, nickname, emails; for "contains" search
  popularity INTEGER NOT NULL DEFAULT 0, -- Thunderbird PopularityIndex
  last_used_at INTEGER,
  remote_href TEXT, remote_etag TEXT,
  sync_state TEXT NOT NULL DEFAULT 'synced' CHECK (sync_state IN ('synced','dirty','deleted')),
  updated_at INTEGER NOT NULL,
  UNIQUE(address_book_id, uid));
CREATE TABLE contact_emails (
  contact_id INTEGER NOT NULL REFERENCES contacts(id) ON DELETE CASCADE,
  position INTEGER NOT NULL,             -- preference order, 0 = primary
  email TEXT NOT NULL,
  email_lc TEXT NOT NULL,
  PRIMARY KEY(contact_id, position));
CREATE INDEX contact_emails_lc ON contact_emails(email_lc);
CREATE INDEX contacts_book_name ON contacts(address_book_id, display_name);
INSERT INTO address_books (uid, name, kind, sort_order, created_at) VALUES
  (lower(hex(randomblob(16))), 'Personal Address Book', 'local', 0, CAST(strftime('%s','now') AS INTEGER) * 1000),
  (lower(hex(randomblob(16))), 'Collected Addresses', 'collected', 1, CAST(strftime('%s','now') AS INTEGER) * 1000);
```

Mailing lists are contacts with `kind = 'group'` and vCard 4.0 `MEMBER:urn:uuid:<uid>`
lines (RFC 6350 §6.6.5), which CardDAV servers also understand. Settings:
`app` keys `compose.collect_outgoing` (true, from Phase 13) and `contacts.collect_book_uid`;
`identity:<id>` key `compose.autocomplete_my_domain` (false).

## Sub-phases and steps

### 22.1 Contact model on vCard

**Outcome:** `mrv-contacts` parses and writes vCard 2.1, 3.0 and 4.0, and derives
the cached fields exactly as Thunderbird does.

- [ ] **22.1.1 Spike and record decision 0054.** In `spikes/vcard/`, run
  Thunderbird's vCard test vectors (`test_vCard.js`, `test_vCard21.js`,
  `test_vCardProperties.js`, copied as fixtures) through `calcard`, `vcard4` and
  `ical`. Measure parse, round trip and unknown-property keeping. Write
  `plan/decisions/0054-vcard-crate.md`. Prefer `calcard` if it passes, because
  Phase 23 can then use the same crate for iCalendar. Delete the spike folder.
  **Check:** the record lists pass counts per crate.
- [ ] **22.1.2 Create the crate.** `crates/mrv-contacts/src/lib.rs`,
  `error.rs` (`ContactsError`), and `vcard/card.rs` with
  `pub struct VCard` wrapping the chosen crate's type, plus `parse_vcard(&str)`,
  `to_vcard_string()` and `ensure_uid(uid)`. **Check:** `cargo nextest run -p mrv-contacts vcard`.
- [ ] **22.1.3 Version compatibility.** `vcard/compat_v21.rs` turns 2.1 cards
  (quoted-printable, bare type params) into 4.0 (`VCardUtils` 2.1 handling).
  `vcard/dates.rs` parses dates without a year and `X-APPLE-OMIT-YEAR`
  (`parseDate`). `vcard/compat_v3.rs` writes 3.0 for servers that need it:
  `TYPE=pref`, photo `ENCODING=b`, placeholder years, a required `N`
  (`CardDAVDirectory.sys.mjs` `convertToVCard3`). **Check:** port
  `test_vCard21.js` and `test_cardDAV_vCard3.js` vectors.
- [ ] **22.1.4 Cached fields.** `vcard/cached_fields.rs`:
  `fn cached_fields(card: &VCard) -> CachedFields` gives display name from
  `FN`, first and last from `N`, emails sorted by `PREF`, nickname,
  organization, kind and `search_text` (`AddrBookDirectory.sys.mjs` save path).
  Drop `BANISHED_PROPERTIES` when converting from Thunderbird property maps.
  **Check:** port `test_addrBookCard.js` and `test_vCardProperties.js`.
- [ ] **22.1.5 Commit.** `feat(contacts): vcard model with thunderbird compatibility rules`.

### 22.2 Local address books

**Outcome:** Address books and contacts are stored, listed, searched and edited
through `ContactsService`.

- [ ] **22.2.1 Add the migration and repositories.** Add `2201_contacts.sql`.
  Create `crates/mrv-store/src/contacts/`:
  - `books_repo.rs`;
  - `contacts_repo.rs`: `upsert_contact` writes the vCard, cached columns and
    `contact_emails` in one transaction;
  - `contact_query.rs`: list by book with a window, `contains` search over
    `search_text` where every word must match (`_checkEntry`), and
    `find_by_email`.

  **Check:** `cargo nextest run -p mrv-store contacts`.
- [ ] **22.2.2 Contacts service.** `crates/mrv-contacts/src/service/contacts_service.rs`
  with `create_book`, `rename_book`, `delete_book`, `list_contacts(book, window)`,
  `get_contact`, `save_contact(book, VCard)`, `delete_contacts(ids)` and
  `lookup_email(email) -> Option<ContactSummary>` (`cardForEmailAddress`).
  Saving a CardDAV contact sets `sync_state = 'dirty'`; deleting one sets
  `'deleted'`. Emit `CoreEvent::ContactsChanged { book }`. Add
  `Core::contacts()`. **Check:** `crates/mrv-contacts/tests/service.rs`.
- [ ] **22.2.3 Groups.** `crates/mrv-contacts/src/groups/` creates and edits
  `KIND:group` cards with `MEMBER` lines, and `expand_group(id)` returns the
  members' primary emails. **Check:** unit tests.
- [ ] **22.2.4 Tauri commands and bindings.** `src-tauri/src/features/contacts/commands.rs`
  wraps the service. Run `just bindings` and add fixtures to MockTransport.
  **Check:** `just bindings` is fresh; `contacts.fixtures.ts` type-checks.
- [ ] **22.2.5 Commit.** `feat(contacts): local address books and contacts service`.

### 22.2a Import vCard, CSV and LDIF

**Outcome:** Users import contact files from Thunderbird, Google, Outlook and
Apple into any writable book.

- [ ] **22.2a.1 vCard files.** `crates/mrv-contacts/src/import/vcf.rs` splits a
  file on `BEGIN:VCARD`, parses each card (any version), keeps its UID or
  generates one. **Check:** fixture with 3.0, 4.0 and 2.1 cards.
- [ ] **22.2a.2 CSV and TSV.** `import/csv.rs` uses the `csv` crate. Pick
  comma, tab or semicolon by column count of the first row, as
  `AddrBookFileImporter.parseCsvFile` does. `import/csv_fields.rs` maps known
  header names (Thunderbird, Google, Outlook exports) to fields, and returns
  the unmatched columns for the mapping step. **Check:** port the CSV cases of
  `test_AddrBookFileImporter.js`.
- [ ] **22.2a.3 LDIF.** `import/ldif.rs` parses RFC 2849 records (folded lines,
  base64 `::` values) and maps attributes with the `nsAbLDIFService.cpp` table.
  **Check:** port the LDIF case of `test_AddrBookFileImporter.js`.
- [ ] **22.2a.4 Import job and wizard.** `contacts.import(path, kind, book,
  csv_mapping?)` runs as a `jobs` row with progress. `features/contacts/import/`
  is a dialog: pick the file, preview CSV columns with a field select per
  column and a "first row is a header" switch (`setCsvFields`), pick the book,
  show progress. **Check:** `import-wizard.test.tsx`. **Design refs:** `dialog`.
- [ ] **22.2a.5 Commit.** `feat(contacts): import vcard, csv and ldif`.

### 22.3 Collected addresses

**Outcome:** Recipients of sent mail are collected, and the popularity and
last-used time of known contacts go up.

- [ ] **22.3.1 Collect on send.** `crates/mrv-contacts/src/collect/collector.rs`:
  `fn collect_outgoing(recipients: &[EmailAddress], now)`. For each recipient:
  - Known address → increment `popularity` and set `last_used_at`
    (`nsMsgCompose.cpp`).
  - Unknown address → when `compose.collect_outgoing` (13) is on, create a card
    in the collected book with `FN` from the display name
    (`collectSingleAddress`).
  - A read-only target book → log and skip.

  The outbox worker's address-collection step (14.4.3) calls it instead of
  13.5.1's `collect_outgoing`. **Check:** port `test_collection.js`.
- [ ] **22.3.1a Migrate collected addresses.** A one-time job
  `contacts.import_collected` (`collect/import_collected.rs`) copies each
  `collected_addresses` row (`1301_collected_addresses.sql`, 13.5.1) into the
  collected book (`use_count` → `popularity`, `last_used_at`), skipping addresses
  already in a book. **Check:** `cargo nextest run -p mrv-contacts import_collected`.
- [ ] **22.3.2 Settings rows.** Add "Collect addresses I send to" and the target
  book select to `features/settings/` (composing page). **Check:** component
  test. **Design refs:** `settings-row`.
- [ ] **22.3.3 Commit.** `feat(contacts): collect outgoing addresses and track popularity`.

### 22.4 Autocomplete ranking

**Outcome:** Recipient autocomplete ranks contacts as Thunderbird does, adds
recency as a tie-break, and offers "my domain" completion.

- [ ] **22.4.1 Score.** `crates/mrv-contacts/src/autocomplete/score.rs`:
  `fn score(card: &CardMatch, email: &str, input: &str) -> u8`, a direct port
  of `_getScore`. The domain is ignored, and the word-boundary characters are
  `` :."'(-_<&``. **Check:** table tests with Thunderbird's examples
  ("John", "Doe", "jd", "who").
- [ ] **22.4.2 Rank.** `autocomplete/rank.rs`: one result per email of each
  matching card (groups give one result). Sort by:
  1. score, descending;
  2. popularity, descending;
  3. `last_used_at`, descending (our addition);
  4. the email contains the input;
  5. primary email before secondary for the same card;
  6. alphabetical.

  Duplicates of one email keep the more popular card (`_checkDuplicate`).
  **Check:** port `test_nsAbAutoCompleteSearch1.js` to `7.js` into
  `crates/mrv-contacts/tests/test_autocomplete.rs`.
- [ ] **22.4.3 My domain.** `autocomplete/my_domain.rs`: for To, Cc, Bcc and
  Reply-To fields, when the identity has `compose.autocomplete_my_domain` and
  the input has no `@` or `,`, add `input@<identity domain>`
  (`AbAutoCompleteMyDomain.sys.mjs`). **Check:** port `test_nsAbAutoCompleteMyDomain.js`.
- [ ] **22.4.4 Plug into the composer source.** Add `trait AutocompleteSource`
  in `crates/mrv-compose/src/addresses/source.rs` (Phase 13.5.2 has only the
  `suggest` function), wrap `suggest` as `HistorySource`, implement the trait
  for contacts and put it first. The history source stays second;
  addresses already returned by contacts are removed from it. **Check:**
  `crates/mrv-core/tests/autocomplete_sources.rs`.
- [ ] **22.4.5 UI rows.** Recipient suggestions show name, email and book name,
  and a group icon for lists. Choosing a group inserts one pill per member.
  **Check:** `features/composer/recipients/*.test.tsx`. **Design refs:** `composer-recipients`.
- [ ] **22.4.6 Measure.** `mrv-bench` scenario `autocomplete_10k`: 10,000
  contacts, two-letter input. **Check:** p95 ≤ 30 ms; record in `bench/baseline.json`.
- [ ] **22.4.7 Commit.** `feat(contacts): thunderbird autocomplete ranking with recency`.

### 22.5 CardDAV sync

**Outcome:** CardDAV books are discovered, synced both ways on a schedule, and
work offline.

- [ ] **22.5.1 Record decision 0058 and add the WebDAV helper.** Write
  `plan/decisions/0058-shared-webdav-client.md`: one WebDAV module in
  `mrv-net` used by CardDAV (here) and CalDAV (Phase 24). Create
  `crates/mrv-net/src/dav/`:
  - `request.rs`: PROPFIND and REPORT with a `Depth` header, PUT and DELETE
    with `If-Match`;
  - `multistatus.rs`: `quick-xml` parsing into `Vec<DavResponse { href,
    status, props, etag }>`;
  - `discovery.rs`: `discover(kind: DavKind, location, auth) ->
    Vec<DavCollection>` with presets, `_carddavs._tcp` or `_caldavs._tcp` SRV
    (the 21.4.2 `SrvResolver`) and a TXT `path=` record (new
    `crates/mrv-net/src/dns/txt.rs`), `/.well-known/…`,
    `current-user-principal`, home-set, Depth 1 listing.

  SRV and redirect targets on another site need the user's confirmation before
  credentials are sent (`detectAddressBooks`). **Check:**
  `cargo nextest run -p mrv-net dav`.
- [ ] **22.5.2 Port the fake CardDAV server.** `crates/mrv-testkit/src/fake_carddav/`
  (axum) from `CardDAVServer.sys.mjs`:
  - well-known, principals, home set;
  - PROPFIND with `getctag`;
  - `addressbook-multiget` and `sync-collection`;
  - GET, PUT, DELETE;
  - switches `mimic_yahoo` and `modify_card_on_put`.

  Add `mrv dev serve-carddav`. **Check:** `cargo nextest run -p mrv-testkit fake_carddav`.
- [ ] **22.5.3 Detection.** `crates/mrv-contacts/src/carddav/detect.rs` uses
  `discover(DavKind::CardDav, …)`. A book is writable when the privilege set
  has `write`, `write-content`, `bind` or `all`. Gmail domains use the
  `www.googleapis.com` preset with OAuth. **Check:** port `test_cardDAV_detect.js`.
- [ ] **22.5.4 Sync both ways.** `crates/mrv-contacts/src/carddav/`:
  - `sync.rs`: `sync_book(book)` runs in order: send `deleted` rows (DELETE,
    then remove locally), send `dirty` rows (22.5.5), then pull.
  - `pull_v2.rs`: `sync-collection` with the stored token. A 400 or a
    `valid-sync-token` error falls back to a full fetch.
  - `pull_v1.rs`: compare `getctag`, list etags, multiget the changed hrefs,
    delete the missing ones.

  **Check:** port `test_cardDAV_syncV1.js` and `test_cardDAV_syncV2.js`.
- [ ] **22.5.5 Upload.** `carddav/push.rs`: PUT `text/vcard`. Convert to 3.0
  when the book has `vcard3` or the server's `supported-address-data` lacks 4.0.
  Then multiget the href to read back the server's version, because Google
  changes UID and path. A failed upload stays `dirty` for the next sync
  (`_sendCardToServer`). **Check:** port `test_cardDAV_serverModified.js` and
  `test_cardDAV_uploadQueue.js`.
- [ ] **22.5.6 Schedule, offline and UI.** Sync 30 s after start and then every
  `sync_minutes` (default 30); offline edits stay dirty and replay when the
  network returns. Add "Add CardDAV address book" (URL, username, password or
  OAuth, book choice) to `features/contacts/add-carddav/`. **Check:** port
  `test_cardDAV_offline.js`; component test for the dialog.
  **Design refs:** `dialog`, `settings-row`.
- [ ] **22.5.7 Commit.** `feat(contacts): carddav discovery and two-way sync`.

### 22.6 Contacts UI

**Outcome:** A Contacts tab for browsing and editing, and a contact hover card
in the reader.

- [ ] **22.6.1 Register the Contacts tab type.** Create `features/contacts/` in
  the standard feature layout. Export a `TabTypeDefinition` named `contacts`
  with `maxTabs: 1` and persisted state `{ bookId, contactId }`, register it in
  `app/tab-types.ts` (3.5.5), and add palette commands "Open contacts" and "New
  contact". **Check:** `contacts.test.tsx` opens the tab from
  the palette. **Design refs:** `tab-bar`.
- [ ] **22.6.2 Book list and contact list.** `features/contacts/book-list/` and
  `features/contacts/contact-list/`:
  - a virtualized list with letter group headers;
  - a search input filtering through `contacts.search`;
  - multi-select with delete;
  - empty and no-results states;
  - drag contacts onto a book to copy them.

  **Check:** component tests; 10k fixture contacts scroll without dropped
  frames (B4 method). **Design refs:** `contacts-list`, `empty-state`.
- [ ] **22.6.3 Contact card and editor.** `features/contacts/contact-card/` shows
  photo, name, emails, phones, addresses, organization, birthday and notes.
  "Write", "Search mail" and "Edit" actions. Edit mode uses the field list from
  `vcard-edit/` and saves through `contacts.save`. Unknown vCard properties are
  kept untouched. **Check:** test that editing a phone keeps an unknown
  `X-` property. **Design refs:** `contact-card`.
- [ ] **22.6.4 Group editor.** In the same card, groups list members with
  add/remove and an autocomplete field. **Check:** component test.
  **Design refs:** `contact-card`.
- [ ] **22.6.5 Hover card in the reader.** `features/reader/contact-hover/`:
  hovering a name in `message-header` for 400 ms opens a hover card from
  `contacts.lookupEmail`. Known people get card details with **Edit**;
  unknown ones get **Add to contacts**, which opens the editor prefilled with
  name and email. Keyboard: focus plus Enter opens it. **Check:**
  `contact-hover.test.tsx`. **Design refs:** `contact-card`, `message-header`.
- [ ] **22.6.6 Commit.** `feat(ui): contacts tab, contact card and reader hover card`.

## Learning site pages

Site: `learn/phase-22/`. Walkthrough topics:

1. `04-walkthrough/01-vcard-as-source-of-truth.md`: decision 0054, `VCard`, and `cached_fields` compared with `AddrBookDirectory.sys.mjs`.
2. `04-walkthrough/02-old-vcard-versions.md`: the 2.1 and 3.0 compatibility rules.
3. `04-walkthrough/03-contacts-schema.md`: `2201_contacts.sql`, `contact_emails` and groups as vCards.
4. `04-walkthrough/04-importing-contacts.md`: vCard, CSV detection and mapping, LDIF.
5. `04-walkthrough/05-collecting-addresses.md`: `collect_outgoing` and popularity.
6. `04-walkthrough/06-autocomplete-ranking.md`: `score`, `rank` and the ported Thunderbird tests.
7. `04-walkthrough/07-webdav-discovery.md`: `mrv_net::dav::discover`, shared with Phase 24.
8. `04-walkthrough/08-carddav-sync.md`: sync order, `sync-collection` vs `getctag`, read-back after PUT.
9. `04-walkthrough/09-contacts-tab-and-hover-card.md`: the tab type, list, card and hover card.

## How to test

**Automated**

| Test | Location | Covers |
|---|---|---|
| vCard vectors | `crates/mrv-contacts/tests/test_vcard.rs` | Ported `test_vCard*.js` and `test_vCardProperties.js` |
| Cached fields | `crates/mrv-contacts/src/vcard/cached_fields.rs` | Name, emails by PREF, search text |
| Repositories | `crates/mrv-store/src/contacts/` | Upsert, window, contains search, email lookup |
| Import | `crates/mrv-contacts/tests/test_import.rs` | vCard, CSV, TSV, LDIF fixtures |
| Collection | `crates/mrv-contacts/tests/test_collection.rs` | Collect, popularity, read-only book |
| Autocomplete | `crates/mrv-contacts/tests/test_autocomplete.rs` | Ported `test_nsAbAutoCompleteSearch1–7.js`, my domain |
| DAV helper | `crates/mrv-net/src/dav/` | Multistatus parsing, discovery order |
| CardDAV | `crates/mrv-contacts/tests/test_carddav_*.rs` | Detect, sync V1/V2, server changes, offline, vCard 3 |
| UI | `apps/desktop/src/features/contacts/**/*.test.tsx`, `features/reader/contact-hover/*.test.tsx` | Tab, list, editor, hover card |
| E2E | `apps/desktop/e2e/contacts.spec.ts` | Open tab, import, edit, autocomplete |

Command: `just test` (plus `cargo nextest run -p mrv-contacts` and `just e2e`)

**Manual checks**

1. Run "Open contacts" from the palette → the Contacts tab shows the two default books.
2. Import `fixtures/contacts/thunderbird-export.vcf` into Personal Address Book → all contacts appear with photos.
3. Import a Google CSV → the mapping step shows recognized columns; finish → contacts appear.
4. Send a message to `new.person@example.com` → it appears in Collected Addresses.
5. In the composer type `jo` → the contact you mailed most often is first.
6. `mrv dev serve-carddav`, add the book → contacts load; edit one in the fake server's admin endpoint → it updates after "Sync now"; edit one here → the server copy changes.
7. Turn the network off, edit a CardDAV contact, turn it on → the change reaches the server.
8. Hover a sender's name in the reader → the hover card shows; click **Add to contacts** → the editor opens prefilled.

## Done criteria

- [ ] The visible result works as described, checked by hand.
- [ ] Every step above is ticked.
- [ ] `just ci` passes (lint, sizes, tests, bindings fresh).
- [ ] Every Thunderbird test listed above has a ported Rust test that names its source.
- [ ] Autocomplete p95 ≤ 30 ms with 10,000 contacts; the Contacts tab opens a 10,000-contact book to first rows in ≤ 100 ms (B3 method); a CardDAV first sync of 1,000 cards on the fake server ≤ 10 s.
- [ ] Decisions 0054 and 0058 are recorded.
- [ ] The learning site `learn/phase-22/` builds with `just learn-phase 22`, all 9 walkthrough pages exist, and all includes resolve.
- [ ] The hub lists this phase.

## Post-phase checklist

- [ ] Remove dead code, debug logging and stray `TODO`s (each remaining TODO names a future step).
- [ ] Record any decisions in `plan/decisions/` and any plan changes in `plan/PLAN-CHANGES.md` (sub-phase 22.2a, the `mrv_net::dav` module, the four contacts tables, LDAP kept in the parking lot).
- [ ] Update `design/references/catalog.md` (accepted differences, missing references).
- [ ] Design provenance audit: every UI `.tsx` added in this phase starts with a `// design-ref:` line naming real surfaces and library entries, `check_work.py` passes, and no screen was invented where the library had a reference.
- [ ] Take demo screenshots into `learn/phase-22/src/images/` and fill `00-overview.md`.
- [ ] Build the learning site (`just learn`), add the phase row to `learn/hub/src/phases.md`, and merge the glossary.
- [ ] Mark the phase done in `plan/README.md`.
- [ ] Commit: `docs(plan): complete phase 22`.
- [ ] Demo the visible result to the user. List what was built, anything skipped and why, and any open questions.
