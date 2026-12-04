# Learning-site theme

Shared by the hub and every phase site (`theme = "../theme"` in each `book.toml`).
mdBook falls back to its built-in file for anything not in this folder, so only
the files we change live here.

| File | Why it is here |
|---|---|
| `index.hbs` | mdBook 0.5.4's template plus an "All phases" link to the hub in the menu bar |
| `highlight.js` | mdBook 0.5.4's highlight.js 10.1.1, plus a `tsx` alias for the TypeScript grammar |
| `head.hbs` | Shared styles (File / What / Why blocks, the "All phases" link), inlined into every page's `<head>`. mdBook's `additional-css` copies files relative to each book, so a shared stylesheet can't live there |

When mdBook is upgraded, regenerate the defaults with `mdbook init --theme` in a
temporary folder and re-apply the marked changes.
