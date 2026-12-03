# Phase 23: Calendar invitations (iMIP)

> Part G: People and time · Previous: [Phase 22](phase-22-contacts.md) · Next: [Phase 24](phase-24-calendar.md)

## Goal and visible result

**Goal:** Read calendar invitations in mail and answer them. A new
`mrv-calendar` crate parses iCalendar, finds `text/calendar` parts, shows an
invitation card in the reader, and sends iTIP replies (RFC 5546) by email
through the Phase 14 send queue (iMIP, RFC 6047). Accepted events are stored in
a local calendar, which Phase 24 turns into a full calendar.

**Visible result:**

1. Import `crates/mrv-testkit/fixtures/imip/` (invites from Google Calendar,
   Outlook, Thunderbird and Apple) with `mrv import <dir> --kind eml`. Open one: an
   **invitation card** above the body shows title, date and time in your time
   zone, location, organizer, attendees and "Every Tuesday" for a recurring one.
2. Click **Accept**. A reply "Accepted: Team sync" goes to the organizer through
   the outbox (visible in the fake SMTP server log), and the card now says
   "You accepted". `mrv calendar events --upcoming` lists the event.
3. Open the fixture update for the same meeting (new time): the card says
   "This invitation was updated", highlights the new time, and asks again.
4. Open the fixture cancellation: the card says "This event was cancelled" with
   **Remove from calendar**.

## Pre-phase checklist

- [ ] Phase 22 is marked done in `plan/README.md`.
- [ ] Read the Phase 4, 5, 9, 13, 14 and 15 files. This file uses: `mrv import <path> --kind eml` (4.4), `build_part_tree` and `PartNode` in `mrv-mime` (5.1.1), `features/reader/message-card/` (5.7.3), `CoreEvent::MessageBodyReady` (9.7.3) and `CoreEvent::MessagesIngested`. From Phases 13 and 14: `OutgoingMessage` and `build_message` (13.1.1) and `ComposeService::enqueue_raw` (14.4.2a). If any name differs, fix this file first.
- [ ] Decision 0054 (vCard crate) is recorded. If it chose `calcard`, 23.2.1 starts from it.
- [ ] Read every file in "Thunderbird reference files" below.
- [ ] Open every design surface listed in "Notion Mail design reference" in `design/references/catalog.md`.
- [ ] **Design-first:** run `python3 .claude/skills/mrvmail/scripts/design.py refs 23` and open every Figma frame (Figma tools; `design.py figma <label>` gives fileKey/nodeId) and screenshot it lists. Build from those references, never from memory (rules §6).

## Thunderbird reference files

| Path | What to study | Copy / Simplify / Skip |
|---|---|---|
| `TB/calendar/base/src/CalMimeConverter.sys.mjs` | `convertToHTML`: parse the part, take the first event, use an override when the master is faked (`X-MOZ-FAKED-MASTER`), set the sender from `From` | **Copy** the event choice and faked-master rule |
| `TB/calendar/base/content/imip-bar.js` | `showImipBar`, `setupOptions` (ignore a stale result when the message changed), `executeAction` with `ACCEPTED`, `TENTATIVE`, `DECLINED`, "don't send" variants | **Copy** the flow; rebuild as a card |
| `TB/calendar/base/modules/utils/calItipUtils.sys.mjs` | `getSequence`, `getStamp`, `compare` (sequence first, then DTSTAMP); `processItipItem` and its method list (`REQUEST`, `REQUEST:UPDATE`, `REQUEST:UPDATE-MINOR`, `REPLY`, `CANCEL`, `PUBLISH`, `COUNTER`…); `getOptionsText` (which buttons for which method); `ItipItemFinder` (major vs minor update by sequence, keep PARTSTAT on minor updates, CANCEL of an occurrence modifies the parent); `getInvitedAttendee`, `isOpenInvitation`, `isOrganizedByOther` | **Copy** the classification and rules |
| `TB/calendar/itip/CalItipEmailTransport.sys.mjs` | `_prepareItems` (subject and body per method and PARTSTAT, remove RSVP before replying, append COMMENT); `_createTempImipFile` (multipart/mixed with multipart/alternative text/plain + `text/calendar; method=…`, plus `application/ics` `invite.ics`) | **Copy** the message shape |
| `TB/calendar/itip/CalItipOutgoingMessage.sys.mjs` | One outgoing message: method, recipients, item, sender, `autoResponse` | **Simplify** into `ItipOutgoing` |
| `TB/calendar/base/modules/utils/calInvitationUtils.sys.mjs` | `createInvitationOverlay`, `updateInvitationOverlay` (mark changed fields between old and new event), `createAttendeesList` | **Copy** which fields are shown and how changes are marked |
| `TB/calendar/base/content/dialogs/calendar-itip-identity-dialog.js` | Asking which identity replies when none matches an attendee | **Copy** as a small dialog |

