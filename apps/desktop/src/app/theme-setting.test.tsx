import { act, waitFor } from "@testing-library/react";
import { describe, expect, it } from "vitest";

import { createMockTransport, type Transport } from "@/shared/core-client";
import { useTheme } from "@/shared/design-system";
import { renderWithCore } from "@/test/render-with-core";

import { PersistedThemeProvider } from "./persisted-theme";
import { loadThemeSettings } from "./theme-setting";

const saved = { theme: "dark", density: "compact", fontScale: "lg" } as const;

describe("loadThemeSettings", () => {
  it("reads the saved theme", async () => {
    const transport = createMockTransport();
    await transport.settingsSet("app", "ui.theme", saved);
    expect(await loadThemeSettings(transport)).toEqual(saved);
  });

  it("gives the defaults for nothing saved, garbage or an error", async () => {
    const transport = createMockTransport();
    expect(await loadThemeSettings(transport)).toEqual({});
    await transport.settingsSet("app", "ui.theme", { theme: "neon" });
    expect(await loadThemeSettings(transport)).toEqual({});
    const failing = {
      ...transport,
      settingsGet: () => Promise.reject(new Error("core down")),
    } satisfies Transport;
    expect(await loadThemeSettings(failing)).toEqual({});
  });
});

describe("PersistedThemeProvider", () => {
  it("saves every change to ui.theme", async () => {
    const transport = createMockTransport();
    let api: ReturnType<typeof useTheme> | undefined;
    function Probe() {
      api = useTheme();
      return null;
    }
    renderWithCore(
      <PersistedThemeProvider initial={{ theme: "light" }}>
        <Probe />
      </PersistedThemeProvider>,
      transport,
    );
    act(() => {
      api?.setTheme("dark");
    });
    await waitFor(async () => {
      expect(await transport.settingsGet("app", "ui.theme")).toEqual({
        theme: "dark",
        density: "normal",
        fontScale: "md",
      });
    });
  });
});
