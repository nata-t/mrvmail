# 0011: Project license

- Status: Accepted
- Date: 2026-12-03
- Phase: 1

## Context
mrvmail studies Thunderbird closely and may port parts of it nearly line for
line: tokenizer tables, parser state machines, pref defaults. Phase 21 may
vendor `ms_graph_tb`. Both are MPL-2.0. The license also bears on later
library choices, such as the OpenPGP library (0060), where Sequoia is
LGPL-2.0+ and rPGP is MIT/Apache-2.0.

## Options
1. MPL-2.0: the same license as Thunderbird, so ported files and vendored crates
   need no special handling. Copyleft applies per file, so the rest of the code
   stays easy to reuse.
2. GPL-3.0-or-later: copyleft over the whole app. MPL code is compatible with it,
   but it is stricter for anyone reusing our code.
3. MIT OR Apache-2.0: the most permissive. Any closely ported file still keeps
   its MPL-2.0 header, so the repo ends up with mixed licenses.

## Decision
MPL-2.0 for the whole project. The root `LICENSE` holds the MPL-2.0 text
(step 1.1.1). Files ported closely from Thunderbird keep their original MPL-2.0
header plus a note naming the source file.

## Consequences
- Closely ported Thunderbird code and a vendored `ms_graph_tb` need nothing extra.
- Every dependency must be compatible with MPL-2.0. Check this again when 0060
  (OpenPGP) is written: statically linking an LGPL library still means users
  must be able to relink the app.
- `Cargo.toml` and `package.json` use `license = "MPL-2.0"`.
