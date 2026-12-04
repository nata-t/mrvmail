// design-ref: command-palette, tooltip | command-palette__open__dark__01 shortcuts ("C", "G then T", "Control+F": 12px, D-text-faint, no key caps); tooltip shortcut slot (2.4.3)
import { cn } from "../../cn";
import { currentPlatform, formatShortcut, type Platform } from "./kbd-hint.logic";

export interface KbdHintProps {
  /** "mod+a", "shift+8", or a sequence such as "g t". */
  shortcut: string;
  platform?: Platform;
  className?: string;
}

/** A keyboard shortcut in the faint hint style; read aloud with full key names. */
export function KbdHint({ shortcut, platform = currentPlatform(), className }: KbdHintProps) {
  return (
    <kbd
      data-slot="kbd-hint"
      aria-label={formatShortcut(shortcut, platform, true)}
      className={cn("font-sans text-xs whitespace-nowrap text-text-faint", className)}
    >
      {formatShortcut(shortcut, platform)}
    </kbd>
  );
}
