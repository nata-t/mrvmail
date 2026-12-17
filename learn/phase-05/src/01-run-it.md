# Run it

```bash
just dev
```

Import a mailbox (Phase 4), then select a message: the reader shows its
header and, below it, the body in its sandboxed frame, as tall as its
content. Plain-text mail shows quotes as bars and the signature muted.

Without the desktop app, `pnpm -C apps/desktop dev --mode web` shows a demo
body served by Vite in the same frame:

![The reader in browser mode](images/reader-browser-mode.png)

From a terminal:

```bash
cargo run -p mrv-cli -- show 1 --tree
```

prints a message's header, its body choice, its attachments and its
numbered MIME parts.
