import { StrictMode } from "react";
import { createRoot } from "react-dom/client";

import { App, boot } from "./app";

const root = document.getElementById("root");
if (!root) {
  throw new Error("index.html has no #root element");
}

// Dev builds and `--mode perf` builds only: `?perf=list` shows B4's measuring
// page instead of the app (4.8.1). Release builds drop this branch and its import.
const perfBuild = import.meta.env.DEV || import.meta.env.VITE_PERF_PAGE === "1";
const perfPage = perfBuild && new URLSearchParams(location.search).get("perf") === "list";

if (perfPage) {
  void import("@/features/message-list").then(({ PerfListPage }) => {
    createRoot(root).render(<PerfListPage />);
  });
} else {
  // The saved theme is read before the first render, so the window never
  // flashes the default theme (3.7.3).
  void boot().then((booted) => {
    createRoot(root).render(
      <StrictMode>
        <App boot={booted} />
      </StrictMode>,
    );
  });
}
