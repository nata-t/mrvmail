import { act, fireEvent, screen, waitFor } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";
import { z } from "zod";

import { renderWithCore } from "@/test/render-with-core";

import { CoreRequestError } from "../core-error";
import { createMockTransport } from "../mock-transport";
import { useSetting } from "./use-setting";

const themeSchema = z.object({ theme: z.enum(["light", "dark", "system"]) });
type Theme = z.infer<typeof themeSchema>;
const fallback: Theme = { theme: "system" };

function ThemeSetting() {
  const [value, setValue, { isLoading }] = useSetting("ui.theme", themeSchema, fallback);
  return (
    <button
      type="button"
      onClick={() => {
        setValue({ theme: "dark" });
      }}
    >
      {isLoading ? "loading" : value.theme}
    </button>
  );
}

afterEach(() => {
  vi.restoreAllMocks();
});

describe("useSetting", () => {
  it("returns a valid stored value", async () => {
    const transport = createMockTransport();
    await transport.settingsSet("app", "ui.theme", { theme: "light" });
    renderWithCore(<ThemeSetting />, transport);
    expect(await screen.findByRole("button", { name: "light" })).toBeInTheDocument();
  });

  it("falls back quietly when nothing is stored", async () => {
    const warn = vi.spyOn(console, "warn").mockImplementation(() => undefined);
    renderWithCore(<ThemeSetting />, createMockTransport());
    expect(await screen.findByRole("button", { name: "system" })).toBeInTheDocument();
    expect(warn).not.toHaveBeenCalled();
  });

  it("falls back with a warning, never a crash, when the stored value is garbage", async () => {
    const warn = vi.spyOn(console, "warn").mockImplementation(() => undefined);
    const transport = createMockTransport();
    await transport.settingsSet("app", "ui.theme", "BAD SESSION FILE");
    renderWithCore(<ThemeSetting />, transport);
    expect(await screen.findByRole("button", { name: "system" })).toBeInTheDocument();
    expect(warn).toHaveBeenCalledWith(
      expect.stringContaining("setting ui.theme: using the default"),
    );
  });

  it("shows a write at once, before the core answers, then saves it", async () => {
    const transport = createMockTransport();
    let finishSave: () => void = () => undefined;
    const save = transport.settingsSet.bind(transport);
    vi.spyOn(transport, "settingsSet").mockImplementation(
      (scope, key, value) =>
        new Promise<void>((resolve) => {
          finishSave = () => {
            void save(scope, key, value).then(resolve);
          };
        }),
    );
    renderWithCore(<ThemeSetting />, transport);
    fireEvent.click(await screen.findByRole("button", { name: "system" }));
    // The save is still held back, so "dark" can only come from the cache.
    expect(await screen.findByRole("button", { name: "dark" })).toBeInTheDocument();
    expect(await transport.settingsGet("app", "ui.theme")).toBeNull();
    act(() => {
      finishSave();
    });
    await waitFor(async () => {
      expect(await transport.settingsGet("app", "ui.theme")).toEqual({ theme: "dark" });
    });
  });

  it("goes back to the stored value when saving fails", async () => {
    vi.spyOn(console, "warn").mockImplementation(() => undefined);
    const transport = createMockTransport();
    vi.spyOn(transport, "settingsSet").mockRejectedValue(
      new CoreRequestError({ kind: "Internal", message: "disk full" }),
    );
    renderWithCore(<ThemeSetting />, transport);
    fireEvent.click(await screen.findByRole("button", { name: "system" }));
    expect(await screen.findByRole("button", { name: "system" })).toBeInTheDocument();
  });
});
