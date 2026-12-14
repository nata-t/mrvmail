// design-ref: settings-row, list-header | settings-row.tsx rows; toggle-group.tsx segmented controls (sm, the list-header and tab-bar toggle style)
import {
  ToggleGroup,
  ToggleGroupItem,
  useTheme,
  type Density,
  type FontScale,
  type ThemeSetting,
} from "@/shared/design-system";

import { SettingsRow } from "../settings-page/settings-row";

interface Choice<T extends string> {
  value: T;
  label: string;
}

const THEMES: readonly Choice<ThemeSetting>[] = [
  { value: "light", label: "Light" },
  { value: "dark", label: "Dark" },
  { value: "system", label: "System" },
];
const DENSITIES: readonly Choice<Density>[] = [
  { value: "compact", label: "Compact" },
  { value: "normal", label: "Normal" },
  { value: "relaxed", label: "Relaxed" },
];
const FONT_SCALES: readonly Choice<FontScale>[] = [
  { value: "sm", label: "Small" },
  { value: "md", label: "Medium" },
  { value: "lg", label: "Large" },
  { value: "xl", label: "Largest" },
];

function Segmented<T extends string>(props: {
  labelId: string;
  choices: readonly Choice<T>[];
  value: T;
  onChange: (value: T) => void;
}) {
  const { labelId, choices, value, onChange } = props;
  return (
    <ToggleGroup
      type="single"
      size="sm"
      aria-labelledby={labelId}
      value={value}
      onValueChange={(next) => {
        const picked = choices.find((choice) => choice.value === next);
        if (picked) onChange(picked.value);
      }}
    >
      {choices.map((choice) => (
        <ToggleGroupItem key={choice.value} value={choice.value}>
          {choice.label}
        </ToggleGroupItem>
      ))}
    </ToggleGroup>
  );
}

// ANCHOR: appearance_page
/** Theme, density and text size; each change is saved to `ui.theme` at once. */
export function AppearancePage() {
  const { theme, density, fontScale, setTheme, setDensity, setFontScale } = useTheme();
  return (
    <div className="flex flex-col">
      <SettingsRow
        label="Theme"
        description="System follows your desktop's light or dark setting."
        control={(id) => (
          <Segmented labelId={id} choices={THEMES} value={theme} onChange={setTheme} />
        )}
      />
      <SettingsRow
        label="Density"
        description="How much space lists and rows take."
        control={(id) => (
          <Segmented labelId={id} choices={DENSITIES} value={density} onChange={setDensity} />
        )}
      />
      <SettingsRow
        label="Text size"
        control={(id) => (
          <Segmented labelId={id} choices={FONT_SCALES} value={fontScale} onChange={setFontScale} />
        )}
      />
    </div>
  );
}
// ANCHOR_END: appearance_page
