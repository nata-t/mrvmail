import { useEffect, useState } from "react";

import {
  useTransport,
  type Transport,
  type ViewHandle,
  type ViewOptions,
  type ViewSpec,
} from "@/shared/core-client";

import { createViewLeases, type ViewLeases } from "./view-lease.logic";

const leasesByTransport = new WeakMap<Transport, ViewLeases>();

/** One set of view leases per transport, shared by every list. */
function leasesFor(transport: Transport): ViewLeases {
  let leases = leasesByTransport.get(transport);
  if (!leases) {
    leases = createViewLeases(transport);
    leasesByTransport.set(transport, leases);
  }
  return leases;
}

// ANCHOR: use_message_view
/**
 * Opens a view in the core for as long as the list shows it, and reopens it
 * when the spec or the options change. Opening has a side effect (the core
 * keeps the view until it is closed), so this is an effect, not a query. The
 * view is leased (view-lease.logic.ts): a list that remounts at once gets the
 * same view back rather than a second one.
 */
export function useMessageView(spec: ViewSpec | null, options: ViewOptions): ViewHandle | null {
  const transport = useTransport();
  const key = JSON.stringify([spec, options]);
  const [opened, setOpened] = useState<{ key: string; handle: ViewHandle } | null>(null);
  useEffect(() => {
    // Read back from `key`: spec and options are new objects on every render.
    const [spec, options] = JSON.parse(key) as [ViewSpec | null, ViewOptions];
    if (!spec) return undefined;
    const lease = leasesFor(transport).acquire(spec, options);
    let live = true;
    void lease.handle.then((handle) => {
      if (live) setOpened({ key, handle });
    });
    return () => {
      live = false;
      lease.release();
    };
  }, [transport, key]);
  return opened?.key === key ? opened.handle : null;
}
// ANCHOR_END: use_message_view
