# Rules for agents

Every agent working on mrvmail follows these rules. Read this file in full
before starting any phase, and read it again whenever you start a new phase.

The root [`AGENTS.md`](../../AGENTS.md) points here, so tools that load
`AGENTS.md` find these rules automatically.

## 1. How to work through a phase

1. Read [`plan/README.md`](../README.md) and find the first phase that isn't marked done.
2. Read the whole phase file before writing any code.
3. Go through the **pre-phase checklist**. If an item is false, stop and fix it, or ask the user if it's a decision only they can make.
4. Work through the sub-phases in order and the steps inside them in order.
5. After each step:
   - run the checks the step names,
   - tick the step in the phase file (`- [ ]` becomes `- [x]`),
   - commit (see [section 8](#8-git-and-commits)).
6. When every step is done, go through **done criteria** and the **post-phase checklist**.
7. Mark the phase done in the status table in [`plan/README.md`](../README.md).

One step is a single sitting of work. If a step turns out bigger than that, split
it into smaller steps in the phase file before you start it (see
[section 9](#9-changing-the-plan)).

## 2. Work from the real Thunderbird code

The Thunderbird source is at `../thunderbird-desktop` (relative to the repo
root). In the plan, paths written as `TB/...` mean that folder.

- **Before building a feature, read the Thunderbird files the phase lists.** Read
  the code, not just the file names. Look at how it handles edge cases, server
  quirks and errors.
- Thunderbird is the reference for **behavior**: what happens when a server
  misbehaves, which edge cases exist, which settings users expect. Follow it unless
  the phase says to simplify or skip.
- Don't copy Thunderbird's **structure**: XPCOM, XUL, `nsI*` interfaces, URL-based
  commands, deep inheritance. Rebuild the behavior with the architecture in
  [02-architecture.md](02-architecture.md).
- **Look at the tests too.** Thunderbird's tests are a spec you can run. Turn the
  scenarios in `TB/mailnews/*/test/unit/` into our own tests.
- **Write down what you learned.** Every phase's learning site has a "Thunderbird
  inspiration" page. Note each file you studied, what you took from it, and what you
  left out and why.
- **Licensing.** Thunderbird is MPL-2.0. If you port code closely, for example a
  tokenizer table or a parser state machine, put it in its own file with the
  MPL-2.0 header and a note about where it came from. Reimplementing an idea in
  your own code needs no header.
- [10-thunderbird-map.md](10-thunderbird-map.md) is the index of what lives where.

## 3. Be specific

- Use exact paths, package and crate names, commands, table and column names,
  and type names. Never write "add a helper" or "update the store".
- When a step says "create X", create exactly that path. If you have to change it,
  fix the plan in the same commit.
- Pin dependency versions: Rust in `Cargo.lock`, JavaScript in `pnpm-lock.yaml`.
  Record why you chose a library in a decision record
  ([`plan/decisions/`](../decisions/README.md)).

## 4. Code size and readability

These limits are enforced by tooling set up in Phase 1.4. CI fails when they
are broken.

| Rule | Target | Hard limit |
|---|---|---|
| Lines per source file (TS, TSX, Rust) | ≤ 120 | 200 |
| Lines per test file | ≤ 200 | 300 |
| Lines per function or method | ≤ 20 | 40 |
| Lines per React component (the function body) | ≤ 60 | 100 |
| Parameters per function | ≤ 3 | 4 (use an options object or struct beyond that) |
| Nesting depth | ≤ 2 | 3 |
| Cyclomatic complexity | ≤ 6 | 10 |

Generated files (`bindings.ts`, shadcn primitives copied by the CLI, migrations
SQL) are excluded by an explicit list in the tooling config, never by a
blanket ignore.

**Readability rules**

- **Name things for what they mean in the domain**, such as `FolderSyncState`,
  `apply_vanished_uids` or `useMessageWindow`. Never use `data`, `info`, `helper`,
  `manager2` or `utils`.
- **One job per function.** If you need "and" to describe it, split it.
- **Early returns** instead of nested `if`/`else`.
- **No clever one-liners.** A chained iterator is fine when it reads like a
  sentence. Otherwise use a loop.
- **Comments explain *why*, not *what*.** Link the Thunderbird file or RFC section
  when behavior comes from there, for example
  `// RFC 7162 §3.2.5: VANISHED (EARLIER) lists UIDs expunged since our MODSEQ.`
- **No dead code, no commented-out code, no `TODO` without a step reference.**
  Write `TODO(phase-11.6): undo for moves`.
- **Errors are typed.** Rust library crates use `thiserror` enums, and only
  binaries use `anyhow`. TypeScript uses a `CoreError` union from the
  core-client, never a bare `throw "string"`.
- **No `unwrap()`/`expect()` in non-test Rust code.** Tests and Criterion
  benches (`benches/`) count as test code. The only other exception is
  provably impossible cases, with a comment saying why.
- **No `any` in TypeScript.** Use `unknown`, then narrow it.

## 5. Folder structure: features, never types

The full standard is in [03-repo-layout.md](03-repo-layout.md). The short
version:

- Code is grouped by **feature or domain**: `features/message-list/`,
  `crates/mrv-imap/src/folder_sync/`.
- **Inside a feature, files sit next to each other**: the component, its hook, its
  logic, its types, its test and its styles.
- **No global dumping folders.** No app-wide `components/`, `hooks/`, `lib/` or
  `utils/`.
- **Promotion rule:**
  - Code used by one feature stays in that feature.
  - When a second feature needs it, move it to the nearest shared parent in the
    same commit, and update both imports.
  - Only code that is truly app-wide goes in `src/shared/`.
- **Features import other features only through their `index.ts`.** Never reach
  into another feature's files. Lint enforces this.
- **Rust follows the same rule.** Crates are split by domain, and modules inside
  a crate are split by sub-domain. Another crate only uses what `lib.rs`
  re-exports.

## 6. UI work: design-first, from the reference library

The user keeps a large reference library in `design/references/`:

- Figma links in `figma-links.md`: Notion app pages, Notion-inspired documents,
  the Notion website, the **Notion Icons** set, the **Notion Club / Office Club /
  Ecommerce Club** illustrations, and wallpapers;
- screenshots in `screenshots/`.

**The app must look designed from this library, never invented.** Generic,
made-up UI is a defect, the same as a failing test.

**Before any UI step:**

1. Run `python3 .claude/skills/mrvmail/scripts/design.py refs <phase>`. It lists,
   for every surface in the phase, the usage-map rows, Figma entries and
   screenshots to use.
2. Read [`design/references/usage-map.md`](../../design/references/usage-map.md)
   for the rows that apply, and `design/references/catalog.md` for measurements
   and accepted differences.
3. Open the actual references:
   - Figma frames through the Figma tools (`design.py figma <label>` gives the
     `fileKey` and `nodeId`), using `get_design_context`, `get_screenshot` and
     `get_variable_defs`;
   - the screenshots themselves.

   Pull exact values from Figma whenever you can.

**While building:**

- **Reuse first.** Look in this order:
  1. a design-system component that already exists;
  2. a matching library reference;
  3. a close reference you adapt.

  Invent only when all three fail. Then add a `missing-reference` entry to the
  catalogue and tell the user.
- **Use the library for more than mail screens:**
  - **Icons** come only from Notion Icons (usage row U1), through the
    design-system `<Icon>`. No other icon package.
  - **Empty, error, success and first-run states** use library illustrations
    (U2, U3). Never leave them blank or generic.
  - **Document, sidebar and side-panel layouts** come from the Notion page
    references (U4–U6).
  - **Onboarding, account connection, AI, settings, forms, integrations and
    import screens** come from the matching website pages (U7–U16).
- **Build only from design-system tokens and components** in
  `apps/desktop/src/shared/design-system/`.
  - No hard-coded colors, sizes, radii or fonts in feature code.
  - If something is missing, add it to the design system first (taken from a
    reference), with a preview entry.
- **Record where each UI file came from.** Every UI `.tsx` starts with
  `// design-ref: <surface-ids> | <usage rows or library ids>`, for example
  `// design-ref: inbox-row | U4 fig:Ml8zBe:1:132, U1`.
- **Avoid these signs of unreferenced UI** unless a reference shows them:
  - gradients or gradient text,
  - glass or blur panels,
  - purple or indigo defaults,
  - emoji as icons,
  - pulsing or bouncing attention effects,
  - default-looking shadcn components,
  - centered "hero card" layouts,
  - placeholder illustrations.
- **Copy patterns, not the brand.** Never ship Notion's logo, wordmark, product
  names, marketing copy, customer logos or people's photos.
- **Respect licensing.** Ship only assets the user has rights to (decision 0013,
  `OPEN-QUESTIONS.md`).

**After building:**

- **Compare the result with the reference** using the Design Preview overlay
  (Phase 2.6). Record accepted differences in the catalogue.
- **Run the checks.**
  - `check_work.py` and the edit hook check provenance, icon imports, raw values
    and the signs above. A failure means fixing the file, not silencing the check.
  - If the `unslop` or `impeccable` skills are available, run them as a second
    review. The references always win over their advice.
- **shadcn/ui is required.** Primitives come from the shadcn CLI and are then
  customized to the references. Never install a second component library.

## 7. Tests are part of every step

- **Each step that adds behavior adds tests in the same commit.** Rust unit tests
  go next to the code; TS tests sit next to the file as `*.test.ts(x)`.
- **Protocol code is tested against the fake servers** in `crates/mrv-testkit`.
  Behaviors Thunderbird tests get ported scenarios.
- **Bugs get a failing test first**, then the fix.
- **Never skip, ignore or weaken a test to make CI pass.** If a test is wrong, fix
  it and explain why in the commit message.
- The full strategy is in [05-testing-strategy.md](05-testing-strategy.md).

## 8. Git and commits

- **Write commits in Conventional Commits style**, for example:
  - `feat(imap): parse VANISHED responses`
  - `test(store): cover thread reparenting`
  - `docs(learn): phase 9 sync walkthrough`
- **One logical change per commit.** A step usually equals one commit.
- **Commits and project text read as written by the project owner.**
  - No AI co-author trailers, no "generated with" footers, and no tool or assistant
    names in commits, code comments, docs or file names.
  - Never change `git config user.name` or `user.email`.
- **Never commit secrets.** That includes OAuth client secrets, test passwords for
  real accounts, and tokens. Local secrets go in `.env.local`, which is
  gitignored. Commit a `.env.example` with placeholder names only.
- **Ask before any action that leaves the machine**: pushing, opening PRs,
  publishing releases or registering apps with providers.

## 9. Changing the plan

Agents are expected to improve the plan while they work.

- **Adding a step** inside a sub-phase: insert it with the next free number
  (`9.3.4a` if it must sit between `9.3.4` and `9.3.5`).
- **Adding a sub-phase**: use the next free number (`9.10`), or a letter suffix
  (`9.3a`) if it must come in the middle.
- **Adding a phase**:
  - Use a letter suffix to keep later numbers stable (`Phase 10a: Push via
    NOTIFY`).
  - Create `phases/phase-10a-<slug>.md` from
    [11-phase-template.md](11-phase-template.md).
  - Add it to [`ROADMAP.md`](../ROADMAP.md) and the status table in
    [`README.md`](../README.md).
  - A new phase must end with a visible result and its own learning site, like
    every other phase.
- **Every change to the plan** gets a line in
  [`plan/PLAN-CHANGES.md`](../PLAN-CHANGES.md): date, what changed, why.
- **Never delete a done step.** If it turned out wrong, add a new step that fixes it.
- **Decisions only the user can make**: stop and ask. These include spending money,
  registering accounts, choosing between products, and dropping a feature.

## 10. Every phase ends visible

- **No phase ends with "foundation only".** If a phase's main work is internal,
  add a small UI, CLI command or report that shows it working.
- **Every phase builds its learning site** ([08-learning-sites.md](08-learning-sites.md))
  and adds it to the hub. A phase without its site isn't done.

## 11. When you're stuck

- **Check the Thunderbird code and tests first.** Thunderbird has usually met the
  same problem.
- **Then check the RFC.** The RFCs this project relies on are listed in
  [10-thunderbird-map.md](10-thunderbird-map.md#rfcs-to-keep-open).
- **Don't guess at protocol behavior.** Write a failing test against the fake
  server, then make it pass.
- **If a library can't do what a step needs**, write a short spike, compare the
  options, record a decision, then continue.
