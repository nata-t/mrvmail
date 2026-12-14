import { StrictMode } from "react";
import { createRoot } from "react-dom/client";

import { App, boot } from "./app";

const root = document.getElementById("root");
if (!root) {
  throw new Error("index.html has no #root element");
}

// The saved theme is read before the first render, so the window never
// flashes the default theme (3.7.3).
void boot().then((booted) => {
  createRoot(root).render(
    <StrictMode>
      <App boot={booted} />
    </StrictMode>,
  );
});
