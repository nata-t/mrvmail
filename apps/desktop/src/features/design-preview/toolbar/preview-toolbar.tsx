// design-ref: list-header | U4 (Page 1 top bar, fig:Ml8zBe:1:135; figma-values.md § Top bar)
import {
  Button,
  useTheme,
  type Density,
  type FontScale,
  type ThemeSetting,
} from "@/shared/design-system";

interface Choice<T extends string> {
  label: string;
  options: readonly T[];
  value: T;
  onChange: (value: T) => void;
}

function Segmented<T extends string>({ label, options, value, onChange }: Choice<T>) {
  return (
    <div role="group" aria-label={label} className="flex items-center gap-1">
      <span className="pr-1 text-xs text-text-muted">{label}</span>
      {options.map((option) => (
        <Button
          key={option}
          size="xs"
          variant={option === value ? "secondary" : "ghost"}
          aria-pressed={option === value}
          onClick={() => {
            onChange(option);
          }}
        >
          {option}
        </Button>
      ))}
    </div>
  );
}

const THEMES: readonly ThemeSetting[] = ["light", "dark", "system"];
const DENSITIES: readonly Density[] = ["compact", "normal", "relaxed"];
const FONT_SCALES: readonly FontScale[] = ["sm", "md", "lg", "xl"];

/** Theme, density and font scale switches, for checking every section in each. */
export function PreviewToolbar({ title }: { title: string }) {
  const { theme, setTheme, density, setDensity, fontScale, setFontScale } = useTheme();
  return (
    <header className="flex items-center justify-between gap-6 border-b border-divider p-4">
      <h1 className="text-sm font-label tracking-label text-text-primary">{title}</h1>
      <div className="flex items-center gap-6">
        <Segmented label="Theme" options={THEMES} value={theme} onChange={setTheme} />
        <Segmented label="Density" options={DENSITIES} value={density} onChange={setDensity} />
        <Segmented label="Text" options={FONT_SCALES} value={fontScale} onChange={setFontScale} />
      </div>
    </header>
  );
}
