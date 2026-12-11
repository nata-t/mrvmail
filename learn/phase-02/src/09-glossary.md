# Glossary

**Accepted difference**: a way a built part knowingly differs from its
reference, with the reason, recorded per surface in `catalog.md`.

**Baseline**: a stored screenshot the visual tests compare against. Rewritten
only on purpose, with `just e2e-visual --update-snapshots`.

**Bridge**: `shadcn-bridge.css`, which maps shadcn's variable names
(`--primary`, `--muted-foreground`, …) onto our role tokens.

**Density**: `data-density` (compact, normal, relaxed), which changes row
heights and spacing tokens, as Thunderbird's UI density does.

**design-ref line**: the first line of every UI `.tsx`, naming the surfaces and
references it was built from. Lint fails without it.

**Difference mode**: the overlay mode that blends the reference with the live
UI so matching pixels turn black and differences glow.

**Forced state**: hover or focus held on with `.force-hover` or `.force-focus`,
so the preview and the baselines can show them without a pointer.

**Missing reference**: a surface or state with no capture to compare with. The
nearest reference is used and the gap is marked `missing-reference`.

**Moment**: a named situation an illustration is drawn for (`inbox-zero`,
`sync-error`, …), mapped to a Club drawing in `illustration-uses.ts`.

**Primitive token**: a raw value sampled from a reference
(`--stone-600: #706f6c`). Components never use these directly.

**Role token**: a value with a meaning (`--text-muted`), defined for light and
dark from primitive tokens. Components use only these.

**Surface**: a named piece of the UI (`list-header`, `inbox-row`, …), listed in
`12-design-surfaces.md`. References, catalogue entries and `design-ref` lines
all name surfaces.

**Usage map**: `design/references/usage-map.md`, rows U1 to U22 saying which
library entries serve which surfaces, and what to take from each.
