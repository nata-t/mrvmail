import { StrictMode } from "react";
import { createRoot } from "react-dom/client";

import { App, boot, ReaderWindowApp, windowRoute } from "./app";

// Start-up marks for B1 and B2 (startup.perf.ts): the script runs, then boot ends.
performance.mark("mrv:script");

const root = document.getElementById("root");
if (!root) {
  throw new Error("index.html has no #root element");
}

// Dev builds and `--mode perf` builds only (4.8.1, 4.8.6): `?perf=list` shows
// B4's measuring page instead of the app; `?perf=folder` shows the app and
// lets the perf script scroll its message list. Release builds drop both.
const perfBuild = import.meta.env.DEV || import.meta.env.VITE_PERF_PAGE === "1";
const perfMode = perfBuild ? new URLSearchParams(location.search).get("perf") : null;

function startApp(appRoot: HTMLElement) {
  const route = windowRoute(location.search);
  // The saved theme is read before the first render, so the window never
  // flashes the default theme (3.7.3).
  void boot(route.kind).then((booted) => {
    performance.mark("mrv:booted");
    createRoot(appRoot).render(
      <StrictMode>
        {route.kind === "reader" ? (
          <ReaderWindowApp boot={booted} messageId={route.messageId} />
        ) : (
          <App boot={booted} />
        )}
      </StrictMode>,
    );
  });
}

if (perfMode === "list") {
  void import("@/features/message-list").then(({ PerfListPage }) => {
    createRoot(root).render(<PerfListPage />);
  });
} else {
  if (perfMode === "folder") {
    void import("@/features/message-list").then(({ installPerfHarness }) => {
      installPerfHarness(() => document.querySelector("[data-virtual-list]"));
    });
  }
  startApp(root);
}
