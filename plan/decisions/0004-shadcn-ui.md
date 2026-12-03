# 0004: shadcn/ui as the required component base

- Status: Accepted
- Date: 2026-12-03
- Phase: plan

## Context
The user requires shadcn/ui. The look comes from the user's reference library
(`design/references/`): Notion pages, Notion Icons and the Club illustrations.
The components need to be fully restyled to match it.

## Options
1. shadcn/ui: the component source is copied into the repo, built on Radix
   primitives and Tailwind, so every component can be edited to match the
   references.
2. A packaged library (MUI, Mantine, Chakra): fast to start, but its own look
   is hard to remove, and theming fights the references.

## Decision
shadcn/ui, added through its CLI into
`apps/desktop/src/shared/design-system/primitives/`, then customized to the
references. No second component library is ever installed.

## Consequences
- We own the component code, so customizing it is ordinary editing.
- shadcn's default look counts as a defect (rules §6). Each primitive is
  restyled from the references in Phase 2.
- CLI-generated primitives are excluded from the size limits by an explicit
  list, never by a blanket ignore.
