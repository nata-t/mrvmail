# mrvmail: instructions for coding agents

mrvmail is a desktop email client with a Rust core (`crates/`) and a
React + Tauri UI (`apps/desktop/`). Its behavior is modeled on Thunderbird
(`../thunderbird-desktop`), and its look on Notion Mail references
(`design/references/`).

Before doing anything:

1. Read [`plan/foundations/01-rules-for-agents.md`](plan/foundations/01-rules-for-agents.md). Every rule there applies.
2. Open [`plan/README.md`](plan/README.md) and find the current phase in the status table.
3. Read that phase file in `plan/phases/` in full, and go through its pre-phase checklist.

Things that are easy to get wrong:

- **Folders are feature-based.** Use the standard feature layout in
  [`plan/foundations/03-repo-layout.md`](plan/foundations/03-repo-layout.md).
  Never create app-wide `components/`, `hooks/`, `lib/` or `utils/` folders.
- **Keep code small.** Files stay ≤ 200 lines and functions ≤ 40 lines. Tooling
  enforces this.
- **UI uses design-system tokens and customized shadcn primitives only.** Open the
  cited design references before every UI step.
- **Every phase ends with a visible feature and its learning site** (`learn/phase-NN/`).
- **You may add phases and steps.** Log every plan change in `plan/PLAN-CHANGES.md`.

Playbooks and helper scripts for every common task (orient, start, continue,
verify, finish, review-plan, learn, tb, design, questions) live in
[`.claude/skills/mrvmail/`](.claude/skills/mrvmail/SKILL.md). Where skills are
supported, run them as `/mrvmail <action> [args]`.
