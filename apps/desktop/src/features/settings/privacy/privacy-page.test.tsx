import { fireEvent, screen, waitFor } from "@testing-library/react";
import { describe, expect, it } from "vitest";

import { createMockTransport, demoMessages } from "@/shared/core-client";
import { renderWithCore } from "@/test/render-with-core";

import { PrivacyPage } from "./privacy-page";

describe("PrivacyPage", () => {
  it("lists allowed senders and removes them", async () => {
    const transport = createMockTransport();
    const newsletter = demoMessages().find((m) => /newsletter/i.test(m.row.subject ?? ""));
    if (!newsletter) throw new Error("the demo mailbox has a newsletter");
    await transport.allowRemoteContent(newsletter.row.id, "sender");
    renderWithCore(<PrivacyPage />, transport);
    const sender = (await transport.getMessage(newsletter.row.id)).remote.sender ?? "";
    expect(await screen.findByText(sender)).toBeInTheDocument();
    fireEvent.click(screen.getByRole("button", { name: `Remove ${sender}` }));
    await waitFor(() => {
      expect(screen.getByText(/No senders yet/)).toBeInTheDocument();
    });
  });
});
