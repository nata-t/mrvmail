import { fireEvent, screen, within } from "@testing-library/react";
import { describe, expect, it } from "vitest";

import {
  createMockTransport,
  demoMessages,
  MessageFlag,
  type MessageRow,
  type ThreadDetail,
} from "@/shared/core-client";
import { renderWithCore } from "@/test/render-with-core";

import { ThreadView } from "./thread-view";

const noon = Date.UTC(2026, 11, 1, 12, 0);

/** Six read demo messages as one conversation, oldest first. */
function thread(): ThreadDetail {
  const messages: MessageRow[] = demoMessages()
    .slice(0, 6)
    .map(({ row }, i) => ({
      ...row,
      thread_id: 42,
      flags: MessageFlag.Read,
      date: noon - (6 - i) * 60_000,
    }));
  return { thread_id: 42, subject: "Launch plan", messages };
}

function renderThread(focusIndex: number) {
  const detail = thread();
  const transport = createMockTransport();
  transport.getThread = () => Promise.resolve(detail);
  const focusId = detail.messages[focusIndex]?.id ?? 0;
  renderWithCore(<ThreadView threadId={42} focusId={focusId} now={noon} />, transport);
  return detail;
}

const frames = () => screen.queryAllByTitle("Message body");

describe("ThreadView", () => {
  it("shows the subject once, opens the focused and newest cards, and folds the rest", async () => {
    renderThread(0);
    expect(
      await screen.findByRole("heading", { level: 1, name: "Launch plan" }),
    ).toBeInTheDocument();
    const items = within(screen.getByRole("list", { name: "Messages" })).getAllByRole("listitem");
    expect(items).toHaveLength(3);
    expect(items[1]).toHaveTextContent("4 older messages");
    expect(frames()).toHaveLength(2);
  });

  it("unfolds into collapsed cards", async () => {
    renderThread(0);
    fireEvent.click(await screen.findByRole("button", { name: /4 older messages/ }));
    const items = within(screen.getByRole("list", { name: "Messages" })).getAllByRole("listitem");
    expect(items).toHaveLength(6);
    expect(frames()).toHaveLength(2);
  });

  it("opens a card on click and closes it with its button, mounting the frame only while open", async () => {
    renderThread(5);
    // Focused on the newest: everything before it folds, so unfold first.
    fireEvent.click(await screen.findByRole("button", { name: /5 older messages/ }));
    expect(frames()).toHaveLength(1);
    const list = screen.getByRole("list", { name: "Messages" });
    const third = within(list).getAllByRole("listitem")[2] as HTMLElement;
    fireEvent.click(within(third).getByRole("button"));
    expect(frames()).toHaveLength(2);
    fireEvent.click(screen.getAllByRole("button", { name: "Collapse message" })[0] as HTMLElement);
    expect(frames()).toHaveLength(1);
  });
});
