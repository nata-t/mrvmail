import { StrictMode } from "react";
import { createRoot } from "react-dom/client";

import { Providers } from "./app";
import { DesignPreview } from "./features/design-preview";

// ANCHOR: preview_route
// The Design Preview on a page of its own, for the visual and overlay tests:
// `/preview.html#icons`. In the app it is a dev-only tab (Phase 3). Vite builds
// only index.html, so this page never ships.
const root = document.getElementById("root");
if (!root) {
  throw new Error("preview.html has no #root element");
}
createRoot(root).render(
  <StrictMode>
    <Providers>
      <DesignPreview />
    </Providers>
  </StrictMode>,
);
// ANCHOR_END: preview_route
