// design-ref: list-header | U4 (Page 1 top bar, fig:Ml8zBe:1:135; figma-values.md § Top bar)
import {
  Button,
  useTheme,
  type Density,
  type FontScale,
  type ThemeSetting,
} from "@/shared/design-system";

import { Segmented } from "../segmented/segmented";

const THEMES: readonly ThemeSetting[] = ["light", "dark", "system"];
const DENSITIES: readonly Density[] = ["compact", "normal", "relaxed"];
const FONT_SCALES: readonly FontScale[] = ["sm", "md", "lg", "xl"];

export interface PreviewToolbarProps {
  title: string;
  overlayOn: boolean;
  onToggleOverlay: () => void;
}

/** Theme, density and font scale switches, and the overlay toggle. */
export function PreviewToolbar({ title, overlayOn, onToggleOverlay }: PreviewToolbarProps) {
  const { theme, setTheme, density, setDensity, fontScale, setFontScale } = useTheme();
  return (
    <header className="flex flex-wrap items-center justify-between gap-3 border-b border-divider p-4">
      <h1 className="text-sm font-label tracking-label text-text-primary">{title}</h1>
      <div className="flex flex-wrap items-center gap-x-6 gap-y-2">
        <Segmented label="Theme" options={THEMES} value={theme} onChange={setTheme} />
        <Segmented label="Density" options={DENSITIES} value={density} onChange={setDensity} />
        <Segmented label="Text" options={FONT_SCALES} value={fontScale} onChange={setFontScale} />
        <Button
          size="xs"
          variant={overlayOn ? "secondary" : "ghost"}
          aria-pressed={overlayOn}
          onClick={onToggleOverlay}
        >
          Overlay
        </Button>
      </div>
    </header>
  );
}
