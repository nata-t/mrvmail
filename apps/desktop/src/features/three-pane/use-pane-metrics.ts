import { useMemo } from "react";

import { readPaneMetrics, type PaneMetrics } from "./pane-metrics.logic";

/** The layout tokens, read once from the document's computed style. */
export function usePaneMetrics(): PaneMetrics {
  return useMemo(() => readPaneMetrics(getComputedStyle(document.documentElement)), []);
}
