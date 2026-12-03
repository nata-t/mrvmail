# review-plan [N|all]: check and improve the plan

Use it before starting a phase, after a phase teaches us something, or when the
user asks. The default is the current phase plus the next one.

## 1. Mechanical checks

- Run `python3 .claude/skills/mrvmail/scripts/check_plan.py [N…]`. It checks:
  - headings, design surfaces and TB paths;
  - header links, migration names and decision numbers;
  - that every step has a Check.
- Fix everything it reports.

## 2. Quality review

Do this for each phase reviewed.

- **Visible result.** Is it concrete and demoable, without "foundation only"?
  Do the manual checks actually show it?
- **Steps.** Is each one finishable in one sitting? Does each name exact paths,
  types and functions, the behavior and its source? Is any step vague ("implement
  X", "handle errors")? Split or sharpen it.
- **Order.** Does any step use something a later step creates? Does it rely on a
  name from an earlier phase? Grep the earlier phase file and confirm the name
  matches exactly (types, commands, events, settings keys, file paths).
- **Thunderbird.** Open the cited files.
  - Are the right functions cited?
  - Is an important quirk or test missing? Use `tb.py find` and `tb.py tests` on
    the phase's key terms.
  - Add what's missing.
- **Data.** Does the DDL match `06-data-model.md`'s migration index? Is the
  index updated for new tables?
- **Design.**
  - Does every UI step have Design refs, and are the surfaces real?
  - Does `design.py refs N` find usage-map rows for every surface? Add rows for
    surfaces with none.
  - Do steps that build empty, error, onboarding, settings, AI or import
    screens name the library entries to use (illustrations, website pages)?
    Sharpen steps that would let an agent invent a look.
  - Are new library entries (from `design.py build`) mapped?
- **Tests.** Does each behavior have an automated test, and are ported
  Thunderbird tests named?
- **Learning site.** Does it have one page per topic? Do the pages cover the
  phase's main ideas?
- **Size realism.** Would any planned file obviously exceed 200 lines? Split it
  in the plan.
- **Foundations drift.** Does the phase contradict `02-architecture.md`
  (crate layers, events), the rules, or a decision record?

## 3. Apply

- Make the edits, following rules §9:
  - letter suffixes for new steps or sub-phases;
  - never delete done steps;
  - update `ROADMAP.md` for new sub-phases and `README.md` for new phases.
- Add one line per change to `plan/PLAN-CHANGES.md`.
- New user decisions go into `plan/OPEN-QUESTIONS.md` and the phase's
  pre-phase checklist.
- New decisions go into the log in `plan/decisions/README.md`.
- Re-run `check_plan.py`.

## Output

A list of changes (file, what, why), any remaining concerns that need the user,
and the final `check_plan.py` result.