**Thunderbird tests to port** (in `TB/calendar/test/unit/`): `test_itip_utils.js`
(sequence and stamp comparison, invited attendee, open invitation),
`test_imip.js` (the outgoing message shape), `test_invitationutils.js`
(changed-field detection), `test_ics_parser.js` (parser edge cases).

## Notion Mail design reference

| Surface | Used in steps | Notes |
|---|---|---|
| `invite-card` | 23.3.2–23.3.4, 23.5.3 | New, responded, updated, cancelled, past, error; light and dark |
| `message-card` | 23.3.2 | The card sits between the header and the body |
| `dropdown-menu` | 23.3.3 | "Send response" / "Don't send" and the comment option |
| `dialog` | 23.4.4 | Identity choice when no identity matches |
| `toast` | 23.4.5 | "Reply sent" / "Reply queued (offline)" |
| `inbox-row` | 23.3.5 | Small calendar marker on rows that hold an invitation |

**Library entries** (from `design/references/usage-map.md`; `design.py refs 23` lists the exact Figma entries):
every icon comes from **U1** icons (Notion Icons); this phase also builds from **U3** delivery and payment illustrations (Ecommerce Club); **U5** document layout (Page 1, Page 2, Wikis); **U6** right side panel (Page 2).
Each UI file records the entries it used in its `// design-ref:` line.

## Data model changes

`crates/mrv-store/migrations/2301_calendar_core.sql`. These tables are listed
under Phase 24 in 06-data-model; they move here so accepted invitations have a
home (decision 0056). Phase 24 extends them.

```sql
CREATE TABLE calendars (
  id INTEGER PRIMARY KEY,
  uid TEXT NOT NULL UNIQUE,
  name TEXT NOT NULL,
  color TEXT,
  kind TEXT NOT NULL CHECK (kind IN ('local','caldav')),
  account_id INTEGER REFERENCES accounts(id) ON DELETE CASCADE,
  read_only INTEGER NOT NULL DEFAULT 0,
  is_default INTEGER NOT NULL DEFAULT 0,
  sort_order INTEGER NOT NULL DEFAULT 0,
  created_at INTEGER NOT NULL);
CREATE TABLE events (
  id INTEGER PRIMARY KEY,
  calendar_id INTEGER NOT NULL REFERENCES calendars(id) ON DELETE CASCADE,
  uid TEXT NOT NULL,
  ical TEXT NOT NULL,                 -- full VCALENDAR (master + overrides): source of truth
  summary TEXT NOT NULL DEFAULT '',
  location TEXT,
  start_at INTEGER NOT NULL,          -- UTC ms of the master DTSTART
  end_at INTEGER NOT NULL,            -- UTC ms of the master end
  all_day INTEGER NOT NULL DEFAULT 0,
  tzid TEXT,                          -- NULL for floating or UTC
  is_recurring INTEGER NOT NULL DEFAULT 0,
  sequence INTEGER NOT NULL DEFAULT 0,
  dtstamp INTEGER,
  organizer TEXT,                     -- mailto address, lowercased
  my_partstat TEXT,                   -- NEEDS-ACTION|ACCEPTED|TENTATIVE|DECLINED, NULL if not invited
  status TEXT,                        -- TENTATIVE|CONFIRMED|CANCELLED
  source_message_id INTEGER REFERENCES messages(id) ON DELETE SET NULL,
  updated_at INTEGER NOT NULL,
  UNIQUE(calendar_id, uid));
CREATE INDEX events_range ON events(calendar_id, start_at, end_at);
CREATE INDEX events_uid ON events(uid);
INSERT INTO calendars (uid, name, kind, is_default, created_at)
  VALUES (lower(hex(randomblob(16))), 'Calendar', 'local', 1, CAST(strftime('%s','now') AS INTEGER) * 1000);
```

