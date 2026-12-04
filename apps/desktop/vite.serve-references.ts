// Dev-only: serves design/references/ at /__refs/ for the Design Preview's
// reference overlay (Phase 2.6.4). `apply: "serve"` keeps it out of builds,
// so no reference screenshot can end up in the shipped app.
import { createReadStream, existsSync, statSync } from "node:fs";
import { extname, join, normalize, sep } from "node:path";
import { fileURLToPath } from "node:url";

import type { Plugin } from "vite";

export const REFS_PREFIX = "/__refs/";
const root = fileURLToPath(new URL("../../design/references", import.meta.url));
const TYPES: Record<string, string> = {
  ".json": "application/json",
  ".png": "image/png",
  ".jpg": "image/jpeg",
  ".jpeg": "image/jpeg",
  ".webp": "image/webp",
  ".avif": "image/avif",
  ".svg": "image/svg+xml",
};

// ANCHOR: resolve_path
/** The file a /__refs/ URL names, or null if it would leave design/references/. */
export function referencePath(url: string): string | null {
  const relative = decodeURIComponent(url.slice(REFS_PREFIX.length).split("?")[0] ?? "");
  const file = normalize(join(root, relative));
  if (!file.startsWith(root + sep)) return null;
  return existsSync(file) && statSync(file).isFile() ? file : null;
}
// ANCHOR_END: resolve_path

export function serveReferences(): Plugin {
  return {
    name: "mrv-serve-references",
    apply: "serve",
    configureServer(server) {
      server.middlewares.use((req, res, next) => {
        if (!req.url?.startsWith(REFS_PREFIX)) {
          next();
          return;
        }
        const file = referencePath(req.url);
        if (!file) {
          res.statusCode = 404;
          res.end();
          return;
        }
        res.setHeader(
          "Content-Type",
          TYPES[extname(file).toLowerCase()] ?? "application/octet-stream",
        );
        res.setHeader("Cache-Control", "no-cache");
        createReadStream(file).pipe(res);
      });
    },
  };
}
