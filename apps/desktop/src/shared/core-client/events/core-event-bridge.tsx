import { useQueryClient } from "@tanstack/react-query";
import { useEffect } from "react";

import { useTransport } from "../transport-context";
import { runInvalidations } from "./invalidation-registry";

// ANCHOR: core_event_bridge
/**
 * Mounted once, inside the transport and query providers. Every core event
 * runs the invalidation rules registered for its kind.
 */
export function CoreEventBridge() {
  const transport = useTransport();
  const queryClient = useQueryClient();
  useEffect(
    () =>
      transport.onEvent((event) => {
        runInvalidations(event, queryClient);
      }),
    [transport, queryClient],
  );
  return null;
}
// ANCHOR_END: core_event_bridge