Messages that carry an invitation get `message_properties` rows `imip.method`
and `imip.part_id`.

## Sub-phases and steps

### 23.1 Finding `text/calendar` parts

**Outcome:** For any message, the core knows whether it holds an invitation,
which part it is in, and its iTIP method.

- [ ] **23.1.1 Create the crate.** `crates/mrv-calendar/src/lib.rs` and
  `error.rs` (`CalendarError`: `Parse`, `NoEvent`, `UnsupportedMethod`,
  `NoIdentity`, `Store`). Depends on `mrv-mime`, `mrv-store`, `mrv-types`.
  **Check:** `cargo check -p mrv-calendar`.
- [ ] **23.1.2 Find the part.** `crates/mrv-calendar/src/imip/find_part.rs`:
  `fn find_calendar_part(tree: &PartNode) -> Option<CalendarPartRef { part_id, method }>`.
  Rules:
  - Prefer `text/calendar` inside `multipart/alternative`. If there is none,
    take any `text/calendar`, then `application/ics` or an attachment named
    `*.ics`.
  - When both a `text/calendar` and an `application/ics` hold the same
    content, use the `text/calendar` one (Thunderbird sends both,
    `_createTempImipFile`).
  - The method comes from the `method=` parameter, else from `METHOD` in the
    body.

  **Check:** unit tests with fixture trees from Google, Outlook,
  Thunderbird and Apple.
- [ ] **23.1.3 Record it.** `crates/mrv-calendar/src/imip/listener.rs`
  subscribes to `CoreEvent::MessageBodyReady { id }` and
  `CoreEvent::MessagesIngested { ids }`. For messages with a full body
  (`body_state = 3`) it builds the part tree, calls `find_calendar_part`, and
  writes `message_properties` `imip.method` and `imip.part_id`. Batches go
  through a `calendar.imip_scan` job. Add `CalendarService::invitation_part(message_id)`
  for messages opened before the scan ran. **Check:**
  `crates/mrv-calendar/tests/find_part_ingest.rs`.
- [ ] **23.1.4 Add the fixtures.** `crates/mrv-testkit/fixtures/imip/`: REQUEST
  (single, recurring weekly, occurrence-only), REQUEST update (major and minor),
  CANCEL (whole and one occurrence), REPLY, PUBLISH, COUNTER; from Google,
  Outlook (Windows TZIDs) and Thunderbird. Each has a `README.md` line about
  its origin. **Check:** `mrv import crates/mrv-testkit/fixtures/imip/ --kind eml`.
- [ ] **23.1.5 Commit.** `feat(calendar): find calendar parts in messages`.

### 23.2 iCalendar parsing

**Outcome:** Invitations parse into a typed event view with correct times, and
events can be stored in the local calendar.

- [ ] **23.2.1 Record decision 0055.** Write `plan/decisions/0055-icalendar-crate.md`.
  Run the fixtures and `test_ics_parser.js` vectors through `calcard` (if 0054
  chose it), `icalendar` and `ical`. Criteria: round trip of unknown properties
  and `X-` parameters, `VTIMEZONE` support, `RECURRENCE-ID` overrides, folded
  lines, and bad input that does not panic. **Check:** the record lists the
  results.
