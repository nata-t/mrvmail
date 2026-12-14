# Tab types

**In one sentence:** every kind of tab (mail, message, settings, compose,
search) is described once, in a `TabTypeDefinition`, and the tab system only
ever talks to that description.

**Where it lives:** `apps/desktop/src/features/tabs/tab-registry.ts`

## The idea

Thunderbird's `tabmail.js` starts with a long comment that defines what a *tab
mode* must provide. Each mode says what its tabs are called and whether they
can close. It says how to open one and how many may be open (`maxTabs`), and
how to save one for the next session and bring it back (`persistTab`,
`restoreTab`). The tab strip, the close and undo logic and the session store
never look inside a tab. They call those hooks.

We keep that contract and drop the XUL around it. A tab type is a plain
object. Its state is plain data: for a mail tab, the folder and which panes
show; for a message tab, the message id. `render` turns the state into React.
`persist` and `restore` turn it into saved JSON and back.

`restore` gets `unknown`: whatever was saved, possibly by an older version or
by hand. It must check the shape before trusting it, and it answers `null`
when the data doesn't fit. The tab is then skipped, never half-built.
`restoreWith(schema)` builds that check from a zod schema, so each type writes
its shape once.

## The code

**File:** `apps/desktop/src/features/tabs/tab-registry.ts`

```ts
{{#include ../../../../apps/desktop/src/features/tabs/tab-registry.ts:tab_type_definition}}
```

**What it does:** lists what a tab type provides, with the same names
Thunderbird uses where they mean the same thing (`isDefault`, `maxTabs`,
`canClose`).

```ts
{{#include ../../../../apps/desktop/src/features/tabs/tab-registry.ts:create_tab_registry}}
```

**What it does:** keeps the registered types by name.

**Why it's written this way:** registering the same type twice keeps the
first, exactly as `registerTabType` does (`if (aTabType.name in
this.tabTypes) return;`). Hot reloads and tests can therefore register freely.
The registry forgets each type's state type, because tabs of different types
live in one list. That is safe: a tab's state only ever comes from its own
type's `restore` or `open`, and only ever goes back to that same type.

## Try it

```bash
pnpm -C apps/desktop exec vitest run src/features/tabs/tab-registry.test.ts
```
