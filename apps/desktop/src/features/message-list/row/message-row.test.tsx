import { fireEvent, render, screen } from "@testing-library/react";
import { describe, expect, it, vi } from "vitest";

import { MessageFlag, type MessageRow as MessageRowData } from "@/shared/core-client";

import { MessageRow, type MessageRowProps } from "./message-row";

const noon = Date.UTC(2026, 11, 1, 12, 0);
const message: MessageRowData = {
  id: 7,
  thread_id: 3,
  date: noon,
  sender: "mira@larkspur.example",
  sender_name: "Mira Okafor",
  recipients: "me@larkspur.example",
  subject: "Notes from Thursday",
  snippet: "Thanks for sending this over.",
  flags: MessageFlag.Read,
  has_attachments: false,
};

function renderRow(props: Partial<MessageRowProps> = {}) {
  const base = { message, unread: false, selected: false, focusable: false, now: noon + 60_000 };
  render(<MessageRow {...base} {...props} />);
  return screen.getByRole("option");
}

describe("MessageRow", () => {
  it("shows sender, subject, snippet and today's time for a read message", () => {
    const row = renderRow();
    expect(row).toHaveTextContent("Mira Okafor");
    expect(row).toHaveTextContent("Notes from Thursday");
    expect(row).toHaveTextContent("Thanks for sending this over.");
    expect(row.querySelector("time")?.textContent).toMatch(/\d{1,2}:\d{2}/);
    expect(row).not.toHaveAttribute("data-unread");
    expect(screen.getByText("Mira Okafor").parentElement).not.toHaveClass("font-semibold");
  });

  it("marks an unread message with the dot and a bold sender, the subject staying regular", () => {
    const row = renderRow({ unread: true });
    expect(row).toHaveAttribute("data-unread", "true");
    expect(screen.getByText("Mira Okafor").parentElement).toHaveClass("font-semibold");
    expect(screen.getByText("Notes from Thursday")).not.toHaveClass("font-semibold");
    expect(row.querySelector('[data-slot="unread-dot"]')).toBeInTheDocument();
  });

  it("shows a collapsed thread's message count", () => {
    renderRow({ threadCount: 4 });
    expect(screen.getByText("4")).toHaveClass("text-text-muted");
  });

  it("hides the count for a thread of one", () => {
    const row = renderRow({ threadCount: 1 });
    expect(row).not.toHaveTextContent(/Okafor1/);
  });

  it("shows the attachment icon when the message has files", () => {
    renderRow({ message: { ...message, has_attachments: true } });
    expect(screen.getByLabelText("Has attachments")).toBeInTheDocument();
  });

  it("is selected and focusable, and selects on click and Space", () => {
    const onSelect = vi.fn();
    const row = renderRow({ selected: true, focusable: true, onSelect });
    expect(row).toHaveAttribute("aria-selected", "true");
    expect(row).toHaveAttribute("tabindex", "0");
    fireEvent.click(row);
    fireEvent.keyDown(row, { key: " " });
    expect(onSelect).toHaveBeenCalledTimes(2);
  });

  it("opens in a tab on Enter and double-click, in the background with Ctrl", () => {
    const onSelect = vi.fn();
    const onOpen = vi.fn();
    const row = renderRow({ onSelect, onOpen });
    fireEvent.keyDown(row, { key: "Enter" });
    fireEvent.doubleClick(row);
    fireEvent.keyDown(row, { key: "Enter", ctrlKey: true });
    fireEvent.click(row, { ctrlKey: true });
    expect(onOpen.mock.calls).toEqual([[false], [false], [true], [true]]);
    expect(onSelect).not.toHaveBeenCalled();
  });

  it("names a missing sender and subject", () => {
    renderRow({ message: { ...message, sender: null, sender_name: null, subject: null } });
    expect(screen.getByText("(no sender)")).toBeInTheDocument();
    expect(screen.getByText("(no subject)")).toBeInTheDocument();
  });
});
