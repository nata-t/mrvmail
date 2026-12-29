// design-ref: settings-row | no UI: tests the Notifications settings page (10.4.7)
import { fireEvent, screen, waitFor } from "@testing-library/react";
import { describe, expect, it, vi } from "vitest";

import { createMockTransport } from "@/shared/core-client";
import { renderWithCore } from "@/test/render-with-core";

import { NotificationsPage } from "./notifications-page";

function switchFor(label: string) {
  return screen.getByRole("switch", { name: label });
}

describe("NotificationsPage", () => {
  it("turns the sound off through settings.set", async () => {
    const transport = createMockTransport();
    const set = vi.spyOn(transport, "settingsSet");
    renderWithCore(<NotificationsPage />, transport);
    const sound = switchFor("Play a sound");
    await waitFor(() => {
      expect(sound.getAttribute("aria-checked")).toBe("true");
    });
    fireEvent.click(sound);
    expect(set).toHaveBeenCalledWith("app", "notifications.play_sound", false);
  });

  it("turns notifications off for one account", async () => {
    const transport = createMockTransport();
    const set = vi.spyOn(transport, "settingsSet");
    const accounts = await transport.accountsList();
    const first = accounts[0];
    if (!first) throw new Error("the mock has accounts");
    renderWithCore(<NotificationsPage />, transport);
    const row = await screen.findByRole("switch", { name: first.display_name });
    fireEvent.click(row);
    expect(set).toHaveBeenCalledWith(`account:${String(first.id)}`, "biff.notify", false);
  });
});
