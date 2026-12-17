import { render, screen } from "@testing-library/react";
import { describe, expect, it } from "vitest";

import { parseAddressList, type HeaderView } from "@/shared/core-client";

import { headerFromRow } from "./header-from-row.logic";
import { MessageHeader } from "./message-header";

const noon = Date.UTC(2026, 11, 1, 12, 0);

function header(patch: Partial<HeaderView>): HeaderView {
  const base = headerFromRow({
    id: 1,
    thread_id: null,
    date: noon,
    sender: "Ana Lee <ana@x.example>",
    sender_name: "Ana Lee",
    recipients: "me@x.example",
    subject: "Plans",
    snippet: null,
    flags: 0,
    has_attachments: false,
  });
  return { ...base, ...patch };
}

describe("MessageHeader", () => {
  it("shows the subject, the sender's name and address, and a recipient summary", () => {
    render(
      <MessageHeader
        header={header({ to: parseAddressList("me@x.example, Bo <bo@x.example>, cy@x.example") })}
        now={noon + 60_000}
        mine={["me@x.example"]}
      />,
    );
    expect(screen.getByRole("heading", { level: 1, name: "Plans" })).toBeInTheDocument();
    expect(screen.getByText("Ana Lee")).toBeInTheDocument();
    expect(screen.getByText("ana@x.example")).toBeInTheDocument();
    expect(screen.getByText("To me, Bo +1")).toBeInTheDocument();
    expect(document.querySelector("[data-slot=sender-avatar]")).not.toBeNull();
  });

  it("shows tags as label pills", () => {
    render(<MessageHeader header={header({ tags: ["Important", "Later"] })} now={noon} />);
    const labels = screen.getByRole("list", { name: "Labels" });
    expect(labels).toHaveTextContent("Important");
    expect(labels).toHaveTextContent("Later");
  });

  it("dates relatively, with the exact time on the element", () => {
    render(<MessageHeader header={header({})} now={noon + 60_000} />);
    const time = document.querySelector("time");
    expect(time?.getAttribute("datetime")).toBe(new Date(noon).toISOString());
    expect(time?.textContent).toMatch(/\d{1,2}:\d{2}/);
  });

  it("copes with no sender and no subject", () => {
    render(<MessageHeader header={header({ from: [], subject: null, to: [] })} now={noon} />);
    expect(screen.getByText("(no subject)")).toBeInTheDocument();
    expect(screen.getByText("(no sender)")).toBeInTheDocument();
  });
});
