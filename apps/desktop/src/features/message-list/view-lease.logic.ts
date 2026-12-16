import type { Transport, ViewHandle, ViewOptions, ViewSpec } from "@/shared/core-client";

/** A view a list holds: its handle once open, and how to let it go. */
export interface ViewLease {
  handle: Promise<ViewHandle>;
  release: () => void;
}

interface Idle {
  handle: Promise<ViewHandle>;
  timer: ReturnType<typeof setTimeout>;
}

// ANCHOR: view_leases
/**
 * Hands out core views to message lists. A released view stays open for one
 * tick: a list that remounts at once (React's StrictMode, a layout settling
 * during start-up) gets the same view back instead of making the core build a
 * second one of the same 200,000 rows. A view in use is never shared, so two
 * lists on one folder keep their own open threads.
 */
export function createViewLeases(transport: Transport, grace = 0) {
  const idle = new Map<string, Idle>();
  return {
    acquire(spec: ViewSpec, options: ViewOptions): ViewLease {
      const key = JSON.stringify([spec, options]);
      const waiting = idle.get(key);
      if (waiting) clearTimeout(waiting.timer);
      idle.delete(key);
      const handle = waiting?.handle ?? transport.openView(spec, options);
      let released = false;
      return {
        handle,
        release: () => {
          if (released) return;
          released = true;
          const timer = setTimeout(() => {
            idle.delete(key);
            void handle.then((h) => transport.closeView(h));
          }, grace);
          const previous = idle.get(key);
          if (previous) {
            // Two idle views of one kind: keep the newer, close the older now.
            clearTimeout(previous.timer);
            void previous.handle.then((h) => transport.closeView(h));
          }
          idle.set(key, { handle, timer });
        },
      };
    },
  };
}
// ANCHOR_END: view_leases

export type ViewLeases = ReturnType<typeof createViewLeases>;
