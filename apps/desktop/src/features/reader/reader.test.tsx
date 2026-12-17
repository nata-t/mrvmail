import { act, fireEvent, screen, waitFor, within } from "@testing-library/react";
import type { ReactElement } from "react";
import { describe, expect, it, vi } from "vitest";

import { createMockTransport, demoMessages, type MessageRow } from "@/shared/core-client";
import { renderWithCore } from "@/test/render-with-core";

import { HEIGHT_TIMEOUT_MS } from "./message-frame/use-frame-height";
import { CONVERSATION_VIEW, Reader } from "./reader";

function render(ui: ReactElement) {
  return renderWithCore(ui);
}

const noon = Date.UTC(2026, 11, 1, 12, 0);
/** In no thread, so the reader shows it alone. */
const message: MessageRow = {
  id: 7,
  thread_id: null,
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
    expect(screen.getByText("To me")).toBeInTheDocument();
    expect(screen.getByRole("article").querySelector("time")?.textContent).toMatch(/\d{1,2}:\d{2}/);
  });

  it("loads the body in the sandboxed frame, with a skeleton until it reports", () => {
    render(<Reader message={message} now={noon} />);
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
    render(<Reader message={message} now={noon} />);
    fireEvent.load(screen.getByTitle("Message body"));
    act(() => {
      vi.advanceTimersByTime(HEIGHT_TIMEOUT_MS);
    });
    expect(screen.getByRole("alert")).toHaveTextContent("This message can't be shown");
    vi.useRealTimers();
  });

  it("invites a pick when nothing is selected", () => {
    render(<Reader message={null} />);
    expect(screen.getByText("No message selected")).toBeInTheDocument();
    expect(screen.queryByRole("article")).not.toBeInTheDocument();
  });
});

describe("Reader remote content", () => {
  it("shows the banner, and Show once hides it and reloads the body", async () => {
    const newsletter: MessageRow = { ...message, id: 2, subject: "The newsletter" };
    const transport = createMockTransport();
    const found = demoMessages().find((m) => /newsletter/i.test(m.row.subject ?? ""))?.row;
    const row = found ? { ...found, thread_id: null } : newsletter;
    renderWithCore(<Reader message={row} now={noon} />, transport);
    const banner = await screen.findByRole("status", { name: "Remote content blocked" });
    const before = screen.getByTitle("Message body").getAttribute("src");
    fireEvent.click(within(banner).getByRole("button", { name: "Show once" }));
    await waitFor(() => {
      expect(
        screen.queryByRole("status", { name: "Remote content blocked" }),
      ).not.toBeInTheDocument();
    });
    expect(screen.getByTitle("Message body").getAttribute("src")).not.toBe(before);
    expect(screen.getByTitle("Message body").getAttribute("src")).toContain("v=1");
  });
});

describe("Reader conversation view", () => {
  /** A demo message from a thread of three or more. */
  function threaded(): MessageRow {
    const rows = demoMessages().map((m) => m.row);
    const found = rows.find((row) => rows.filter((r) => r.thread_id === row.thread_id).length >= 3);
    if (!found) throw new Error("the demo mailbox has no thread of three");
    return found;
  }

  it("shows the selected message's conversation by default", async () => {
    render(<Reader message={threaded()} now={noon} />);
    expect(await screen.findByRole("list", { name: "Messages" })).toBeInTheDocument();
    expect(screen.getAllByRole("listitem").length).toBeGreaterThanOrEqual(1);
  });

  it("shows the one message when the setting is off", async () => {
    const transport = createMockTransport();
    await transport.settingsSet("app", CONVERSATION_VIEW, false);
    renderWithCore(<Reader message={threaded()} now={noon} />, transport);
    // Until the setting loads, the default (the conversation) shows; then the one message.
    const single = () => {
      expect(screen.getAllByRole("region", { name: /^Message from/ })).toHaveLength(1);
      expect(screen.queryByRole("button", { name: "Collapse message" })).not.toBeInTheDocument();
      expect(screen.getByTitle("Message body")).toBeInTheDocument();
    };
    await waitFor(single);
    // Give the thread every chance to come back: it must not.
    await new Promise((resolve) => setTimeout(resolve, 50));
    expect(screen.queryByRole("list", { name: "Messages" })).not.toBeInTheDocument();
    single();
  });

  it("shows only the message when asked to, as a message tab does", async () => {
    render(<Reader message={threaded()} now={noon} show="message" />);
    expect(await screen.findByTitle("Message body")).toBeInTheDocument();
    await new Promise((resolve) => setTimeout(resolve, 50));
    expect(screen.queryByRole("list", { name: "Messages" })).not.toBeInTheDocument();
  });
});
