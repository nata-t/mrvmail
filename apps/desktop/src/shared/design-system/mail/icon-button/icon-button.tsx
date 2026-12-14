// design-ref: row-hover-actions, composer-toolbar, list-header | reader-split__selected__light__01 toolbar (glyphs ≈ 14 → 16px icons, pitch ≈ 33 → 28px buttons 4 apart), inbox-list__hover-row__light__01 (muted icons in 28px squares); tooltip from tooltip.tsx
import type { ComponentProps } from "react";

import { ariaKeyshortcuts, hintShortcut, shortcutRegistry } from "@/shared/keyboard";

import { cn } from "../../cn";
import { Icon } from "../../icons/icon";
import type { IconName } from "../../icons/icon-names";
import { Button } from "../../primitives/button";
import { Tooltip, TooltipContent, TooltipTrigger } from "../../primitives/tooltip";
import { KbdHint } from "../kbd-hint/kbd-hint";

export interface IconButtonProps extends Omit<ComponentProps<"button">, "children" | "aria-label"> {
  icon: IconName;
  /** The action's name: the accessible name and the tooltip text. */
  label: string;
  /** Shown in the tooltip, like "e" or "mod+shift+u" (see KbdHint). */
  shortcut?: string;
  /** A command whose key the tooltip shows, from the keymap (`layout.toggleReader` → F8). */
  commandId?: string;
  /** For toggles such as Star: announced as pressed, shown in the selected fill. */
  pressed?: boolean;
  /** "sm" (28) for toolbars and hover actions, "xs" (24) for dense rows. */
  size?: "xs" | "sm";
  tooltipSide?: ComponentProps<typeof TooltipContent>["side"];
}

// ANCHOR: icon_button
/**
 * A ghost icon button that names itself in a tooltip, with its shortcut:
 * given, or looked up in the keymap for `commandId`.
 */
export function IconButton({
  icon,
  label,
  shortcut,
  commandId,
  pressed,
  size = "sm",
  tooltipSide = "bottom",
  className,
  ...props
}: IconButtonProps) {
  const combo = commandId === undefined ? undefined : shortcutRegistry.comboFor(commandId);
  const hint = shortcut ?? (combo && hintShortcut(combo));
  return (
    <Tooltip>
      <TooltipTrigger asChild>
        <Button
          variant="ghost"
          size={size}
          iconOnly
          aria-label={label}
          aria-pressed={pressed}
          aria-keyshortcuts={combo && ariaKeyshortcuts(combo)}
          data-slot="icon-button"
          className={cn(
            "aria-pressed:bg-surface-selected-nav aria-pressed:text-text-primary",
            className,
          )}
          {...props}
        >
          <Icon name={icon} size={size === "xs" ? "xs" : "sm"} />
        </Button>
      </TooltipTrigger>
      <TooltipContent
        side={tooltipSide}
        shortcut={hint === undefined ? undefined : <KbdHint shortcut={hint} />}
      >
        {label}
      </TooltipContent>
    </Tooltip>
  );
}
// ANCHOR_END: icon_button
