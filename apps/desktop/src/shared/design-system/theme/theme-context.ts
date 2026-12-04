// Theme, density and font scale settings (Phase 2.3.3). The provider writes
// them as data-theme, data-density and data-font-scale on <html>; the token
// files (semantic.*.css, density.css) do the rest.
import { createContext } from "react";

export type ThemeSetting = "light" | "dark" | "system";
export type ResolvedTheme = "light" | "dark";
/** Thunderbird's UIDensity modes, renamed: touch → relaxed. */
export type Density = "compact" | "normal" | "relaxed";
/** md is the reference size; the others multiply the type scale (density.css). */
export type FontScale = "sm" | "md" | "lg" | "xl";

export interface ThemeSettings {
  theme: ThemeSetting;
  density: Density;
  fontScale: FontScale;
}

export interface ThemeContextValue extends ThemeSettings {
  /** The theme actually shown: "system" resolved through prefers-color-scheme. */
  resolvedTheme: ResolvedTheme;
  setTheme: (theme: ThemeSetting) => void;
  setDensity: (density: Density) => void;
  setFontScale: (fontScale: FontScale) => void;
}

export const defaultThemeSettings: ThemeSettings = {
  theme: "system",
  density: "normal",
  fontScale: "md",
};

export const ThemeContext = createContext<ThemeContextValue | null>(null);