- [ ] **23.2.2 Event view.** `crates/mrv-calendar/src/ical/event_view.rs`:
  `struct InviteEvent { uid, sequence, dtstamp, start: CalTime, end: CalTime, all_day, summary, location, description, organizer: Option<Party>, attendees: Vec<Attendee>, rrule: Option<String>, recurrence_id: Option<CalTime>, status }`
  and `fn parse_invite(ics: &str) -> Result<ParsedInvite { method, events: Vec<InviteEvent> }, CalendarError>`.
  `DURATION` instead of `DTEND` and a missing end are handled per RFC 5545
  §3.6.1. An occurrence-only invite uses the override as the event
  (`X-MOZ-FAKED-MASTER` rule). **Check:** port the `test_ics_parser.js` cases
  into `crates/mrv-calendar/tests/test_ics_parser.rs`.
- [ ] **23.2.3 Resolve time zones.** `crates/mrv-calendar/src/ical/tz/resolve.rs`:
  `fn resolve_tzid(tzid: &str, vtimezones: &[VTimezone]) -> TzSource`, tried in
  order:
  1. IANA names through `chrono-tz`;
  2. Thunderbird's old `/mozilla.org/<stamp>/` prefix stripped, and `Z` as
     UTC (`CalTimezoneService.sys.mjs` `getTimezone`);
  3. Windows names (`Pacific Standard Time`) through a table generated from
     CLDR `windowsZones.xml` into `tz/windows_zones.rs`;
  4. the `VTIMEZONE` embedded in the invite.

  Floating times use the app time zone. **Check:** unit tests for each source,
  including an Outlook invite.
- [ ] **23.2.4 Recurrence text.** `crates/mrv-calendar/src/ical/rrule_text.rs`:
  `fn describe_rrule(rrule, start) -> String` for DAILY, WEEKLY with BYDAY,
  MONTHLY by day or weekday, YEARLY, with INTERVAL, COUNT and UNTIL; anything
  else returns "Repeats". **Check:** table tests.
- [ ] **23.2.5 Store events.** Record `plan/decisions/0056-calendar-storage.md`:
  the full VCALENDAR text is the source of truth (as vCards in Phase 22), with
  cached columns for range queries; the tables are created here and extended
  in Phase 24. Add `2301_calendar_core.sql` and
  `crates/mrv-store/src/calendar/events_repo.rs` with `upsert_event`,
  `event_by_uid(uid)` (any calendar), `set_my_partstat`, `delete_event` and
  `upcoming(limit)`. Add `mrv calendar events --upcoming`
  (`crates/mrv-cli/src/commands/calendar/events.rs`). **Check:**
  `cargo nextest run -p mrv-store calendar`.
- [ ] **23.2.6 Commit.** `feat(calendar): parse icalendar invitations and store events`.

### 23.3 Invitation card UI

**Outcome:** Opening a message with an invitation shows a card with the event
and the right actions for its state.

- [ ] **23.3.1 Classify the invitation.** `crates/mrv-calendar/src/itip/classify.rs`:
  `fn classify(invite: &ParsedInvite, stored: Option<&StoredEvent>, me: &[Identity]) -> InviteState`,
  a port of `ItipItemFinder` and `getOptionsText`. Results:
  - `NewRequest`;
  - `UpdateMajor` (higher sequence);
  - `UpdateMinor` (same sequence, newer DTSTAMP);
  - `AlreadyProcessed` (not newer, by `compare`: sequence, then DTSTAMP);
  - `Cancelled`, `CancelledOccurrence`;
  - `ReplyFromAttendee { who, partstat }`;
  - `Publish`;
  - `Unsupported(method)` for COUNTER, REFRESH, DECLINECOUNTER and ADD.

  **Check:** port the comparison and invited-attendee cases of
  `test_itip_utils.js`.
