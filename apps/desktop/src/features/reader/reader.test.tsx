import { render, screen } from "@testing-library/react";
import { describe, expect, it } from "vitest";

import type { MessageRow } from "@/shared/core-client";

import { Reader } from "./reader";

const noon = Date.UTC(2026, 11, 1, 12, 0);
const message: MessageRow = {
  id: 7,
  thread_id: 3,
  date: noon,
  sender: "mira@larkspur.example",
  sender_name: "Mira Okafor",
  recipients: "me@larkspur.example",
  subject: "Notes from Thursday",
  snippet: null,
  flags: 0,
  has_attachments: false,
};

describe("Reader", () => {
  it("shows the selected message's subject, sender, recipients and date", () => {
    render(<Reader message={message} now={noon + 60_000} />);
    expect(
      screen.getByRole("heading", { level: 1, name: "Notes from Thursday" }),
    ).toBeInTheDocument();
    expect(screen.getByText("Mira Okafor")).toBeInTheDocument();
    expect(screen.getByText("To me@larkspur.example")).toBeInTheDocument();
    expect(screen.getByRole("article").querySelector("time")?.textContent).toMatch(/\d{1,2}:\d{2}/);
    expect(screen.getByRole("status", { name: /body arrives in Phase 5/ })).toBeInTheDocument();
  });

  it("invites a pick when nothing is selected", () => {
    render(<Reader message={null} />);
    expect(screen.getByText("No message selected")).toBeInTheDocument();
    expect(screen.queryByRole("article")).not.toBeInTheDocument();
  });
});
