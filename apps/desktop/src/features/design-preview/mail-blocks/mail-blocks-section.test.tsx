import { render, screen, within } from "@testing-library/react";
import { describe, expect, it } from "vitest";

import { MailBlocksSection } from "./mail-blocks-section";

describe("MailBlocksSection", () => {
  it("shows the sender avatars in a light and a dark container", () => {
    render(<MailBlocksSection />);
    const entry = screen.getByRole("region", { name: "Sender avatar" });
    const dark = within(entry).getByRole("group", { name: "dark theme" });
    expect(dark.querySelectorAll('[data-slot="sender-avatar"]').length).toBeGreaterThan(8);
  });
});
