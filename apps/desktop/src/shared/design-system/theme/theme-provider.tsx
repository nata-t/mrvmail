// design-ref: app-frame | tokens: semantic.light.css, semantic.dark.css, density.css (no visible UI of its own)
import { useCallback, useEffect, useMemo, useRef, useState, type ReactNode } from "react";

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
  /** Starting settings: the saved ones (app/boot.ts), or a test's. */
  initial?: Partial<ThemeSettings>;
  /** Called with the new settings after each change the user makes, to save them. */
  onChange?: ((settings: ThemeSettings) => void) | undefined;
}

export function ThemeProvider({ children, initial, onChange }: ThemeProviderProps) {
  const [settings, setSettings] = useState<ThemeSettings>({ ...defaultThemeSettings, ...initial });
  const latest = useRef(settings);
  const update = useCallback(
    (patch: Partial<ThemeSettings>) => {
      const next = { ...latest.current, ...patch };
      latest.current = next;
      setSettings(next);
      onChange?.(next);
    },
    [onChange],
  );
  const system = useSystemTheme();
  const resolvedTheme = settings.theme === "system" ? system : settings.theme;
  useRootAttributes(resolvedTheme, settings);

  const value = useMemo<ThemeContextValue>(
    () => ({
      ...settings,
      resolvedTheme,
      setTheme: (theme) => {
        update({ theme });
      },
      setDensity: (density) => {
        update({ density });
      },
      setFontScale: (fontScale) => {
        update({ fontScale });
      },
    }),
    [settings, resolvedTheme, update],
  );
  return <ThemeContext.Provider value={value}>{children}</ThemeContext.Provider>;
}
