import { fireEvent, screen } from "@testing-library/react";
import { describe, expect, it, vi } from "vitest";

import { MessageFlag, type MessageRow } from "@/shared/core-client";
import { renderWithCore } from "@/test/render-with-core";

import { MessageCard } from "./message-card";

const noon = Date.UTC(2026, 11, 1, 12, 0);
const message: MessageRow = {
  id: 7,
  thread_id: 3,
  date: noon,
  sender: "mira@larkspur.example",
  sender_name: "Mira Okafor",
  recipients: "me@larkspur.example",
  subject: "Notes from Thursday",
  snippet: "Here are the notes we talked about",
  flags: MessageFlag.Read,
  has_attachments: false,
};

describe("MessageCard", () => {
  it("collapsed: sender, snippet and date on one line, and no frame", () => {
    const onToggle = vi.fn();
    renderWithCore(
      <MessageCard message={message} expanded={false} now={noon} onToggle={onToggle} />,
    );
    const row = screen.getByRole("button", { expanded: false });
    expect(row).toHaveTextContent("Mira Okafor");
    expect(row).toHaveTextContent("Here are the notes we talked about");
    expect(row.querySelector("time")).not.toBeNull();
    expect(screen.queryByTitle("Message body")).not.toBeInTheDocument();
    fireEvent.click(row);
    expect(onToggle).toHaveBeenCalledOnce();
  });

  it("collapsed: an unread sender is bold", () => {
    renderWithCore(<MessageCard message={{ ...message, flags: 0 }} expanded={false} now={noon} />);
    expect(screen.getByText("Mira Okafor")).toHaveClass("font-semibold");
  });

  it("expanded: the header and the body frame, and a button that collapses it", () => {
    const onToggle = vi.fn();
    renderWithCore(<MessageCard message={message} expanded now={noon} onToggle={onToggle} />);
    expect(screen.getByRole("region", { name: "Message from Mira Okafor" })).toBeInTheDocument();
    expect(screen.getByTitle("Message body")).toBeInTheDocument();
    expect(screen.queryByRole("heading", { level: 1 })).not.toBeInTheDocument();
    const collapse = screen.getByRole("button", { name: "Collapse message" });
    expect(collapse).toHaveAttribute("aria-expanded", "true");
    fireEvent.click(collapse);
    expect(onToggle).toHaveBeenCalledOnce();
  });

  it("a single message shows its subject and can't collapse", () => {
    renderWithCore(<MessageCard message={message} expanded showSubject now={noon} />);
    expect(
      screen.getByRole("heading", { level: 1, name: "Notes from Thursday" }),
    ).toBeInTheDocument();
    expect(screen.queryByRole("button", { name: "Collapse message" })).not.toBeInTheDocument();
  });
});
