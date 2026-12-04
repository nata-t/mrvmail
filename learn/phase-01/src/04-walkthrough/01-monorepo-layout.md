# The monorepo layout

**In one sentence:** code is grouped by feature, never by type, and moves up
only when a second feature needs it.

**Where it lives:** the repository root · `apps/desktop/src/` · `crates/`

## The idea

```text
mrvmail/
├── apps/desktop/        the Tauri + React app
│   ├── src/app/         providers and the root layout only
│   ├── src/features/    one folder per feature
│   ├── src/shared/      truly app-wide code: design-system, core-client
│   └── src-tauri/       thin Rust glue
├── crates/              mrv-types, mrv-store, mrv-core, mrv-cli, mrv-testkit
├── learn/               these sites
├── plan/                the plan, decisions and change log
└── tools/               check-file-sizes, check-plan, scripts
```

There is no app-wide `components/`, `hooks/` or `utils/` folder. A file sits
next to the code that uses it. When a second feature needs it, it moves to the
nearest shared parent in the same commit.

## The code

**File:** `apps/desktop/src/features/app-status/index.ts`

```ts
{{#include ../../../../apps/desktop/src/features/app-status/index.ts}}
```

**What it does:** it is the only thing other code may import from the feature.

**Why it's written this way:** everything else in `app-status/` (the hook, the
query keys, the fixtures, the formatting logic) can change freely, because
nothing outside the folder can reach it. Lint enforces that (see "Quality
gates").

The feature uses the standard layout: `app-status.tsx`, `use-core-info.ts`,
`app-status.queries.ts`, `app-status.logic.ts`, `app-status.fixtures.ts`, and a
test next to each.

## Try it

```bash
ls apps/desktop/src/features/app-status
```
