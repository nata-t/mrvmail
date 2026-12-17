import { fireEvent, screen, waitFor } from "@testing-library/react";
import { describe, expect, it, vi } from "vitest";

import { createMockTransport } from "@/shared/core-client";
import { renderWithCore } from "@/test/render-with-core";

import { DetailsPopover } from "./details-popover";
import { headerFromRow } from "./header-from-row.logic";

const header = headerFromRow({
  id: 1,
  thread_id: null,
  date: Date.UTC(2026, 11, 1, 12, 0),
  sender: "Ana Lee <ana@x.example>",
  sender_name: "Ana Lee",
  recipients: "me@x.example",
  subject: "s",
  snippet: null,
  flags: 0,
  has_attachments: false,
});

function open() {
  fireEvent.click(screen.getByRole("button", { name: "Message details" }));
}

describe("DetailsPopover", () => {
  it("lists every field", () => {
    renderWithCore(<DetailsPopover header={header} />);
    open();
    expect(screen.getByText("Details")).toBeInTheDocument();
    for (const label of ["From", "To", "Date"]) {
      expect(screen.getByText(label, { selector: "dt" })).toBeInTheDocument();
    }
    expect(screen.getByText("<ana@x.example>")).toBeInTheDocument();
  });

  it("binds Show all headers to reading.show_all_headers", async () => {
    const transport = createMockTransport();
    renderWithCore(<DetailsPopover header={header} />, transport);
    open();
    const toggle = screen.getByRole("switch", { name: "Show all headers" });
    expect(toggle).toHaveAttribute("aria-checked", "false");
    fireEvent.click(toggle);
    await waitFor(async () => {
      expect(await transport.settingsGet("app", "reading.show_all_headers")).toBe(true);
    });
  });

  it("copies an address", async () => {
    const writeText = vi.fn(() => Promise.resolve());
    Object.assign(navigator, { clipboard: { writeText } });
    renderWithCore(<DetailsPopover header={header} />);
    open();
    fireEvent.click(screen.getByRole("button", { name: "Copy address ana@x.example" }));
    await waitFor(() => {
      expect(writeText).toHaveBeenCalledWith("ana@x.example");
    });
  });
});
