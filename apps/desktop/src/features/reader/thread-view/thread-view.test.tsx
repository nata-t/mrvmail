import { act, fireEvent, screen, within } from "@testing-library/react";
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

const frames = () => screen.queryAllByTitle<HTMLIFrameElement>("Message body");

/** The picked message's frame reports its height: its body is on screen. */
function reportReady(frame: HTMLIFrameElement | undefined) {
  act(() => {
    window.dispatchEvent(
      new MessageEvent("message", {
        data: { type: "mrv:frame-height", height: 300 },
        source: frame?.contentWindow ?? null,
      }),
    );
  });
}

describe("ThreadView", () => {
  it("shows the subject once, opens the focused and newest cards, and folds the rest", async () => {
    renderThread(0);
    expect(
      await screen.findByRole("heading", { level: 1, name: "Launch plan" }),
    ).toBeInTheDocument();
    const items = within(screen.getByRole("list", { name: "Messages" })).getAllByRole("listitem");
    expect(items).toHaveLength(3);
    expect(items[1]).toHaveTextContent("4 older messages");
    // The picked message's body loads alone; the newest one's waits for it (B6).
    expect(frames()).toHaveLength(1);
    expect(screen.getAllByRole("status", { name: "Loading the message" })).toHaveLength(2);
    reportReady(frames()[0]);
    expect(frames()).toHaveLength(2);
  });

  it("unfolds into collapsed cards", async () => {
    renderThread(0);
    fireEvent.click(await screen.findByRole("button", { name: /4 older messages/ }));
    const items = within(screen.getByRole("list", { name: "Messages" })).getAllByRole("listitem");
    expect(items).toHaveLength(6);
    reportReady(frames()[0]);
    expect(frames()).toHaveLength(2);
  });

  it("opens a card on click and closes it with its button, mounting the frame only while open", async () => {
    renderThread(5);
    // Focused on the newest: everything before it folds, so unfold first.
    fireEvent.click(await screen.findByRole("button", { name: /5 older messages/ }));
    expect(frames()).toHaveLength(1);
    reportReady(frames()[0]);
    const list = screen.getByRole("list", { name: "Messages" });
    const third = within(list).getAllByRole("listitem")[2] as HTMLElement;
    fireEvent.click(within(third).getByRole("button"));
    expect(frames()).toHaveLength(2);
    fireEvent.click(screen.getAllByRole("button", { name: "Collapse message" })[0] as HTMLElement);
    expect(frames()).toHaveLength(1);
  });

  it("picking another message of the conversation opens its card in place, keeping loaded frames", async () => {
    const detail = thread();
    const transport = createMockTransport();
    transport.getThread = () => Promise.resolve(detail);
    const id = (i: number) => detail.messages[i]?.id ?? 0;
    const { rerender } = renderWithCore(
      <ThreadView threadId={42} focusId={id(0)} now={noon} />,
      transport,
    );
    await screen.findByRole("heading", { level: 1, name: "Launch plan" });
    reportReady(frames()[0]);
    const loaded = frames();
    expect(loaded).toHaveLength(2);
    rerender(<ThreadView threadId={42} focusId={id(2)} now={noon} />);
    // The fold opened around the newly picked card, which is open now.
    expect(screen.getAllByRole("region", { name: /^Message from/ })).toHaveLength(3);
    for (const frame of loaded) expect(frame).toBeInTheDocument();
  });
});
