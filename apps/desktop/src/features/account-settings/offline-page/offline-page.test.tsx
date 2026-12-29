import { fireEvent, screen, waitFor, within } from "@testing-library/react";
import { describe, expect, it } from "vitest";

import { openAccountTab } from "../account-settings.test-flow";
import { ageOptions, sizeOptions } from "./offline-page.logic";

describe("OfflinePage", () => {
  it("shows the defaults from decision 0028 and saves a changed switch", async () => {
    const transport = await openAccountTab("Synchronization & storage");
    const section = await screen.findByRole("region", { name: "Offline use" });
    const keep = within(section).getByRole("switch");
    expect(keep).toBeChecked();
    const space = screen.getByRole("region", { name: "Disk space" });
    expect(space).toHaveTextContent("Keep all messages");
    expect(space).toHaveTextContent("Any size");
    fireEvent.click(keep);
    await waitFor(async () => {
      expect((await transport.accountDetails(1)).settings["sync.prefetch_enabled"]).toBe(false);
    });
  });

  it("lists the limits with no-limit first and keeps a stored odd value", () => {
    expect(ageOptions(0)[0]).toEqual({ value: "0", label: "Keep all messages" });
    expect(ageOptions(365).map((o) => o.label)).toContain("1 year");
    expect(ageOptions(45).map((o) => o.value)).toContain("45");
    expect(sizeOptions(0)[0]).toEqual({ value: "0", label: "Any size" });
    expect(sizeOptions(5120).map((o) => o.label)).toContain("5 MB");
    expect(sizeOptions(777).map((o) => o.label)).toContain("777 KB");
  });
});
