import { useEffect, useRef } from "react";

import { useTransport } from "../transport-context";
import type { CoreEventKind, CoreEventOf } from "./invalidation-registry";

/**
 * Calls `handler` for each core event of `kind` while the component is
 * mounted. For side effects (a toast, a sound); stale data belongs in
 * `registerInvalidation` instead.
 */
export function useCoreEvent<K extends CoreEventKind>(
  kind: K,
  handler: (event: CoreEventOf<K>) => void,
): void {
  const transport = useTransport();
  const latest = useRef(handler);
  useEffect(() => {
    latest.current = handler;
  });
  useEffect(
    () =>
      transport.onEvent((event) => {
        if (event.kind === kind) {
          latest.current(event as CoreEventOf<K>);
        }
      }),
    [transport, kind],
  );
}
