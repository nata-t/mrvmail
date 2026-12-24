# Asset licenses

One row per icon or illustration pack exported into
`apps/desktop/src/shared/design-system/`. Phase 32's release gate
(`tools/release/check-design-assets.py`) fails if an exported asset has no row,
or if decision 0013 doesn't confirm the rights to ship it.

| Pack | Source (library id) | Exported to | License / rights | Decision | Exported on |
|---|---|---|---|---|---|
| Notion Icons (56 names: 38 from the sample, 18 derived from sample strokes) | `fig:b8rhGY:14363:11` (U1) | `shared/design-system/icons/svg/`, `icon-set.generated.json` | Full rights held (user, 2026-12-03) | 0013 | 2026-12-04 |
| Notion Club (15 drawings × 2 styles) | `fig:b8rhGY:14363:9` (U2) | `shared/design-system/illustrations/svg/notion-club/` | Full rights held (user, 2026-12-03) | 0013 | 2026-12-04 |
| Office Club (15 drawings × 2 styles) | `fig:b8rhGY:14363:8` (U2) | `shared/design-system/illustrations/svg/office-club/` | Full rights held (user, 2026-12-03) | 0013 | 2026-12-04 |
| Ecommerce Club (15 drawings × 2 styles) | `fig:b8rhGY:14363:10` (U3) | `shared/design-system/illustrations/svg/ecommerce-club/` | Full rights held (user, 2026-12-03) | 0013 | 2026-12-04 |
| Provider marks (`provider-google`, `provider-microsoft`, 2 derived icons) | Google G and Microsoft logo, `design/references/brand/` (reference only, not shipped) | `shared/design-system/icons/svg/provider-*.svg` | Our own one-colour line redraws of third-party trademarks, used only to label the matching sign-in button. Recheck Google's sign-in branding guidelines before release (Phase 32) | 0013 | 2026-12-24 |
| Inter 4 (variable, Latin, Latin Ext., Cyrillic, Greek) | Fontsource `@fontsource-variable/inter` 5.3.0 (Figma Page 1 text style) | `shared/design-system/fonts/inter-*.woff2` | SIL OFL 1.1, `fonts/LICENSE-Inter.txt` | 0012 | 2026-12-04 |
| JetBrains Mono (variable, same subsets) | Fontsource `@fontsource-variable/jetbrains-mono` 5.3.0 | `shared/design-system/fonts/jetbrains-mono-*.woff2` | SIL OFL 1.1, `fonts/LICENSE-JetBrainsMono.txt` | 0012 | 2026-12-04 |