- [ ] **23.3.2 Invitation view command.** `CalendarService::invitation(message_id) -> Option<InvitationView>`
  returns the event view with times in UTC and the source zone, the recurrence
  text, `InviteState`, my PARTSTAT, and the changed fields for updates (23.5.2).
  Tauri command `calendar_invitation`; regenerate bindings. Build
  `features/reader/invite-card/` in the standard feature layout: title, a date
  line in the user's zone (plus the organizer's zone when it differs), location
  (links open in the browser after the Phase 5 link rules), organizer,
  attendees (first 5, then "+N"), recurrence text, and description collapsed to
  3 lines. Place it between the header and the body in `message-card`.
  **Check:** `invite-card.test.tsx` with fixtures for each state.
  **Design refs:** `invite-card`, `message-card`.
- [ ] **23.3.3 Actions.** For `NewRequest` and `UpdateMajor`, show **Accept**,
  **Maybe** and **Decline**. A menu on each has "Send response" (default),
  "Don't send response" and "Add a comment…", following the
  `imipAcceptButton_*` variants. `Publish` shows **Add to calendar**.
  `UpdateMinor` shows **Update** (`REQUEST:UPDATE-MINOR` → update button).
  Past events show "This event has ended" and no buttons. **Check:** component
  tests per state. **Design refs:** `invite-card`, `dropdown-menu`.
- [ ] **23.3.4 Stale results.** The card keeps the message ID it was loaded for
  and drops a late result for another message (`setupOptions` in
  `imip-bar.js`). **Check:** test switches messages while the query is pending.
  **Design refs:** `invite-card`.
- [ ] **23.3.5 Row marker.** Rows whose message has `imip.method` show a small
  calendar icon before the subject. **Check:** `message-row.test.tsx` case.
  **Design refs:** `inbox-row`.
- [ ] **23.3.6 Commit.** `feat(reader): invitation card`.

### 23.4 iTIP replies

**Outcome:** Accept, Maybe and Decline send a correct iTIP REPLY by email and
update the local calendar.

- [ ] **23.4.1 Build the REPLY.** `crates/mrv-calendar/src/itip/reply.rs`:
  `fn build_reply(event: &InviteEvent, me: &Party, partstat: PartStat, comment: Option<&str>) -> String`.
  The VCALENDAR has `METHOD:REPLY` and one VEVENT with:
  - `UID`, `SEQUENCE`, a new `DTSTAMP`, `ORGANIZER`, `DTSTART`/`DTEND`,
    `SUMMARY`;
  - `RECURRENCE-ID` when replying to one occurrence;
  - only my `ATTENDEE`, with the new `PARTSTAT` and no `RSVP` (RFC 5546
    §3.2.3; `_prepareItems`);
  - `COMMENT` when given.

  **Check:** `insta` snapshot tests for the three PARTSTAT values.
- [ ] **23.4.2 Build the email.** `crates/mrv-calendar/src/itip/reply_mime.rs`:
  `fn build_itip_email(out: &ItipOutgoing) -> Vec<u8>` through `build_message`
  (13.1.1), with Thunderbird's shape:
  - `multipart/mixed` containing a `multipart/alternative` (text/plain body +
    `text/calendar; method=REPLY; charset=UTF-8`) and an `application/ics`
    attachment `invite.ics`;
  - the subject "Accepted: …", "Tentative: …" or "Declined: …";
  - the body names the attendee, with the comment appended.

  **Check:** port the message-shape assertions of `test_imip.js`.
- [ ] **23.4.3 Pick the identity.** `crates/mrv-calendar/src/itip/identity.rs`:
  `fn invited_identity(event, identities) -> Option<IdentityId>` matches
  `mailto:` attendee addresses case-insensitively (`getInvitedAttendee`).
  **Check:** unit tests, including mixed-case addresses.
- [ ] **23.4.4 Ask when no identity matches.** When none matches, the card
  opens a dialog to choose an identity (`calendar-itip-identity-dialog.js`).
  That address replies as a new attendee. **Check:** component test.
  **Design refs:** `dialog`.
