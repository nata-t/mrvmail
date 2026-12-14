# Threads fixture

Fifteen made-up messages forming six conversations, named so that sorted order
scrambles them (replies before the messages they answer). `manifest.json`
gives the expected message count, thread count and grouping:

- **Budget** (`a*`): `a2` never arrives; `a3`, `a4` and `a5` still join `a1`.
- **Trip** (`b*`): `b1` never arrives; `b2` and `b3` are siblings under it, and
  `b4` has only `In-Reply-To: <b2>`.
- **Lunch** (`c*`): `c3` lists only `<c2>` in `References` (a trimmed chain).
- **Hello** (`d1`, `e1`): same subject key, but strict threading keeps them apart.
- **Venue** (`x*`): `x1` and `x2` reference different missing messages; `x3`
  references both and merges the two threads.
