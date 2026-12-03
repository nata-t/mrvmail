# continue [N]: follow up on a phase

Resume work where it stopped. If N is missing, use the current phase from
`status.py`.

## Resume

1. Run `python3 .claude/skills/mrvmail/scripts/status.py N` and read
   `git log --oneline -10` and `git status`.
2. Find the first unticked step.
3. If there are uncommitted changes, work out which step they belong to:
   - Finish that step, check it and commit it,
   - or, if it is broken beyond repair, tell the user before discarding anything.
4. Re-read the current sub-phase's **Outcome** and the next step in full.

## The step loop

Repeat for each step.

1. **Read the step**: paths, names, behavior, source, **Check:**.
2. **If the step cites Thunderbird code or an RFC, read that part now**
   (`tb.py map` / `tb.py find` help).
3. **If the step touches UI** (it has Design refs, or creates or edits a `.tsx`):
   - run `design.py refs N`;
   - open the usage-map rows, Figma frames and screenshots for its surfaces;
   - pick the 1–3 references you'll build from, following
     `actions/design.md` ("With a surface ID").

   Start every UI file with `// design-ref: <surfaces> | <usage rows / library ids>`.
   Use Notion Icons and library illustrations, never placeholders. If the edit
   hook reports design problems, fix the file before moving on.
4. **If the step is too big for one sitting**, split it into `N.k.ma`,
   `N.k.mb` in the phase file first, and log the split in `PLAN-CHANGES.md`.
5. **Implement**, following SKILL.md §3:
   - small files and functions,
   - feature folders,
   - typed errors,
   - tests in the same change.
6. **Run the step's Check**, plus the fast gates:
   - `python3 .claude/skills/mrvmail/scripts/check_work.py`;
   - `just lint`, `just sizes` and `just test` once Phase 1 has made them.
7. **When the checks pass**:
   - tick the step (`- [ ]` → `- [x]`) in the phase file;
   - add learning-site anchors (`// ANCHOR: name` … `// ANCHOR_END: name`)
     around code the walkthrough will show, and update the matching
     walkthrough page;
   - commit with the message the step gives, or a Conventional Commit.
8. **If the plan is wrong** (wrong name, missing step, impossible order): fix the
   plan per rules §9, then continue.
9. **If a step needs a user decision or action**: stop, ask, and work on steps
   that don't depend on it.

At the end of each sub-phase, do its commit step and re-run `check_work.py N`.

## Output

Use the SKILL.md §9 report. List each step finished, with its Check result.
