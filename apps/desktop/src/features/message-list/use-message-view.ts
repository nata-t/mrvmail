import { useEffect, useState } from "react";

import {
  useTransport,
  type ViewHandle,
  type ViewOptions,
  type ViewSpec,
} from "@/shared/core-client";

// ANCHOR: use_message_view
/**
 * Opens a view in the core for as long as the list shows it, and reopens it
 * when the spec or the options change. Opening has a side effect (the core
 * keeps the view until it is closed), so this is an effect, not a query: a
 * view opened after the component let go of it is closed at once.
 */
export function useMessageView(spec: ViewSpec | null, options: ViewOptions): ViewHandle | null {
  const transport = useTransport();
  const key = JSON.stringify([spec, options]);
  const [opened, setOpened] = useState<{ key: string; handle: ViewHandle } | null>(null);
  useEffect(() => {
    // Read back from `key`: spec and options are new objects on every render.
    const [spec, options] = JSON.parse(key) as [ViewSpec | null, ViewOptions];
    if (!spec) return undefined;
    let handle: ViewHandle | null = null;
    let released = false;
    void transport.openView(spec, options).then((opened) => {
      if (released) {
        void transport.closeView(opened);
        return;
      }
      handle = opened;
      setOpened({ key, handle: opened });
    });
    return () => {
      released = true;
      if (handle !== null) void transport.closeView(handle);
    };
  }, [transport, key]);
  return opened?.key === key ? opened.handle : null;
}
// ANCHOR_END: use_message_view
