// design-ref: row-hover-actions, composer-toolbar | icon-button.tsx: the reader toolbar's row of actions, a pressed toggle, the dense size
import { useState } from "react";

import { ThemePair } from "../theme-pair";
import { IconButton } from "./icon-button";

function StarToggle() {
  const [starred, setStarred] = useState(false);
  return (
    <IconButton
      icon="star"
      label={starred ? "Unstar" : "Star"}
      shortcut="s"
      pressed={starred}
      onClick={() => {
        setStarred((value) => !value);
      }}
    />
  );
}

export function IconButtonPreview() {
  return (
    <ThemePair>
      <div role="toolbar" aria-label="Message actions" className="flex items-center gap-1">
        <IconButton icon="archive" label="Archive" shortcut="e" />
        <IconButton icon="trash" label="Delete" shortcut="#" />
        <IconButton icon="snooze" label="Snooze" shortcut="h" />
        <StarToggle />
        <IconButton icon="more" label="More actions" />
        <IconButton icon="side-peek" label="Hide reader" commandId="layout.toggleReader" />
      </div>
      <div className="flex items-center gap-1">
        <IconButton icon="reply" label="Reply" shortcut="r" size="xs" />
        <IconButton icon="forward" label="Forward" shortcut="f" size="xs" />
        <IconButton icon="archive" label="Archive" size="xs" disabled />
      </div>
      <div aria-label="Forced states" role="group" className="flex items-center gap-1">
        <IconButton icon="archive" label="Archive (hover)" className="force-hover" />
        <IconButton icon="archive" label="Archive (focus)" className="force-focus" />
        <IconButton icon="star" label="Star (pressed)" pressed />
      </div>
    </ThemePair>
  );
}
