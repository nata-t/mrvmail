import { act, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

import { ThemeProvider } from "./theme-provider";
import { useTheme } from "./use-theme";

// A matchMedia whose dark-mode answer the test can flip.
function fakeSystemTheme(dark: boolean) {
  const listeners = new Set<(event: MediaQueryListEvent) => void>();
  const query = {
    matches: dark,
    addEventListener: (_: string, fn: (event: MediaQueryListEvent) => void) => listeners.add(fn),
    removeEventListener: (_: string, fn: (event: MediaQueryListEvent) => void) =>
      listeners.delete(fn),
  };
  vi.stubGlobal("matchMedia", () => query);
  return (next: boolean) => {
    query.matches = next;
    act(() => {
      for (const fn of listeners) fn({ matches: next } as MediaQueryListEvent);
    });
  };
}

function Controls() {
  const { resolvedTheme, setTheme, setDensity, setFontScale } = useTheme();
  return (
    <div>
      <output aria-label="resolved">{resolvedTheme}</output>
      <button
        onClick={() => {
          setTheme("dark");
        }}
      >
        dark
      </button>
      <button
        onClick={() => {
          setTheme("light");
        }}
      >
        light
      </button>
      <button
        onClick={() => {
          setTheme("system");
        }}
      >
        system
      </button>
      <button
        onClick={() => {
          setDensity("compact");
        }}
      >
        compact
      </button>
      <button
        onClick={() => {
          setFontScale("lg");
        }}
      >
        large text
      </button>
    </div>
  );
}

const root = () => document.documentElement;

describe("ThemeProvider", () => {
  beforeEach(() => {
    for (const name of ["data-theme", "data-density", "data-font-scale"])
      root().removeAttribute(name);
  });
  afterEach(() => {
    vi.unstubAllGlobals();
  });

  it("switches the theme attribute on <html>", () => {
    fakeSystemTheme(false);
    render(
      <ThemeProvider initial={{ theme: "light" }}>
        <Controls />
      </ThemeProvider>,
    );
    expect(root()).toHaveAttribute("data-theme", "light");

    fireEvent.click(screen.getByRole("button", { name: "dark" }));
    expect(root()).toHaveAttribute("data-theme", "dark");
    expect(screen.getByLabelText("resolved")).toHaveTextContent("dark");
  });

  it("follows the system setting, including later changes", () => {
    const setSystemDark = fakeSystemTheme(true);
    render(
      <ThemeProvider>
        <Controls />
      </ThemeProvider>,
    );
    expect(root()).toHaveAttribute("data-theme", "dark");

    setSystemDark(false);
    expect(root()).toHaveAttribute("data-theme", "light");

    fireEvent.click(screen.getByRole("button", { name: "dark" }));
    setSystemDark(false);
    expect(root()).toHaveAttribute("data-theme", "dark");
  });

  it("sets density and font scale", () => {
    fakeSystemTheme(false);
    render(
      <ThemeProvider>
        <Controls />
      </ThemeProvider>,
    );
    expect(root()).toHaveAttribute("data-density", "normal");
    expect(root()).toHaveAttribute("data-font-scale", "md");

    fireEvent.click(screen.getByRole("button", { name: "compact" }));
    fireEvent.click(screen.getByRole("button", { name: "large text" }));
    expect(root()).toHaveAttribute("data-density", "compact");
    expect(root()).toHaveAttribute("data-font-scale", "lg");
  });

  it("refuses to work without a provider", () => {
    vi.spyOn(console, "error").mockImplementation(() => undefined);
    expect(() => render(<Controls />)).toThrow(/needs a <ThemeProvider>/);
  });
});
