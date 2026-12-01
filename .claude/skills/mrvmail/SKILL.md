---
name: mrvmail
description: Project playbook for mrvmail, the Rust + Tauri/React desktop email client built phase by phase from plan/, with ../thunderbird-desktop as the behavior reference and design/references (Notion Mail) as the look. Use it for any work in this repo. Actions are orient, status, start a phase, continue or follow up on a phase, verify work against the plan, finish a phase, review or improve the plan, build or check a learning site, compare with Thunderbird, design-reference work, and open questions. Invoke as /mrvmail <action> [args]; with no action it orients.
argument-hint: "[orient | status [N] | start N | continue [N] | verify [N] | finish N | review-plan [N|all] | learn N | tb <topic|N> | design [surface] | questions [N]]"
---

# mrvmail project skill

Arguments: `$ARGUMENTS`

**Routing:** the first word is the action and the rest are its arguments. With
no arguments, run **orient**. If the first word isn't an action below, treat the
whole text as a task, run **orient**, then do the task under the rules here.
Before any action, read this whole file. Then read the action's playbook in
`.claude/skills/mrvmail/actions/`.

## 1. The project in one minute

- **mrvmail** is a desktop email client for Linux that aims to match everything
  Thunderbird does, with a modern UI.
  - **Rust core:** `crates/mrv-*`, called "mrv-core". Headless, local-first,
    one SQLite database.
  - **App:** Tauri 2 + React + TypeScript in `apps/desktop/`.
  - **UI:** built from heavily customized **shadcn/ui** (required), matched
    pixel for pixel to Notion Mail references.
- **The plan is the source of truth.** It has 39 phases, each ending with a
  feature you can run and see, plus a static learning site.
- **Thunderbird** (`../thunderbird-desktop`, written `TB/`) is the reference for
  behavior. We study and port its behavior; we never embed or link its code.

## 2. Where everything is

| What | Where |
|---|---|
| Plan entry point and phase status table | `plan/README.md` |
| All phases and sub-phases | `plan/ROADMAP.md` |
| One file per phase | `plan/phases/phase-NN-<slug>.md` |
| Rules every agent follows (**read before working**) | `plan/foundations/01-rules-for-agents.md` |
| Architecture, crates, events, IPC | `plan/foundations/02-architecture.md` |
| Folder layout, **standard feature layout**, promotion rule | `plan/foundations/03-repo-layout.md` |
| Tooling, `just` recipes, CI | `plan/foundations/04-tooling-and-ci.md` |
| Testing, fake servers | `plan/foundations/05-testing-strategy.md` |
| Database schema and every migration | `plan/foundations/06-data-model.md` |
| Design language process | `plan/foundations/07-design-language.md` |
| Learning-site layout and page template | `plan/foundations/08-learning-sites.md` |
| AI hooks and privacy rules | `plan/foundations/09-ai-readiness.md` |
| Thunderbird module map (copy/simplify/skip) and RFC list | `plan/foundations/10-thunderbird-map.md` |
| Phase template (required sections) | `plan/foundations/11-phase-template.md` |
| Design surface IDs | `plan/foundations/12-design-surfaces.md` |
| Performance budgets B1–B17 | `plan/foundations/13-performance-budgets.md` |
| Decisions only the user can make | `plan/OPEN-QUESTIONS.md` |
| Decision records and log | `plan/decisions/` |
| Plan change log | `plan/PLAN-CHANGES.md` |
| Notion Mail references | `design/references/` (`screenshots/`, `figma-links.md`, `catalog.md`) |
| Learning sites | `learn/hub/`, `learn/phase-NN/`; built into `learn/site/` |
| Thunderbird source (read-only) | `../thunderbird-desktop` (override with `MRV_TB_DIR`) |

## 3. Rules you must never break

These are short versions. The full text is in `01-rules-for-agents.md`.

1. **Follow the phase file.** Work steps in order. Tick `- [ ]` to `- [x]` only
   when the step's **Check:** passes. Commit after each step (Conventional
   Commits).
2. **Read the cited Thunderbird files before coding.** Copy behavior, not
   structure: no XPCOM, no XUL, no deep inheritance. If you port code closely,
   that file keeps the MPL-2.0 header.
3. **Size limits** (enforced by tooling):
   - files ≤ 200 lines (tests 300);
   - functions ≤ 40 lines;
   - React component bodies ≤ 100 lines;
   - at most 4 parameters, nesting depth ≤ 3.

   No `any`, no `unwrap()`/`expect()` outside tests, no bare `TODO`; write
   `TODO(phase-N.k.m)`.
4. **Folders by feature, never by type.**
   - Use the standard feature layout.
   - No app-wide `components/`, `hooks/`, `lib/` or `utils/`.
   - Promote code to the nearest shared parent only when a second feature needs it.
   - Features import each other only through `index.ts`.
5. **UI:**
   - Open the cited design refs first.
   - Use only design-system tokens and customized shadcn primitives. No raw colors or sizes.
   - Compare with the reference overlay.
6. **Tests ship with every behavior step.** Protocol code is tested against the
   `mrv-testkit` fake servers. Never weaken a test to pass CI.
7. **Every phase ends visible and builds its learning site**, with real code
   pulled in through mdBook anchors.
8. **Changing the plan is allowed.**
   - Add steps, sub-phases or phases with letter suffixes (rules §9).
   - Log each change in `plan/PLAN-CHANGES.md`.
   - Never delete a done step.
9. **Stop and ask the user** for:
   - anything in `OPEN-QUESTIONS.md` or a pre-phase "User decision" or "User action";
   - spending money, accounts, secrets or publishing.

   Agents never type passwords, API keys or tokens.
