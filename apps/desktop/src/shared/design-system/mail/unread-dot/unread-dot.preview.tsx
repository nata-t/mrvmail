// design-ref: inbox-row | unread-dot.tsx: unread and read, static and as a toggle
import { useState } from "react";

import { ThemePair } from "../theme-pair";
import { UnreadDot } from "./unread-dot";

function ToggleDemo() {
  const [unread, setUnread] = useState(true);
  return (
    <span className="flex items-center gap-2 text-sm text-text-primary">
      <UnreadDot
        unread={unread}
        onToggle={() => {
          setUnread((value) => !value);
        }}
      />
      Click the dot to mark as {unread ? "read" : "unread"}
    </span>
  );
}

export function UnreadDotPreview() {
  return (
    <ThemePair>
      <span className="flex items-center gap-2 text-sm font-semibold text-text-primary">
        <UnreadDot unread /> Unread sender
      </span>
      <span className="flex items-center gap-2 text-sm text-text-secondary">
        <UnreadDot unread={false} /> Read sender
      </span>
      <ToggleDemo />
    </ThemePair>
  );
}
