# orient: load the project context

Use it at the start of every session, or whenever you're unsure where things
stand. It is read-only and changes nothing.

## Steps

1. Read `plan/foundations/01-rules-for-agents.md` in full. The digest in
   SKILL.md §3 doesn't replace it.
2. Run `python3 .claude/skills/mrvmail/scripts/status.py`. Note the current
   phase: the first one not marked ✅ in `plan/README.md`.
3. Run `python3 .claude/skills/mrvmail/scripts/status.py <current>` for its
   open pre-phase items, open questions and next steps.
4. Skim the current phase file: goal, visible result, sub-phase titles. Read
   the step you'd do next in full.
5. Check the environment:
   - Does `../thunderbird-desktop` exist? Run `ls ../thunderbird-desktop/mailnews`.
   - Is `git status` clean, or is there unfinished work?
   - Which tools exist: `just`, `mdbook`, `cargo`, `pnpm`?
6. Check design readiness:
   - Run `python3 .claude/skills/mrvmail/scripts/design.py build` and
     `design.py coverage`.
   - Note any new links or screenshots that aren't in `usage-map.md` yet, and
     whether `catalog.md` exists (it is created in Phase 2).
   - If the current phase has UI, run `design.py refs <current>` and include a
     one-line summary of the references to use.
7. Read the last 5 lines of `plan/PLAN-CHANGES.md` and any decision records
   added since the last done phase.

## Output

A briefing of 10–15 lines:

- **Current phase and progress.** "Phase 4: 12/58 steps done; next is 4.2.3
  Write blobs atomically."
- **Blockers.** Unanswered user questions or user actions that gate the next
  step, quoted exactly.
- **Uncommitted work and failing checks**, if any.
- **The recommended next command**, for example `/mrvmail continue 4` or
  `/mrvmail questions 6`.

If the user gave a task with the command, say how it fits the plan (which phase
and step it belongs to, or that it is out of plan), then do it under the rules.
