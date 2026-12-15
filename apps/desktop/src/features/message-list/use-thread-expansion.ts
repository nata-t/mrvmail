import { useQueryClient } from "@tanstack/react-query";
import { useCallback } from "react";

import { useTransport, type ViewHandle } from "@/shared/core-client";

import { invalidateView } from "./message-list.queries";

export interface ThreadExpansion {
  /** Opens or closes one thread. */
  toggle: (thread: number, expanded: boolean) => void;
  /** Opens or closes every thread (`*` and `\`). */
  setAll: (expanded: boolean) => void;
}

// ANCHOR: use_thread_expansion
/**
 * Which threads are open belongs to the view in the core (decision 0018): the
 * list asks the core to change it, then refetches the view's rows and count,
 * since opening a thread inserts its messages below it.
 */
export function useThreadExpansion(handle: ViewHandle | null): ThreadExpansion {
  const transport = useTransport();
  const queryClient = useQueryClient();
  const toggle = useCallback(
    (thread: number, expanded: boolean) => {
      if (handle === null) return;
      void transport.setThreadExpanded(handle, thread, expanded).then(() => {
        invalidateView(queryClient, handle);
      });
    },
    [transport, queryClient, handle],
  );
  const setAll = useCallback(
    (expanded: boolean) => {
      if (handle === null) return;
      void transport.setAllThreadsExpanded(handle, expanded).then(() => {
        invalidateView(queryClient, handle);
      });
    },
    [transport, queryClient, handle],
  );
  return { toggle, setAll };
}
// ANCHOR_END: use_thread_expansion
