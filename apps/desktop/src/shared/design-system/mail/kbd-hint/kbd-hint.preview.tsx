// design-ref: command-palette, tooltip | kbd-hint.tsx: single keys, chords and sequences, on Linux and macOS
import { ThemePair } from "../theme-pair";
import { KbdHint } from "./kbd-hint";

const shortcuts = ["c", "mod+a", "mod+shift+p", "g t", "esc"];

export function KbdHintPreview() {
  return (
    <ThemePair>
      {(["other", "mac"] as const).map((platform) => (
        <div key={platform} className="flex flex-wrap items-center gap-4">
          <span className="w-12 text-xs text-text-muted">
            {platform === "mac" ? "macOS" : "Linux"}
          </span>
          {shortcuts.map((shortcut) => (
            <KbdHint key={shortcut} shortcut={shortcut} platform={platform} />
          ))}
        </div>
      ))}
    </ThemePair>
  );
}