- [ ] **23.4.5 Respond.** `CalendarService::respond(message_id, partstat, send: bool, comment)`:
  in one transaction, upsert the event into the default calendar with
  `my_partstat` and `source_message_id`, and mark the message read. If `send`,
  queue the email with `ComposeService::enqueue_raw` (14.4.2a) addressed to the organizer. Offline,
  it waits in the outbox like any mail. The UI shows a toast. **Check:**
  `crates/mrv-calendar/tests/respond.rs` against the fake SMTP server: one
  message to the organizer and an event row with `ACCEPTED`.
  **Design refs:** `toast`.
- [ ] **23.4.6 Commit.** `feat(calendar): send itip replies through the outbox`.

### 23.5 Updates and cancellations

**Outcome:** Updates, cancellations and replies from attendees change the
stored event correctly and are shown clearly.

- [ ] **23.5.1 Apply updates.** `crates/mrv-calendar/src/itip/apply_update.rs`:
  - Major update: replace the stored VCALENDAR, reset `my_partstat` to
    `NEEDS-ACTION`, and wait for the user's answer.
  - Minor update (**Update** button): replace it but keep `my_partstat`
    (`ItipItemFinder`).
  - An older message changes nothing.

  **Check:** tests with the fixture update pairs.
- [ ] **23.5.2 Show what changed.** `crates/mrv-calendar/src/itip/diff.rs`:
  `fn changed_fields(old, new) -> Vec<ChangedField>` for time, location,
  summary, description and attendees added or removed
  (`updateInvitationOverlay`). The card marks changed rows and shows the old
  time struck through. **Check:** port `test_invitationutils.js` change cases.
- [ ] **23.5.3 Apply cancellations.** `itip/apply_cancel.rs`:
  - A whole-event CANCEL sets `status = CANCELLED`; **Remove from calendar**
    deletes the row.
  - A CANCEL with `RECURRENCE-ID` adds an `EXDATE` to the master (or removes
    the override) and keeps the rest (`ItipItemFinder` CANCEL branch).
  - A CANCEL for an unknown UID shows "This event is not in your calendar".

  **Check:** tests for all three. **Design refs:** `invite-card`.
- [ ] **23.5.4 Replies from attendees.** For `ReplyFromAttendee` on an event we
  organize (events with attendees come in Phase 24.5), update that attendee's
  `PARTSTAT` if the reply is not older; the card shows "Alice accepted".
  Replies for unknown events show "This event is not in your calendar".
  **Check:** unit test.
- [ ] **23.5.5 Commit.** `feat(calendar): handle invitation updates, cancellations and replies`.

## Learning site pages

Site: `learn/phase-23/`. Walkthrough topics:

1. `04-walkthrough/01-imip-in-a-mail-client.md`: what iTIP and iMIP are, and the methods we support.
2. `04-walkthrough/02-finding-the-calendar-part.md`: `find_calendar_part` and the Google, Outlook and Thunderbird shapes.
3. `04-walkthrough/03-parsing-icalendar.md`: decision 0055, `parse_invite` and the faked-master rule.
4. `04-walkthrough/04-time-zones-in-invites.md`: `resolve_tzid`, Windows names and embedded `VTIMEZONE`.
5. `04-walkthrough/05-classifying-an-invitation.md`: `classify` and `compare`, from `ItipItemFinder`.
6. `04-walkthrough/06-the-invitation-card.md`: the card's states and actions.
7. `04-walkthrough/07-sending-a-reply.md`: `build_reply`, `build_itip_email` and the outbox.
8. `04-walkthrough/08-updates-and-cancellations.md`: `apply_update`, `changed_fields` and `apply_cancel`.

## How to test

**Automated**

