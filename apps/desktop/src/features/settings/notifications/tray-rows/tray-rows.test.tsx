// design-ref: settings-row | no UI: tests the System tray settings rows (10.5.5)
import { fireEvent, screen, waitFor } from "@testing-library/react";
import { describe, expect, it, vi } from "vitest";

import { createMockTransport } from "@/shared/core-client";
import { renderWithCore } from "@/test/render-with-core";

import { TrayRows } from "./tray-rows";

function switchFor(label: string) {
  return screen.getByRole("switch", { name: label });
}

describe("TrayRows", () => {
  it("shows the defaults: icon on, close to tray off, start at login on", async () => {
    renderWithCore(<TrayRows />, createMockTransport());
    await waitFor(() => {
      expect(switchFor("Show the tray icon").getAttribute("aria-checked")).toBe("true");
    });
    expect(switchFor("Close to tray").getAttribute("aria-checked")).toBe("false");
    expect(switchFor("Start at login").getAttribute("aria-checked")).toBe("true");
  });

  it("turns close to tray on through settings.set", async () => {
    const transport = createMockTransport();
    const set = vi.spyOn(transport, "settingsSet");
    renderWithCore(<TrayRows />, transport);
    const close = switchFor("Close to tray");
    await waitFor(() => {
      expect(close.hasAttribute("disabled")).toBe(false);
    });
    fireEvent.click(close);
    expect(set).toHaveBeenCalledWith("app", "general.close_to_tray", true);
  });

  it("disables close to tray while the icon is hidden", async () => {
    const transport = createMockTransport();
    await transport.settingsSet("app", "notifications.show_tray_icon", false);
    renderWithCore(<TrayRows />, transport);
    await waitFor(() => {
      expect(switchFor("Close to tray").hasAttribute("disabled")).toBe(true);
    });
    expect(screen.getByText(/Turn on the tray icon first/)).toBeTruthy();
  });
});
