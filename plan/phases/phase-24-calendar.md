# Phase 24: Calendar and CalDAV

> Part G: People and time · Previous: [Phase 23](phase-23-invitations.md) · Next: [Phase 25](phase-25-openpgp.md)

## Goal and visible result

**Goal:** Turn the Phase 23 local calendar into a full calendar: several
calendars, CalDAV discovery and two-way sync, correct recurrence and time
zones, week and month views, an event editor that can invite people, and
reminders with desktop notifications.

**Visible result:**

1. Run "Open calendar" from the command palette. A **Calendar** tab opens on
   this week, with the events accepted in Phase 23 and a calendar list on the
   left.
2. Add a CalDAV account from `mrv dev serve-caldav --seed caldav-basic` (or
   Fastmail, Nextcloud, Google). Its calendars appear with their colors, and a
   weekly meeting shows on every Tuesday, also across a DST change.
3. Drag in the week grid to create "Lunch" and set a 10-minute reminder. Edit
   it from the fake server's other client: the change appears after the next
   sync. Switch to month view: "Lunch" is in its day cell.
4. Ten minutes before "Lunch", a desktop notification appears with **Snooze**
   and **Dismiss**.
5. Add `alice@example.com` as an attendee and save: Alice gets an invitation
   email (or the server sends it, for calendars with server scheduling).

## Pre-phase checklist

