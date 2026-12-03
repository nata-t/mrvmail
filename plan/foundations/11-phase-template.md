# Phase template

Every file in `plan/phases/` uses exactly these sections, in this order, with
these headings. `just check-plan` fails if one is missing. Copy the block
below when creating a new phase.

````md
# Phase N: <Name>

> Part <letter>: <part name> · Previous: [Phase N-1](phase-...) · Next: [Phase N+1](phase-...)

## Goal and visible result

**Goal:** <one or two sentences: the capability this phase adds>.

**Visible result:** <what the user runs and sees at the end. Concrete: "Run `just dev`,
click X, see Y.">

## Pre-phase checklist

- [ ] Phase N-1 is marked done in `plan/README.md`.
- [ ] <decisions that must be made first, e.g. "Decision 00xx (IMAP crate) recorded">
- [ ] <things that must exist, e.g. "Fake IMAP server supports CONDSTORE">
- [ ] <user actions, e.g. "User has created a Google Cloud OAuth client and put the ID in .env.local">
- [ ] Read every file in "Thunderbird reference files" below.
- [ ] Run `python3 .claude/skills/mrvmail/scripts/design.py refs N` and open every Figma frame and screenshot it lists for this phase's surfaces (catalogue, usage map, Figma tools).

## Thunderbird reference files

| Path | What to study | Copy / Simplify / Skip |
|---|---|---|
| `TB/...` | <functions, behavior, quirks> | <verdict + one-line reason> |

**Thunderbird tests to port:** <list of TB test files, or "None">

## Notion Mail design reference

| Surface | Used in steps | Notes |
|---|---|---|
| `<surface-id>` | N.3.2, N.3.4 | <states needed: default, hover, empty, dark…> |

**Library entries:** run `design.py refs N`. Every UI step builds from those
entries: icons (U1), illustrations (U2, U3), Notion page layouts (U4–U6) and
website patterns (U7–U16). It records them in each file's `// design-ref:` line
and in the catalogue.

(or "No UI in this phase. The visible result is a <CLI command/report>.")

## Data model changes

<Exact DDL for new migrations, with file names like `crates/mrv-store/migrations/0901_folder_sync_state.sql` (`PPNN`: phase number + sequence),
or "None.">

## Sub-phases and steps

### N.1 <Sub-phase name>

**Outcome:** <what exists when this sub-phase is done>

- [ ] **N.1.1 <Imperative step title>.** <What to do, with exact paths, names and commands.
  Small enough for one sitting.> **Check:** <the command or test that proves it>.
- [ ] **N.1.2 …**

(UI steps also have: **Design refs:** `<surface-id>`, … . The agent opens those
surfaces' usage-map rows and library entries before writing code.)

### N.2 …

## Learning site pages

Site: `learn/phase-NN/`. Walkthrough topics (one page each):

1. `04-walkthrough/01-<topic>.md`: <what it explains, which code it pulls in>
2. …

## How to test

**Automated**

| Test | Location | Covers |
|---|---|---|
| <name> | `crates/.../tests/x.rs` | <behavior> |

Command: `just test` (plus `<extra commands>`)

**Manual checks**

1. <Action> → <what you should see>.
2. …

## Done criteria

- [ ] The visible result works as described, checked by hand.
- [ ] Every step above is ticked.
- [ ] `just ci` passes (lint, sizes, tests, bindings fresh).
- [ ] <phase-specific criteria, e.g. "Sync of 50k-message folder < 30 s on fake server">
- [ ] The learning site `learn/phase-NN/` builds with `just learn-phase NN`, every walkthrough page above exists, and all includes resolve.
- [ ] The hub lists this phase.

## Post-phase checklist

- [ ] Remove dead code, debug logging and stray `TODO`s (each remaining TODO names a future step).
- [ ] Record any decisions in `plan/decisions/` and any plan changes in `plan/PLAN-CHANGES.md`.
- [ ] Update `design/references/catalog.md` (accepted differences, missing references) and extend `usage-map.md` with any new reference uses.
- [ ] Design provenance audit: every UI `.tsx` added in this phase has a `// design-ref:` line naming real surfaces and library entries (`check_work.py` passes), and no screen was invented where the library had a reference.
- [ ] Take demo screenshots into `learn/phase-NN/src/images/` and fill `00-overview.md`.
- [ ] Build the learning site (`just learn`), add the phase row to `learn/hub/src/phases.md`, and merge the glossary.
- [ ] Mark the phase done in `plan/README.md`.
- [ ] Commit: `docs(plan): complete phase N`.
- [ ] Demo the visible result to the user. List what was built, anything skipped and why, and any open questions.
````

## Writing good steps

**Good:**

> - [ ] **9.3.2 Parse `VANISHED (EARLIER)`.** Create
>   `crates/mrv-imap/src/qresync/vanished.rs` with
>   `fn parse_vanished(resp: &Response) -> Option<UidSet>`, which reads both the
>   `VANISHED` and `VANISHED (EARLIER)` forms (RFC 7162 §3.2.10). Add tests for a
>   single UID, ranges and `*`. **Check:** `cargo nextest run -p mrv-imap vanished`.

**Bad:**

> - [ ] Implement QRESYNC.

A step names the file, the function or type, and the behavior with its source
(TB file or RFC section). It ends with a check.