10. **Commits, code and docs read as written by the project owner.** No AI
    co-author trailers, no "generated with" footers, no assistant names. Never
    change the git user.

## 4. How the plan is written

- **Phase file sections** (always in this order):
  1. Goal and visible result
  2. Pre-phase checklist
  3. Thunderbird reference files
  4. Notion Mail design reference
  5. Data model changes
  6. Sub-phases and steps
  7. Learning site pages
  8. How to test
  9. Done criteria
  10. Post-phase checklist
- **Step format:** `- [ ] **N.k.m Title.** …details… **Check:** <command>`. UI
  steps add `**Design refs:** \`surface-id\``.
- **Migrations:** `crates/mrv-store/migrations/PPNN_<name>.sql`, where PP is the
  phase and NN the sequence. Never edit a committed migration.
- **Decisions:** `plan/decisions/NNNN-<slug>.md`, from the template in
  `decisions/README.md`. The log there lists every planned number and whether
  the user must decide.

## 5. Using the Thunderbird repository

- `TB/x` in the plan means `../thunderbird-desktop/x`.
- Start from the phase's "Thunderbird reference files" table and the map
  (`10-thunderbird-map.md`).
- Then read the real code. Find:
  - the functions named,
  - edge cases and server quirks (search for "workaround", "broken", "gmail",
    "zimbra", "exchange"),
  - error handling,
  - pref defaults (`TB/mailnews/mailnews.js`, `TB/mail/app/profile/all-thunderbird.js`).
- Thunderbird's tests are an executable spec:
  - `TB/mailnews/*/test/unit/`, `TB/mailnews/db/panorama/test/xpcshell/`;
  - fake servers in `TB/mailnews/test/fakeserver/`.

  Port scenarios into Rust tests named after the original file.
- Known gaps where you follow the RFC instead: QRESYNC (RFC 7162), OAUTHBEARER
  (RFC 7628), undo send and scheduled send (new features).
- Record what you studied in the phase site's `03-thunderbird.md`: what was
  copied, what was simplified, and what was skipped, with reasons.
- Helper: `python3 .claude/skills/mrvmail/scripts/tb.py refs|map|find|tests …`.

## 6. Using the design folder

- `design/references/screenshots/` holds the user's Notion Mail captures,
  renamed in Phase 2 to `<surface>__<state>__<theme>__<nn>.png`.
- `figma-links.md` holds the Figma links.
- `catalog.md` maps each surface ID to its files, measurements, tokens, accepted
  differences and missing states.
- Tokens and components live in `apps/desktop/src/shared/design-system/`. The
  Design Preview tab has an overlay tool with side-by-side, onion-skin and
  difference modes.
- **If a surface has no reference:**
  1. Use the nearest surface.
  2. Add a `missing-reference` entry to the catalogue.
  3. Tell the user.

## 7. Actions

| Action | Use it to | Playbook |
|---|---|---|
| `orient` (default) | Load context: where we are, what's next, what's blocked | `actions/orient.md` |
| `status [N]` | Progress table, or the details of one phase | `actions/status.md` |
| `start N` | Begin a phase: preflight, study, set up, first step | `actions/start.md` |
| `continue [N]` | Follow up: resume the current phase at the next unticked step | `actions/continue.md` |
| `verify [N]` | Check finished work against the plan, the rules and the tests | `actions/verify.md` |
| `finish N` | Run the done criteria and post-phase checklist, then mark done | `actions/finish.md` |
| `review-plan [N\|all]` | Check and improve the plan itself | `actions/review-plan.md` |
| `learn N` | Check, build or write a phase learning site | `actions/learn.md` |
| `tb <topic\|N>` | Compare a feature or phase with Thunderbird | `actions/thunderbird.md` |
| `design [surface]` | Work with references, the catalogue, tokens and pixel matching | `actions/design.md` |
| `questions [N]` | Show open user decisions and record answers | `actions/questions.md` |

## 8. Helper scripts

Run these from the repo root. Each prints problems and exits 1 if any are found.

| Script | What it does |
|---|---|
| `python3 .claude/skills/mrvmail/scripts/status.py [N]` | Phase table (steps ticked, current phase, git state), or for phase N: open pre-phase items, open questions, steps left, done criteria left |
| `python3 .claude/skills/mrvmail/scripts/check_plan.py [N…]` | Plan structure: headings, design surfaces, TB paths, header links, migration names, decision numbers, a Check on every step |
| `python3 .claude/skills/mrvmail/scripts/check_work.py [N]` | Code rules: size limits, forbidden folders, deep feature imports, raw design values, `any`, `unwrap`, bare TODOs. With N, also checks that every ticked step's files exist |
| `python3 .claude/skills/mrvmail/scripts/check_learn.py N` | Learning site: pages, SUMMARY links, include anchors, hub entry, mdbook build |
| `python3 .claude/skills/mrvmail/scripts/tb.py …` | Thunderbird lookups (see §5) |

These scripts are a fast safety net, not the gates. Once Phase 1 has built
them, also run `just ci`, `just check-plan`, `just sizes` and `just learn-phase N`.

## 9. How to report at the end of every action

End with a short report in this order:

1. **Done.** Steps ticked, files changed, commits made.
2. **Checks.** Each command run and its real result. Paste the failure output if
   anything failed. Never claim a pass you didn't see.
3. **Plan changes.** Anything added or changed, and the PLAN-CHANGES line.
4. **Needs the user.** Questions or actions, quoting `OPEN-QUESTIONS.md` items.
5. **Next.** The next step ID and the command to run, for example
   `/mrvmail continue 4`.
