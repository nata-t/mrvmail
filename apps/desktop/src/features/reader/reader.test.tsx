import { act, fireEvent, render, screen } from "@testing-library/react";
import type { ReactNode } from "react";
import { describe, expect, it, vi } from "vitest";

import { createMockTransport, TransportProvider, type MessageRow } from "@/shared/core-client";
import { ThemeProvider } from "@/shared/design-system";

import { HEIGHT_TIMEOUT_MS } from "./message-frame/use-frame-height";
import { Reader } from "./reader";

function wrap(children: ReactNode) {
  return (
    <TransportProvider transport={createMockTransport()}>
      <ThemeProvider>{children}</ThemeProvider>
    </TransportProvider>
  );
}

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
    render(wrap(<Reader message={message} now={noon + 60_000} />));
    expect(
      screen.getByRole("heading", { level: 1, name: "Notes from Thursday" }),
    ).toBeInTheDocument();
    expect(screen.getByText("Mira Okafor")).toBeInTheDocument();
    expect(screen.getByText("To me@larkspur.example")).toBeInTheDocument();
    expect(screen.getByRole("article").querySelector("time")?.textContent).toMatch(/\d{1,2}:\d{2}/);
  });

  it("loads the body in the sandboxed frame, with a skeleton until it reports", () => {
    render(wrap(<Reader message={message} now={noon} />));
    const frame = screen.getByTitle<HTMLIFrameElement>("Message body");
    expect(frame.getAttribute("src")).toMatch(/^\/demo-message\.html\?id=7&theme=(light|dark)$/);
    expect(screen.getByRole("status", { name: "Loading the message" })).toBeInTheDocument();
    act(() => {
      window.dispatchEvent(
        new MessageEvent("message", {
          data: { type: "mrv:frame-height", height: 300 },
          source: frame.contentWindow,
        }),
      );
    });
    expect(screen.queryByRole("status", { name: "Loading the message" })).not.toBeInTheDocument();
    expect(frame.style.height).toBe("300px");
  });

  it("shows an error when the body never reports", () => {
    vi.useFakeTimers();
    render(wrap(<Reader message={message} now={noon} />));
    fireEvent.load(screen.getByTitle("Message body"));
    act(() => {
      vi.advanceTimersByTime(HEIGHT_TIMEOUT_MS);
    });
    expect(screen.getByRole("alert")).toHaveTextContent("This message can't be shown");
    vi.useRealTimers();
  });

  it("invites a pick when nothing is selected", () => {
    render(wrap(<Reader message={null} />));
    expect(screen.getByText("No message selected")).toBeInTheDocument();
    expect(screen.queryByRole("article")).not.toBeInTheDocument();
  });
});
