import { useState } from "react";

import { useCoreEvent } from "@/shared/core-client";

// ANCHOR: use_body_version
/**
 * A number that changes when message `id`'s body must load again: after
 * remote content is allowed (`RemoteContentChanged`; an empty list means
 * every message), or once its body arrives from the server
 * (`MessageBodyReady`, 9.7). It goes into the body URL as `?v=`.
 */
export function useBodyVersion(id: number): number {
  const [version, setVersion] = useState(0);
  useCoreEvent("RemoteContentChanged", (event) => {
    if (event.message_ids.length === 0 || event.message_ids.includes(id)) {
      setVersion((v) => v + 1);
    }
  });
  // "Load remote content" switched in Settings → Privacy: reload with the new rule.
  useCoreEvent("SettingChanged", (event) => {
    if (event.key === "privacy.remote_content.load_all") setVersion((v) => v + 1);
  });
  useCoreEvent("MessageBodyReady", (event) => {
    if (event.id === id) setVersion((v) => v + 1);
  });
  return version;
}
// ANCHOR_END: use_body_version
