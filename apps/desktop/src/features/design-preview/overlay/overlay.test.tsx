import { fireEvent, render, screen } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

import { ThemeProvider } from "@/shared/design-system";

import { DesignPreview } from "../design-preview";

const manifest = [
  {
    surface: "sidebar",
    state: "default",
    theme: "light",
    file: "screenshots/sidebar__default__light__01.png",
  },
];

const renderPreview = () =>
  render(
    <ThemeProvider initial={{ theme: "light" }}>
      <DesignPreview />
    </ThemeProvider>,
  );

const image = () => document.querySelector<HTMLImageElement>("[data-overlay-image]");

describe("reference overlay", () => {
  beforeEach(() => {
    window.localStorage.clear();
    vi.stubGlobal(
      "fetch",
      vi.fn(() => Promise.resolve(new Response(JSON.stringify(manifest)))),
    );
  });
  afterEach(() => {
    vi.unstubAllGlobals();
  });

  it("lays a catalogued reference over the stage in each mode", async () => {
    renderPreview();
    fireEvent.click(screen.getByRole("button", { name: "Overlay" }));
    const option = await screen.findByRole("option", { name: "sidebar__default__light__01.png" });
    fireEvent.change(screen.getByRole("combobox", { name: "Reference" }), {
      target: { value: (option as HTMLOptionElement).value },
    });
    expect(image()).toHaveAttribute("src", "/__refs/screenshots/sidebar__default__light__01.png");
    expect(image()?.style.opacity).toBe("0.5");

    fireEvent.click(screen.getByRole("button", { name: "difference" }));
    expect(image()?.style.mixBlendMode).toBe("difference");
    expect(image()?.style.opacity).toBe("1");
  });

  it("nudges with the arrow keys and remembers the offset", async () => {
    renderPreview();
    fireEvent.click(screen.getByRole("button", { name: "Overlay" }));
    await screen.findByRole("option", { name: "sidebar__default__light__01.png" });
    fireEvent.change(screen.getByRole("combobox", { name: "Reference" }), {
      target: { value: manifest[0]?.file },
    });
    fireEvent.keyDown(window, { key: "ArrowRight" });
    fireEvent.keyDown(window, { key: "ArrowDown", shiftKey: true });
    expect(image()?.style.left).toBe("1px");
    expect(image()?.style.top).toBe("10px");
    expect(window.localStorage.getItem(`mrv.overlay.offset:${manifest[0]?.file ?? ""}`)).toBe(
      JSON.stringify({ x: 1, y: 10 }),
    );
  });

  it("draws nothing over the stage while it is off", () => {
    renderPreview();
    expect(image()).toBeNull();
  });
});