| Test | Location | Covers |
|---|---|---|
| Part finding | `crates/mrv-calendar/src/imip/find_part.rs` | Alternative vs attachment, duplicates, method source |
| Parser | `crates/mrv-calendar/tests/test_ics_parser.rs` | Ported `test_ics_parser.js`, DURATION, faked master |
| Time zones | `crates/mrv-calendar/src/ical/tz/resolve.rs` | IANA, legacy prefix, Windows, VTIMEZONE |
| Classification | `crates/mrv-calendar/tests/test_itip_utils.rs` | Sequence/stamp compare, invited attendee, states |
| Reply | `crates/mrv-calendar/src/itip/reply.rs` (snapshots) | REPLY content per PARTSTAT |
| Reply email | `crates/mrv-calendar/tests/test_imip.rs` | MIME shape, subject, attachment |
| Respond | `crates/mrv-calendar/tests/respond.rs` | Outbox message and event row |
| Updates and cancels | `crates/mrv-calendar/tests/apply_itip.rs`, `test_invitationutils.rs` | Major/minor, diff, occurrence cancel |
| Card | `apps/desktop/src/features/reader/invite-card/*.test.tsx` | Every state, stale results |
| E2E | `apps/desktop/e2e/invitations.spec.ts` | Open, accept, update, cancel with fixtures |

Command: `just test` (plus `cargo nextest run -p mrv-calendar` and `just e2e`)

**Manual checks**

1. `mrv import crates/mrv-testkit/fixtures/imip/ --kind eml` and open the Google invite → the card shows the right local time and "Every Tuesday".
2. Click **Accept** → toast "Reply sent"; the fake SMTP log shows "Accepted: Team sync" to the organizer with a `text/calendar; method=REPLY` part.
3. Run `mrv calendar events --upcoming` → the event is listed.
4. Open the Outlook invite (Windows time zone) → the time matches Outlook's own display, converted to your zone.
5. Open the major update → "This invitation was updated", the new time is marked, and the buttons are back.
6. Open the minor update → **Update** only; after clicking, your answer is still "Accepted".
7. Open the occurrence cancellation → "This occurrence was cancelled"; the rest of the series stays.
8. Choose **Decline** with "Don't send response" → no outbox message; the card shows "You declined".

## Done criteria

- [ ] The visible result works as described, checked by hand.
- [ ] Every step above is ticked.
- [ ] `just ci` passes (lint, sizes, tests, bindings fresh).
- [ ] Every Thunderbird test listed above has a ported Rust test that names its source.
- [ ] The invitation card appears within 50 ms of the message body (measured with a `performance.mark` `mrv:invite-card` after `mrv:message-rendered`, B6 method).
- [ ] Replies from mrvmail are accepted by Google Calendar and Outlook (checked once with `just smoke-live` and the user's test accounts).
- [ ] Decisions 0055 and 0056 are recorded.
- [ ] The learning site `learn/phase-23/` builds with `just learn-phase 23`, all 8 walkthrough pages exist, and all includes resolve.
- [ ] The hub lists this phase.

## Post-phase checklist

- [ ] Remove dead code, debug logging and stray `TODO`s (each remaining TODO names a future step).
- [ ] Record any decisions in `plan/decisions/` and any plan changes in `plan/PLAN-CHANGES.md` (`calendars` and `events` move from Phase 24 to `2301_calendar_core.sql`; COUNTER and REFRESH stay unsupported).
- [ ] Update `design/references/catalog.md` (accepted differences, missing references).
- [ ] Design provenance audit: every UI `.tsx` added in this phase starts with a `// design-ref:` line naming real surfaces and library entries, `check_work.py` passes, and no screen was invented where the library had a reference.
- [ ] Take demo screenshots into `learn/phase-23/src/images/` and fill `00-overview.md`.
- [ ] Build the learning site (`just learn`), add the phase row to `learn/hub/src/phases.md`, and merge the glossary.
- [ ] Mark the phase done in `plan/README.md`.
- [ ] Commit: `docs(plan): complete phase 23`.
- [ ] Demo the visible result to the user. List what was built, anything skipped and why, and any open questions.