- [ ] Phase 23 is marked done in `plan/README.md`.
- [ ] Read the Phase 3, 10, 22 and 23 files. This file uses: `TabTypeDefinition` and `app/tab-types.ts` (3.5.1, 3.5.5), the notification path from 10.4.5 (`src-tauri/src/features/notifications/show.rs`, fed by a `CoreEvent`), the sleep watcher `crates/mrv-net/src/connectivity/sleep_watch.rs` (10.3.4), `mrv_net::dav` and `SrvResolver` (22.5.1, 21.4.2), the contact autocomplete (22.4), and `mrv-calendar` with `build_itip_email`, `resolve_tzid` and `events_repo.rs` (23). If any name differs, fix this file first.
- [ ] **User action (optional):** a CalDAV test account for `just smoke-live`. For Google Calendar, the Phase 7 Google OAuth client needs the `https://www.googleapis.com/auth/calendar` scope (`GOOGLE_SCOPES.caldav` in `TB/mailnews/base/src/OAuth2Providers.sys.mjs`). Agents never enter passwords.
- [ ] **User decision (24.4.1):** the first day of the week default (Thunderbird's `calendar.week.start` is Sunday) and whether declined events are hidden by default.
- [ ] Read every file in "Thunderbird reference files" below.
- [ ] Open every design surface listed in "Notion Mail design reference" in `design/references/catalog.md`.
- [ ] **Design-first:** run `python3 .claude/skills/mrvmail/scripts/design.py refs 24` and open every Figma frame (Figma tools; `design.py figma <label>` gives fileKey/nodeId) and screenshot it lists. Build from those references, never from memory (rules §6).

## Thunderbird reference files

| Path | What to study | Copy / Simplify / Skip |
|---|---|---|
| `TB/calendar/providers/caldav/CalDavProvider.sys.mjs` | `detectCalendars` order: Google OAuth, the location itself, `dnsSRV` (`_caldavs._tcp`, password only for the entered site), `.well-known/caldav`, the server root | **Copy** the order through `mrv_net::dav` |
| `TB/calendar/providers/caldav/CalDavCalendar.sys.mjs` | `checkDavResourceType` (`supported-report-set` with `sync-collection` → WebDAV sync, else `getctag`), `safeRefresh`, `getUpdatedItems`, `checkPrincipalsNameSpace` (`calendar-home-set`, schedule inbox/outbox), `doModifyItem` (`If-Match` etag), `doDeleteItem`, 409/412 → `promptOverwrite` | **Copy** the sync logic. **Skip** the schedule inbox (we use iMIP email) |
| `TB/calendar/providers/caldav/modules/CalDavSession.sys.mjs` | Per-calendar auth: saved password wins over OAuth; OAuth module per session | **Copy** |
| `TB/calendar/providers/caldav/modules/CalDavRequest.sys.mjs` | `CalDavItemRequest` (`If-Match`), `CalDavDeleteItemRequest`, `CalDavPropfindRequest`, redirect handling, `HttpConflictError` | **Copy** request shapes |
| `TB/calendar/providers/caldav/modules/CalDavRequestHandlers.sys.mjs` | `CalDavEtagsHandler` (etag listing), `CalDavWebDavSyncHandler` (sync-collection responses) | **Copy** the response handling |
| `TB/calendar/base/src/CalRecurrenceInfo.sys.mjs` | `getNextOccurrence` and occurrence listing: negative items (EXDATE) mapped first, RDATEs, the exception map for overrides, an EXDATE of type DATE matching a DATE-TIME start (bug 734245) | **Copy** the rules on top of the chosen recurrence crate |
| `TB/calendar/base/src/CalTimezoneService.sys.mjs` | `UTC` and `floating` zones, `getTimezone` (`/mozilla.org/` prefix, `Z`), default zone from the system or a pref | **Copy** (started in 23.2.3) |
| `TB/calendar/base/src/CalAlarmService.sys.mjs` | `startup` (scan ±1 month on first run, then every 6 h `kHoursBetweenUpdates`), `addAlarmsForItem` (DISPLAY only, all-day alarms at local midnight, snooze only later), `snoozeAlarm`, `dismissAlarm`, `findAlarms`, `wake_notification` rescans, `calendar.alarms.showmissed` | **Copy**. **Simplify**: acks and snoozes in a local table instead of `X-MOZ-*` properties |
| `TB/calendar/base/src/CalAlarmMonitor.sys.mjs` | How fired alarms become UI (dialog plus sound) | **Simplify**: desktop notification plus an in-app list |
| `TB/calendar/base/modules/utils/calItipUtils.sys.mjs` | `prepareSequence` (bump SEQUENCE when DTSTART, DTEND, DURATION, RDATE, RRULE, EXDATE, STATUS or LOCATION change), `checkAndSend`, `isSchedulingCalendar`, `adaptScheduleAgent` | **Copy** |
| `TB/calendar/base/content/calendar-multiday-view.js` | `MozCalendarEventColumn.computeEventLayoutInfo` and `relayout` (overlap columns), the time indicator | **Copy** the layout idea |
| `TB/calendar/base/content/calendar-month-view.js` | Month grid, week start, days from other months | **Copy** the grid rules |
| `TB/calendar/base/content/dialogs/` | `calendar-event-dialog-recurrence.js`, `calendar-event-dialog-reminder.js`, `calendar-event-dialog-timezone.js`, `calendar-event-dialog-attendees.js`, `calendar-occurrence-prompt.js` (this occurrence or all) | **Copy** the fields and choices; rebuild the UI |
| `TB/calendar/base/calendar.js` | Defaults: `calendar.alarms.showmissed` (false), `calendar.alarms.onforevents` (0), `calendar.alarms.eventalarmlen` (15), `calendar.week.start` (0) | **Copy** the defaults |
| `TB/calendar/test/CalDAVServer.sys.mjs` | Fake CalDAV server | **Copy** into `mrv-testkit` |

**Thunderbird tests to port** (in `TB/calendar/test/unit/` unless noted):
`test_recur.js`, `test_recurrence_utils.js`, `test_timezone.js`,
`test_timezone_definition.js`, `test_alarm.js`, `test_alarmservice.js`,
`test_alarmutils.js`, `test_caldav_requests.js`, `test_caldav_uidCollision.js`,
`test_caldav_offline_modify_playback.js`, and
`TB/calendar/test/unit/providers/test_caldavCalendar_cached.js`.

## Notion Mail design reference

| Surface | Used in steps | Notes |
|---|---|---|
| `calendar-week` | 24.4.2–24.4.5 | Time grid, all-day lane, now line, overlaps, drag states. Month view follows it until `calendar-month` exists (reported) |
| `calendar-event-editor` | 24.5.1–24.5.4 | Quick popover and full editor, recurrence and reminder pickers |
| `sidebar`, `sidebar-item` | 24.4.6 | Calendar list with color dots and toggles |
| `tab-bar` | 24.4.1 | Calendar tab icon and title |
| `notifications-desktop` | 24.6.3 | Reminder title, time, location, actions |
| `toast` | 24.6.4 | In-app reminder while the window is focused |
| `dialog` | 24.2.5, 24.5.3 | Add CalDAV account, "this event or all events" |
| `empty-state` | 24.4.2 | No calendars, empty week |

**Library entries** (from `design/references/usage-map.md`; `design.py refs 24` lists the exact Figma entries):
every icon comes from **U1** icons (Notion Icons); this phase also builds from **U2** illustrations (Notion Club, Office Club); **U3** delivery and payment illustrations (Ecommerce Club); **U4** sidebar chrome (Page 1, Page 2, Notion, Homepage); **U10** forms (Contact Sales); **U17** wallpapers (Notion Wallpapers).
Each UI file records the entries it used in its `// design-ref:` line.

## Data model changes

`crates/mrv-store/migrations/2401_calendar.sql` extends the Phase 23 tables:

```sql
ALTER TABLE events ADD COLUMN recur_until INTEGER;   -- UTC ms end of the last occurrence or override; NULL = endless or not recurring
ALTER TABLE events ADD COLUMN alarm_triggers TEXT;   -- JSON list of DISPLAY alarms on the master: {related, offset_ms} or {absolute_ms}
ALTER TABLE events ADD COLUMN remote_href TEXT;
ALTER TABLE events ADD COLUMN remote_etag TEXT;
ALTER TABLE events ADD COLUMN sync_state TEXT NOT NULL DEFAULT 'synced'
  CHECK (sync_state IN ('synced','new','dirty','deleted','conflict'));
CREATE INDEX events_recurring ON events(start_at, recur_until) WHERE is_recurring = 1;
CREATE TABLE calendar_properties (
  calendar_id INTEGER NOT NULL REFERENCES calendars(id) ON DELETE CASCADE,
  name TEXT NOT NULL, value ANY,     -- dav_url, username, credential_ref, ctag, sync_token, supports_sync,
                                     -- server_scheduling, refresh_minutes, visible
  PRIMARY KEY(calendar_id, name));
CREATE TABLE alarm_state (
  event_id INTEGER NOT NULL REFERENCES events(id) ON DELETE CASCADE,
  occurrence_start INTEGER NOT NULL, -- UTC ms of the occurrence (its RECURRENCE-ID)
  alarm_index INTEGER NOT NULL,
  acknowledged_at INTEGER,
  snoozed_until INTEGER,
  PRIMARY KEY(event_id, occurrence_start, alarm_index));
```

Occurrences are not stored. A range query takes non-recurring events from
`events_range` and recurring ones from `events_recurring`, then expands the
recurring ones in Rust (decision 0057). Settings (`app` scope):
`calendar.week_start` (0), `calendar.show_declined` (false),
`calendar.default_reminder_minutes` (null), `calendar.show_missed_alarms`
(false), `calendar.timezone` (system).

## Sub-phases and steps

### 24.1 Calendar model and storage

**Outcome:** Several calendars, events with recurrence data and alarms in the
cache columns, and a range query API.

- [ ] **24.1.1 Add the migration and repositories.** Add `2401_calendar.sql`.
  Extend `crates/mrv-store/src/calendar/`:
  - `calendars_repo.rs`: create, rename, color, visible, delete, properties;
  - `events_repo.rs`: `candidates_in_range(calendar_ids, range)` returns
    non-recurring overlaps plus recurring candidates;
  - `sync_rows(calendar, state)` for push;
  - `alarm_state_repo.rs`.

  **Check:** `cargo nextest run -p mrv-store calendar`.
- [ ] **24.1.2 Cached columns from the VCALENDAR.** `crates/mrv-calendar/src/model/cached_columns.rs`:
  `fn cached_columns(ical: &Calendar, tz: &AppTz) -> EventColumns` derives
  summary, start/end in UTC, all-day, tzid, `is_recurring`, `recur_until`
  (24.3.3), sequence, organizer, `my_partstat` for our identities, status and
  `alarm_triggers`. Every write path uses it. **Check:** unit tests with
  floating, all-day, UTC and zoned events.
- [ ] **24.1.3 Calendar service.** `crates/mrv-calendar/src/service/calendar_service.rs`:
  `list_calendars`, `create_local_calendar`, `update_calendar`,
  `delete_calendar`, `occurrences(range, calendar_ids) -> Vec<OccurrenceView>`
  (24.3), `event(event_id)`. Emit `CoreEvent::CalendarChanged { calendar }`.
  Add `Core::calendar()`, Tauri commands in
  `src-tauri/src/features/calendar/commands.rs`, bindings and MockTransport
  fixtures. **Check:** `crates/mrv-calendar/tests/service.rs` and `just bindings`.
- [ ] **24.1.4 Recompute floating events.** When `calendar.timezone` changes, a
  `calendar.recompute_columns` job re-runs `cached_columns` for floating and
  all-day events. **Check:** test changes the app zone and checks `start_at`.
- [ ] **24.1.5 Commit.** `feat(calendar): calendars, cached event columns and range queries`.

### 24.2 CalDAV discovery and sync

**Outcome:** CalDAV calendars are found from an address, synced both ways, and
work offline.

- [ ] **24.2.1 Port the fake CalDAV server.** `crates/mrv-testkit/src/fake_caldav/`
  (axum) from `CalDAVServer.sys.mjs`:
  - well-known, principals, `calendar-home-set`;
  - PROPFIND with `getctag`, `supported-report-set`,
    `supported-calendar-component-set` and Apple `calendar-color`;
  - `calendar-multiget`, `calendar-query` (etags) and `sync-collection`;
  - GET, PUT (honoring `If-Match` / `If-None-Match`), DELETE;
  - switches `no_sync_collection` and `conflict_next_put` (412).

  Add `mrv dev serve-caldav` and the seed `caldav-basic` (2 calendars, a
  weekly series across a DST change, an all-day event, an override). **Check:**
  `cargo nextest run -p mrv-testkit fake_caldav`.
- [ ] **24.2.2 Detect calendars.** `crates/mrv-calendar/src/caldav/detect.rs`:
  - Order from `detectCalendars`: Google domains use the Google CalDAV
    endpoint with OAuth, then the location itself, then
    `mrv_net::dav::discover(DavKind::CalDav, …)` (SRV, `.well-known/caldav`,
    principal, home set).
  - Keep only collections that support `VEVENT`.
  - Read the display name, color, write privilege, `sync-collection` support,
    and server scheduling (a `schedule-outbox-URL`).

  **Check:** detection cases from `test_caldav_requests.js`.
- [ ] **24.2.3 Pull changes.** `crates/mrv-calendar/src/caldav/`:
  - `pull_webdav_sync.rs`: `sync-collection` with the stored token. An invalid
    token falls back to a full pull (`CalDavWebDavSyncHandler`).
  - `pull_ctag.rs`: compare `getctag`, list etags with `calendar-query`,
    `calendar-multiget` the changed hrefs, delete local rows missing on the
    server (`CalDavEtagsHandler`).

  Each pulled object goes through `cached_columns`. **Check:**
  `crates/mrv-calendar/tests/caldav_pull.rs` for both paths.
- [ ] **24.2.4 Push changes.** `caldav/push.rs`, in this order:
  1. `deleted` rows: DELETE with `If-Match`; a 404 counts as done.
  2. `new` rows: PUT with `If-None-Match: *`.
  3. `dirty` rows: PUT with `If-Match` (`CalDavItemRequest`).

  A 412 or 409 marks the event `conflict` and raises
  `CoreEvent::CalendarConflict`. The UI asks "Keep my version / Use the
  server's" (`promptOverwrite`). A UID already used by another href is
  resolved as in `test_caldav_uidCollision.js`. **Check:** port
  `test_caldav_uidCollision.js` and `test_caldav_offline_modify_playback.js`.
- [ ] **24.2.5 Accounts, scheduling and UI.** A CalDAV account is a `calendars`
  group with `account_id` and credentials in the keychain (`CalDavSession`:
  saved password wins over OAuth). Sync 30 s after start, every
  `refresh_minutes` (default 30), after local edits (debounced 2 s) and after
  wake (`sleep_watch.rs`, 10.3.4). Add `features/calendar/add-caldav/`: URL or
  email, username, password or OAuth, then a list of found calendars with
  checkboxes. **Check:** `add-caldav.test.tsx`; port
  `providers/test_caldavCalendar_cached.js`. **Design refs:** `dialog`.
- [ ] **24.2.6 Commit.** `feat(calendar): caldav discovery and two-way sync`.

### 24.3 Recurrence and time zones

**Outcome:** Occurrences are correct for RRULE, RDATE, EXDATE and overrides,
across DST changes and Windows time zone names.

- [ ] **24.3.1 Record decision 0057.** Write `plan/decisions/0057-recurrence-engine.md`.
  Run Thunderbird's `test_recur.js` and `test_recurrence_utils.js` vectors
  through the `rrule` crate (with `chrono-tz`) and the expansion built into the
  0055 crate, if it has one. Criteria: pass rate, DST behavior (expansion in
  the DTSTART zone), BYSETPOS and negative BYDAY, and speed for a 10-year daily
  series. **Check:** the record lists the results.
- [ ] **24.3.2 Expand occurrences.** `crates/mrv-calendar/src/recur/expand.rs`:
  `fn expand(event: &ParsedEvent, range: TimeRange) -> Vec<Occurrence>`, with
  the `CalRecurrenceInfo` rules:
  - expand RRULE and RDATE in the DTSTART zone, then convert to UTC;
  - remove EXDATEs, where a DATE EXDATE matches a DATE-TIME start on that day;
  - replace occurrences that have a `RECURRENCE-ID` override, including
    overrides moved into the range from outside it;
  - cap the work at 10,000 instances per call, with a warning.

  **Check:** port `test_recur.js` into `crates/mrv-calendar/tests/test_recur.rs`.
- [ ] **24.3.3 Compute `recur_until`.** `recur/until.rs`: the end of the last
  occurrence from COUNT or UNTIL, the latest override end, or NULL for an
  endless series. **Check:** unit tests.
- [ ] **24.3.4 Time zone service.** `crates/mrv-calendar/src/ical/tz/service.rs`:
  `AppTz` from `calendar.timezone` or the system zone (from `/etc/localtime`
  through `iana-time-zone`); `UTC` and `Floating` as in
  `CalTimezoneService.sys.mjs`. Reuse `resolve_tzid` (23.2.3). **Check:** port
  `test_timezone.js` and `test_timezone_definition.js` cases.
- [ ] **24.3.5 Occurrence query.** `CalendarService::occurrences(range, ids)`
  loads candidates (24.1.1), expands recurring ones, drops declined events
  unless `calendar.show_declined`, and sorts by start. **Check:**
  `mrv-bench` scenario `calendar_month_query`: 500 recurring and 5,000 single
  events, one month, p95 ≤ 30 ms.
- [ ] **24.3.6 Commit.** `feat(calendar): recurrence expansion and time zones`.

### 24.4 Calendar views

**Outcome:** A Calendar tab with week and month views that read occurrences for
the visible range and update live.

- [ ] **24.4.1 Register the Calendar tab type.** Create `features/calendar/` in
  the standard feature layout. Export a `TabTypeDefinition` named `calendar`
  with `maxTabs: 1` and persisted state `{ view: 'week' | 'month', anchor }`,
  register it in `app/tab-types.ts`, and add palette commands "Open calendar",
  "Go to today" and "New event". Ask the user for the week-start and
  declined-event defaults. **Check:** `calendar.test.tsx`. **Design refs:** `tab-bar`.
- [ ] **24.4.2 Data hook and toolbar.** `features/calendar/use-occurrences.ts`
  queries `calendar.occurrences(range)` with TanStack Query and invalidates on
  `CalendarChanged`. `features/calendar/toolbar/` holds Today, previous and
  next, the range title and the week/month switch. Keys: `t`, `j`/`k`, `w`,
  `m`, `c` (new event). **Check:** component tests with paused time.
  **Design refs:** `calendar-week`, `empty-state`.
- [ ] **24.4.3 Week grid.** `features/calendar/week-view/`:
  - `week-view.tsx` lays out 7 day columns, an hour gutter, an all-day lane,
    and a now line refreshed every minute.
  - `day-column-layout.logic.ts`: `layoutDay(occurrences) -> Placed[]` puts
    overlapping events into columns, then widens each event into free
    neighbor columns (`MozCalendarEventColumn.computeEventLayoutInfo`).

  It scrolls to 8:00 or to the first event. Declined and tentative events get
  their own styles. **Check:** `day-column-layout.logic.test.ts` (no overlap
  in output, stable order); `week-view.test.tsx`. **Design refs:** `calendar-week`.
- [ ] **24.4.4 Drag to create, move and resize.** In the week grid, drag on
  empty space to open the quick editor with that range (15-minute snap). Drag an
  event to move it and drag its bottom edge to resize. Recurring events ask
  "This event / All events" first (24.5.3). Read-only calendars refuse drags.
  **Check:** `week-drag.test.tsx` with pointer events. **Design refs:** `calendar-week`.
- [ ] **24.4.5 Month grid.** `features/calendar/month-view/` has 6 rows × 7
  days starting on `calendar.week_start`. Days from other months are dimmed
  (`calendar-month-view.js`). Each cell shows up to 4 chips, then "+N more",
  which opens a day popover. Clicking a day opens the week view on it.
  **Check:** `month-view.test.tsx`. **Design refs:** `calendar-week` (month
  states recorded as `missing-reference` until `calendar-month` exists).
- [ ] **24.4.6 Calendar list.** In the tab's left column, show calendars
  grouped by account, with color dots, visibility toggles (`calendar_properties`
  `visible`), "Sync now" and "Add calendar" (local or CalDAV). **Check:**
  `calendar-list.test.tsx`. **Design refs:** `sidebar`, `sidebar-item`.
- [ ] **24.4.7 Measure.** Playwright: week view with 2,000 occurrences in range
  renders in ≤ 100 ms; month view in ≤ 150 ms
  (`performance.mark('mrv:calendar-rendered')`). **Check:** `just e2e`
  `calendar-perf.spec.ts`; record in `bench/baseline.json`.
- [ ] **24.4.8 Commit.** `feat(calendar): calendar tab with week and month views`.

### 24.5 Event editor

**Outcome:** Users create and edit events, including recurrence, reminders and
attendees, without losing unknown iCalendar data.

- [ ] **24.5.1 Draft to VCALENDAR.** `crates/mrv-calendar/src/edit/apply_draft.rs`:
  `fn apply_draft(existing: Option<&Calendar>, draft: &EventDraft, scope: EditScope) -> Calendar`
  edits the parsed tree in place, keeping unknown properties and parameters.
  New events get a UUID `UID`, `DTSTAMP` and `CREATED`. `SEQUENCE` is bumped
  when a major property changes (`prepareSequence`). **Check:** snapshot tests;
  an `X-` property survives an edit.
- [ ] **24.5.2 Editor UI.** `features/calendar/event-editor/`:
  - a quick popover (title, time, calendar) and a full editor;
  - title, start and end, all-day, time zone (a searchable IANA list), location,
    description, and a calendar picker (writable calendars only);
  - `recurrence-picker/`: none, daily, weekly on chosen days, monthly, yearly,
    custom interval, ends never, on a date, or after N
    (`calendar-event-dialog-recurrence.js`);
  - `reminder-picker/`: none, at start, 5, 10, 15, 30 minutes, 1 hour, 1 day,
    custom (`calendar-event-dialog-reminder.js`).

  Saving calls `calendar.saveEvent`. **Check:** `event-editor.test.tsx`.
  **Design refs:** `calendar-event-editor`.
- [ ] **24.5.3 Recurring edits and deletes.** Editing or dragging one occurrence
  asks "This event / All events" (`calendar-occurrence-prompt.js`). "This
  event" writes an override with `RECURRENCE-ID`; "All events" changes the
  master. Deleting one occurrence adds an `EXDATE`; deleting all removes the
  event. Local deletes in CalDAV calendars set `sync_state = 'deleted'`.
  **Check:** `crates/mrv-calendar/tests/edit_scope.rs`.
  **Design refs:** `dialog`, `calendar-event-editor`.
- [ ] **24.5.4 Attendees and invitations.** `event-editor/attendees/` uses the
  22.4 autocomplete. On save, `crates/mrv-calendar/src/itip/organizer_send.rs`
  (`checkAndSend`):
  - Become organizer with the calendar's identity.
  - Send REQUEST to new and kept attendees with `RSVP=TRUE` and CANCEL to
    removed ones, through `build_itip_email` (23.4.2) and `ComposeService::enqueue_raw` (14.4.2a). Deleting an event
    sends CANCEL to everyone.
  - When the calendar has `server_scheduling`, mark attendees
    `SCHEDULE-AGENT=SERVER` and send no email (`isSchedulingCalendar`,
    `adaptScheduleAgent`).

  Incoming REPLYs update PARTSTAT (23.5.4). **Check:**
  `crates/mrv-calendar/tests/organizer_send.rs` against the fake SMTP server.
  **Design refs:** `calendar-event-editor`.
- [ ] **24.5.5 Commit.** `feat(calendar): event editor with recurrence, reminders and invitations`.

### 24.6 Reminders

**Outcome:** DISPLAY alarms fire as desktop notifications at the right time,
with snooze and dismiss, and missed ones follow the setting.

- [ ] **24.6.1 Alarm times.** `crates/mrv-calendar/src/alarms/times.rs`:
  `fn alarm_times(occ: &Occurrence, triggers: &[Trigger], tz: &AppTz) -> Vec<AlarmTime>`.
  Only DISPLAY alarms count. Triggers can be relative to START or END, or
  absolute. All-day events use local midnight. A snooze applies only when it is
  later than the alarm (`addAlarmsForItem`). **Check:** port `test_alarm.js`
  and `test_alarmutils.js`.
- [ ] **24.6.2 Scheduler.** `crates/mrv-calendar/src/alarms/scheduler.rs`
  (`CalAlarmService.startup`):
  - On start, scan one month back and up to now + 6 h; then rescan every 6 h,
    after `CalendarChanged`, and after wake (`sleep_watch.rs`, 10.3.4), as
    Thunderbird does on `wake_notification`.
  - Arm tokio timers only inside the 6-hour window.
  - Past, unacknowledged alarms fire only when `calendar.show_missed_alarms`
    is on (Thunderbird default off).

  Firing emits `CoreEvent::ReminderDue { event_id, occurrence_start, alarm_index }`.
  **Check:** port `test_alarmservice.js` with `tokio::time::pause`.
- [ ] **24.6.3 Desktop notification.** Extend
  `src-tauri/src/features/notifications/show.rs` (10.4.5) to show `ReminderDue`
  with the title, time range and location, and the actions **Snooze 5 min** and
  **Dismiss**, using the 10.4.1 notification API. Clicking it opens the event
  in the Calendar tab. The actions call `calendar.snoozeReminder` (writes
  `snoozed_until`) and `calendar.dismissReminder` (writes `acknowledged_at`),
  as `snoozeAlarm` and `dismissAlarm` do. **Check:**
  `crates/mrv-calendar/tests/reminder_actions.rs`, plus manual check 7.
  **Design refs:** `notifications-desktop`.
- [ ] **24.6.4 In-app reminders and defaults.** When the window is focused,
  also show a toast with the same actions. A "Reminders" popover in the
  Calendar toolbar lists fired, undismissed reminders with "Snooze all" and
  "Dismiss all". New events get `calendar.default_reminder_minutes` when set
  (`calendar.alarms.onforevents`, `eventalarmlen`). **Check:**
  `reminders-popover.test.tsx`. **Design refs:** `toast`.
- [ ] **24.6.5 Commit.** `feat(calendar): reminders with desktop notifications`.

## Learning site pages

Site: `learn/phase-24/`. Walkthrough topics:

1. `04-walkthrough/01-calendar-storage.md`: VCALENDAR as the source, `cached_columns`, and range queries without stored occurrences.
2. `04-walkthrough/02-caldav-discovery.md`: `detect.rs` on top of `mrv_net::dav`, compared with `detectCalendars`.
3. `04-walkthrough/03-caldav-sync.md`: `sync-collection` vs `getctag`, push order, etags and conflicts.
4. `04-walkthrough/04-recurrence.md`: decision 0057, `expand`, EXDATE and override rules from `CalRecurrenceInfo`.
5. `04-walkthrough/05-time-zones.md`: `AppTz`, floating times, DST and Windows names.
6. `04-walkthrough/06-week-view-layout.md`: `layoutDay` and the overlap columns.
7. `04-walkthrough/07-month-view.md`: the grid and "+N more".
8. `04-walkthrough/08-editing-events.md`: `apply_draft`, edit scopes and `prepareSequence`.
9. `04-walkthrough/09-inviting-people.md`: `organizer_send`, server scheduling vs iMIP.
10. `04-walkthrough/10-reminders.md`: `alarm_times`, the 6-hour scheduler and notifications.

## How to test

**Automated**

| Test | Location | Covers |
|---|---|---|
| Cached columns | `crates/mrv-calendar/src/model/cached_columns.rs` | Floating, all-day, zoned, recur_until, alarms |
| Range query | `crates/mrv-calendar/tests/service.rs` | Candidates plus expansion, declined filter |
| CalDAV | `crates/mrv-calendar/tests/caldav_pull.rs`, `caldav_push.rs`, `test_caldav_*.rs` | Both pull paths, push order, 412 conflict, UID collision, offline playback |
| Recurrence | `crates/mrv-calendar/tests/test_recur.rs` | Ported `test_recur.js`, `test_recurrence_utils.js` |
| Time zones | `crates/mrv-calendar/tests/test_timezone.rs` | Ported `test_timezone*.js`, DST |
| Editing | `crates/mrv-calendar/tests/edit_scope.rs`, `apply_draft` snapshots | Overrides, EXDATE, unknown props kept, SEQUENCE |
| Invitations | `crates/mrv-calendar/tests/organizer_send.rs` | REQUEST, CANCEL, server scheduling |
| Alarms | `crates/mrv-calendar/tests/test_alarm*.rs` | Trigger math, scheduler window, snooze, missed |
| Layout | `apps/desktop/src/features/calendar/week-view/day-column-layout.logic.test.ts` | Overlap columns |
| UI | `apps/desktop/src/features/calendar/**/*.test.tsx` | Toolbar, grids, drag, editor, pickers |
| E2E | `apps/desktop/e2e/calendar.spec.ts`, `calendar-perf.spec.ts` | Create, edit, switch views; render budgets |

Command: `just test` (plus `cargo nextest run -p mrv-calendar` and `just e2e`)

**Manual checks**

1. Run "Open calendar" → this week, with the Phase 23 events; press `m` → month view.
2. `mrv dev serve-caldav --seed caldav-basic`, add it → two calendars with their colors; the weekly series shows every Tuesday at the same local time before and after the DST change.
3. Drag 12:00–13:00 on Friday → the quick editor opens; type "Lunch", save → the block appears and the fake server log shows a PUT.
4. Move "Lunch" by dragging → one PUT with `If-Match`.
5. Edit one occurrence of the weekly series and choose "This event" → only that Tuesday changes.
6. Turn the network off, create an event, turn it on → it reaches the server.
7. Set a 1-minute reminder on an event starting in 2 minutes → a desktop notification after about 1 minute; **Snooze 5 min** brings it back 5 minutes later.
8. Add `alice@example.com` and save → the fake SMTP log shows a REQUEST invitation to Alice.

## Done criteria

- [ ] The visible result works as described, checked by hand.
- [ ] Every step above is ticked.
- [ ] `just ci` passes (lint, sizes, tests, bindings fresh).
- [ ] Every Thunderbird test listed above has a ported Rust test that names its source.
- [ ] Occurrence query p95 ≤ 30 ms for one month (500 recurring, 5,000 single events); week view ≤ 100 ms and month view ≤ 150 ms with 2,000 occurrences; first CalDAV pull of 2,000 events from the fake server ≤ 10 s.
- [ ] A reminder fires within 1 s of its time in the paused-clock test, and within 5 s in the manual check.
- [ ] Decision 0057 is recorded.
- [ ] The learning site `learn/phase-24/` builds with `just learn-phase 24`, all 10 walkthrough pages exist, and all includes resolve.
- [ ] The hub lists this phase.

## Post-phase checklist

- [ ] Remove dead code, debug logging and stray `TODO`s (each remaining TODO names a future step).
- [ ] Record any decisions in `plan/decisions/` and any plan changes in `plan/PLAN-CHANGES.md` (`2401_calendar.sql` extends the Phase 23 tables; tasks/VTODO, free/busy and the schedule inbox stay out of scope).
- [ ] Update `design/references/catalog.md`: accepted differences, and a `missing-reference` entry for the month view until a `calendar-month` surface exists.
- [ ] Design provenance audit: every UI `.tsx` added in this phase starts with a `// design-ref:` line naming real surfaces and library entries, `check_work.py` passes, and no screen was invented where the library had a reference.
- [ ] Take demo screenshots into `learn/phase-24/src/images/` and fill `00-overview.md`.
- [ ] Build the learning site (`just learn`), add the phase row to `learn/hub/src/phases.md`, and merge the glossary.
- [ ] Mark the phase done in `plan/README.md`.
- [ ] Commit: `docs(plan): complete phase 24`.
- [ ] Demo the visible result to the user. List what was built, anything skipped and why, and any open questions.
