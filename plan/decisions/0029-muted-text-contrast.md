# 0029: Muted text contrast

- Status: Accepted
- Date: 2026-12-11
- Phase: 2.6

## Context
The contrast ratios in the Design Preview (2.6.2) showed that the light
`--text-muted` sampled from Notion Mail, `#92928f`, is 3.1:1 on white and 2.9:1
on the sidebar. WCAG 2.1 AA asks 4.5:1 for small text, and muted text is used
for dates, counts, section labels and secondary text, all small. Dark
`--text-muted` (`#8d8d8d`) already passes at 5.3:1.

## Options
1. **Darken light `--text-muted` to `#706f6c`**: 5.0:1 on white, 4.6:1 on the
   sidebar. Still reads as the same warm gray ink, one step lighter than
   `--text-secondary`. Muted text is a little darker than the references.
2. Keep `#92928f`: an exact match with the references, but small muted text
   stays below AA, and Phase 31 flags it again.

## Decision
- Light `--text-muted` is `#706f6c` (primitive `--stone-600`, replacing the
  sampled `--stone-500`).
- Dark `--text-muted` is unchanged.
- `--text-faint` (2.4:1) stays for hints next to readable text, never alone.
- Chosen by the user on 2026-12-11.

## Consequences
- The pixel pass (2.6.5) records the darker muted text as an accepted
  difference in `catalog.md`, not as a defect.
- The visual baselines (2.7) are taken with the new value.
- Phase 31 (accessibility) re-checks every text token against AA.
