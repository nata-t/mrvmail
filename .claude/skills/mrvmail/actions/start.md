# start N: begin a phase

## 1. Preflight

Stop if anything here fails.

1. Run `python3 .claude/skills/mrvmail/scripts/status.py N`.
2. **Previous phase.**
   - Phase N-1 must be ✅ in `plan/README.md`.
   - If it isn't, stop and offer `/mrvmail finish N-1` or `/mrvmail continue N-1`.
3. **Plan sanity.**
   - Run `python3 .claude/skills/mrvmail/scripts/check_plan.py N`.
   - Fix plan problems before coding, and log them in `PLAN-CHANGES.md`.
4. **Pre-phase checklist.**
   - Go through every item.
   - For each **User decision** or **User action**, and each open item for this
     phase in `plan/OPEN-QUESTIONS.md`, check whether a decision record or an
     answer already exists.
   - If not, ask the user. Ask all the questions at once, each with the
     proposed default.
   - Don't start steps that depend on an unanswered item. Steps that don't
     depend on one may go ahead.
5. **Clean tree.** `git status` must be clean, and `just ci` must pass if it
   exists. Otherwise, report and fix first.

## 2. Study

Do this before writing code.

1. Read the whole phase file.
2. Read the foundations it links to, plus any foundation relevant to its
   domain:
   - architecture for new crates,
   - data model for migrations,
   - design language for UI.
3. Run `python3 .claude/skills/mrvmail/scripts/tb.py refs N`.
   - Open and read every cited Thunderbird file: the functions named, quirks
     and error paths.
   - Read the Thunderbird tests listed under "Thunderbird tests to port".
   - Keep short notes for the learning site's `03-thunderbird.md`.
4. **Design-first study.** This applies to every phase with any UI.
   - Run `python3 .claude/skills/mrvmail/scripts/design.py build`, then
     `design.py refs N`.
   - For each surface it lists, open the usage-map rows, the Figma frames
     (`design.py figma <label>`, then `get_screenshot` / `get_design_context`)
     and the screenshots.
   - Write a short **design plan** in the task list. For each UI step, name:
     - which references supply the layout,
     - which components,
     - which icons (U1),
     - which illustrations (U2, U3).
   - Note missing references for the user.
5. Read the decision records the phase references, if they already exist.

## 3. Set up

1. Create the learning-site skeleton `learn/phase-NN/`:
   - `book.toml`, plus the fixed pages from `plan/foundations/08-learning-sites.md`;
   - the walkthrough pages listed in the phase file, as stubs with titles;
   - `python3 .claude/skills/mrvmail/scripts/check_learn.py N` lists them.

   Fill the pages as each topic's code lands. Don't wait for the end of the
   phase.
2. Create a task list from the phase's steps: one task per step, in order.

## 4. Work

Hand off to `actions/continue.md`, starting at the first step.

## Output

The preflight results, the questions asked (if any), the study notes summary
(3–6 bullets: what Thunderbird does, and what we'll copy, simplify or skip),
and the first step taken.
