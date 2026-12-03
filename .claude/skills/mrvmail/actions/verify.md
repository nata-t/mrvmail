# verify [N]: check work against the plan

Be an honest reviewer. Find what's wrong or missing. Don't confirm what you
hope is true. Default to the current phase.

## 1. Automated

Run all of these and record the exact results.

- `python3 .claude/skills/mrvmail/scripts/check_work.py N` (rules, and whether
  ticked steps' files exist)
- `python3 .claude/skills/mrvmail/scripts/check_plan.py N`
- If they exist:
  - `just lint`, `just sizes`, `just test`, `just e2e`, `just bindings`, then
    `git diff --exit-code`;
  - `just check-plan`;
  - `just learn-phase N`.

## 2. Ticked steps

For each ticked step, or a sample of at least 8 spread across the sub-phases
if there are many:

- **Do the named files, types, functions and commands exist with those names?**
  Use grep.
- **Does the behavior match the step?** Read the code. For example: does
  `parse_vanished` really handle `VANISHED (EARLIER)`?
- **Do tests exist** for the behavior, and do they test the stated case?
- **Does the Check pass now?** Run it.
- **If the step cites Thunderbird code**, does our code handle the same edge
  cases and quirks? Compare them side by side with `tb.py find`.

## 3. Rules

Check these in the code changed by this phase (`git diff --stat <phase start>..HEAD`):

- **Feature layout.** No type-based folders and no premature `shared/`. Features
  import each other only through `index.ts`. Promoted code is in the nearest
  shared parent.
- **Readability.** Small functions, domain names, why-comments with Thunderbird
  or RFC links. No dead or commented-out code.
- **UI, design-first.**
  - Every UI `.tsx` has a `design-ref` line, and the references it names
    really match what was built. Open them and compare.
  - Icons come only from the Notion Icons export.
  - Empty, error and first-run states use library illustrations.
  - Documents, side panels, settings, forms and onboarding follow the
    usage-map rows for their surfaces.
  - Tokens and design-system components only; no signs of invented UI.
  - Compare against the references with the overlay when the app runs; the
    catalogue records accepted differences.
  - Flag any screen that could have used a library reference but didn't. That
    is a **major** finding.
- **Rust.** Typed errors. No unwrap. Protocol crates don't touch the store.
  Crates depend only on lower layers (`02-architecture.md`).
- **Data.** Migrations match the phase's DDL and naming, and no committed
  migration was edited.
- **Commits.** Conventional, one logical change each, and no AI attribution.

## 4. Visible result

If the app can run here, follow the phase's **Manual checks** and report each as
pass or fail, with what you saw. If it can't run (no display), say so and list
the manual checks for the user.

## Output

- A findings table: severity (blocker, major, minor), the step or file, what's
  wrong, and the fix.
- A list of checks with real results.
- A verdict: **on track**, **fix before continuing**, or **step ticked but not
  done** (untick it).

Don't fix things during verify unless the user asks. Offer `/mrvmail continue N`
with the fixes as the next steps.
