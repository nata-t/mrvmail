// design-ref: app-frame | tokens: semantic.light.css, semantic.dark.css, density.css (no visible UI of its own)
import { useEffect, useMemo, useState, type ReactNode } from "react";

import {
  defaultThemeSettings,
  ThemeContext,
  type ResolvedTheme,
  type ThemeContextValue,
  type ThemeSettings,
} from "./theme-context";

const DARK_QUERY = "(prefers-color-scheme: dark)";

// Follows the operating system's light/dark choice while the setting is "system".
function useSystemTheme(): ResolvedTheme {
  const [dark, setDark] = useState(() => window.matchMedia(DARK_QUERY).matches);
  useEffect(() => {
    const query = window.matchMedia(DARK_QUERY);
    const onChange = (event: MediaQueryListEvent) => {
      setDark(event.matches);
    };
    query.addEventListener("change", onChange);
    return () => {
      query.removeEventListener("change", onChange);
    };
  }, []);
  return dark ? "dark" : "light";
}

// ANCHOR: apply_attributes
// Like Thunderbird's UIDensity.registerWindow: one attribute per setting on the
// root element, and CSS does the rest.
function useRootAttributes(resolved: ResolvedTheme, settings: ThemeSettings) {
  useEffect(() => {
    const root = document.documentElement;
    root.setAttribute("data-theme", resolved);
    root.setAttribute("data-density", settings.density);
    root.setAttribute("data-font-scale", settings.fontScale);
    root.style.colorScheme = resolved;
  }, [resolved, settings.density, settings.fontScale]);
}
// ANCHOR_END: apply_attributes

export interface ThemeProviderProps {
  children: ReactNode;
  /** Starting settings; tests and the Design Preview pass their own. */
  initial?: Partial<ThemeSettings>;
}

export function ThemeProvider({ children, initial }: ThemeProviderProps) {
  // TODO(phase-3.7.3): load and save these through the core `settings` table.
  const [settings, setSettings] = useState<ThemeSettings>({ ...defaultThemeSettings, ...initial });
  const system = useSystemTheme();
  const resolvedTheme = settings.theme === "system" ? system : settings.theme;
  useRootAttributes(resolvedTheme, settings);

  const value = useMemo<ThemeContextValue>(
    () => ({
      ...settings,
      resolvedTheme,
      setTheme: (theme) => {
        setSettings((s) => ({ ...s, theme }));
      },
      setDensity: (density) => {
        setSettings((s) => ({ ...s, density }));
      },
      setFontScale: (fontScale) => {
        setSettings((s) => ({ ...s, fontScale }));
      },
    }),
    [settings, resolvedTheme],
  );
  return <ThemeContext.Provider value={value}>{children}</ThemeContext.Provider>;
}
